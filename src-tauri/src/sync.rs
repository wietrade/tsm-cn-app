use crate::config::AppConfig;
use crate::SyncResult;
use std::path::{Path, PathBuf};

pub async fn detect_game_dir() -> Result<Option<String>, Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        let paths = vec![
            r"D:\Games\World of Warcraft\_forever_",
            r"C:\Games\World of Warcraft\_forever_",
            r"E:\Games\World of Warcraft\_forever_",
        ];

        for path in paths {
            if PathBuf::from(path).join("WTF").exists() {
                return Ok(Some(path.to_string()));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            let paths = vec![
                home.join("Games/World of Warcraft/_forever_"),
                home.join("Applications/World of Warcraft/_forever_"),
            ];

            for path in paths {
                if path.join("WTF").exists() {
                    return Ok(Some(path.to_string_lossy().to_string()));
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = dirs::home_dir() {
            let paths = vec![
                home.join("Games/World of Warcraft/_forever_"),
                home.join("wow/_forever_"),
            ];

            for path in paths {
                if path.join("WTF").exists() {
                    return Ok(Some(path.to_string_lossy().to_string()));
                }
            }
        }
    }

    Ok(None)
}

pub async fn detect_accounts(wow_dir: &str) -> Result<Vec<crate::AccountInfo>, Box<dyn std::error::Error>> {
    let wtf_path = PathBuf::from(wow_dir).join("WTF").join("Account");
    let mut accounts = Vec::new();

    if !wtf_path.exists() {
        return Ok(accounts);
    }

    for entry in std::fs::read_dir(&wtf_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let sv_file = path.join("SavedVariables").join("TSM_CNScan.lua");
            if sv_file.exists() {
                if let Ok(content) = std::fs::read_to_string(&sv_file) {
                    if let Some((realm_key, region_key)) = extract_keys_from_scan(&content) {
                        accounts.push(crate::AccountInfo {
                            id: entry.file_name().to_string_lossy().to_string(),
                            realm_key,
                            region_key,
                        });
                    }
                }
            }
        }
    }

    Ok(accounts)
}

fn extract_keys_from_scan(content: &str) -> Option<(String, String)> {
    // 匹配扫描记录: "时间#服务器键#区域键#..."
    let re = regex::Regex::new(r##""(\d{9,11})#([^"#]+)#([^"#]+)#"##).ok()?;

    if let Some(caps) = re.captures(content) {
        let realm_key = caps.get(2)?.as_str().to_string();
        let region_key = caps.get(3)?.as_str().to_string();
        return Some((realm_key, region_key));
    }

    None
}

pub async fn perform_sync(config: &AppConfig) -> Result<SyncResult, Box<dyn std::error::Error>> {
    let wow_dir = PathBuf::from(&config.wow_dir);
    if !wow_dir.exists() {
        return Err("游戏目录不存在，请到「配置」页重新选择 Wow.exe".into());
    }

    // 1. 检查必要插件
    install_required_addons(&wow_dir)?;

    // 2. 收集扫描数据
    let mut scans = collect_scans(&wow_dir)?;
    if scans.is_empty() {
        return Err("没有找到扫描记录：请先在游戏里执行 /cnscan scan，然后退出游戏或 /reload".into());
    }
    scans.sort_by_key(|s| s.scanned_at);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;

    // 3. 上传扫描数据（服务端按 realm+scannedAt+uploader 去重）
    let mut result = SyncResult { uploaded: 0, duplicate: 0, skipped: 0, failed: 0 };
    let mut latest: Option<(String, String)> = None;
    let mut last_error: Option<String> = None;

    for scan in &scans {
        match upload_scan(&client, config, scan).await {
            Ok(outcome) => {
                if outcome == "duplicate" {
                    result.duplicate += 1;
                } else {
                    result.uploaded += 1;
                }
                latest = Some((scan.realm_key.clone(), scan.region_key.clone()));
            }
            Err(err) => {
                result.failed += 1;
                last_error = Some(err);
            }
        }
    }

    let (realm_key, region_key) = match latest {
        Some(keys) => keys,
        None => {
            return Err(last_error
                .unwrap_or_else(|| "上传失败".to_string())
                .into())
        }
    };

    // 4. 下载聚合后的 AppData.lua 并写入 AppHelper
    let _bytes = download_appdata(&client, &wow_dir, config, &realm_key, &region_key).await?;

    // 5. 记录签名：下轮巡检没有新数据就不用再传
    if let Some(signature) = scan_signature(&config.wow_dir) {
        save_uploaded_signature(&signature);
    }

    Ok(result)
}

#[derive(Debug, Clone)]
struct ScanRecord {
    scanned_at: i64,
    realm_key: String,
    region_key: String,
    /// (itemString, [(单价, 数量), ...])
    items: Vec<(String, Vec<(u64, u64)>)>,
}

/// 从 SavedVariables 里取出所有扫描行，形如 "时间#服务器#区域#物品=价格x数量;..."
fn parse_scan_file(content: &str) -> Vec<String> {
    let re = match regex::Regex::new(r##""(\d{9,11}#[^"#]+#[^"#]+#[^"]*)""##) {
        Ok(re) => re,
        Err(_) => return Vec::new(),
    };
    re.captures_iter(content)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

fn parse_scan_line(line: &str) -> Option<ScanRecord> {
    let mut parts = line.splitn(4, '#');
    let scanned_at = parts.next()?.trim().parse::<i64>().ok()?;
    let realm_key = parts.next()?.trim().to_string();
    let region_key = parts.next()?.trim().to_string();
    let items_str = parts.next()?;
    if realm_key.is_empty() || region_key.is_empty() {
        return None;
    }

    let mut items = Vec::new();
    for entry in items_str.split(';') {
        let entry = entry.trim();
        let eq = match entry.rfind('=') {
            Some(pos) if pos > 0 => pos,
            _ => continue,
        };
        let item_string = &entry[..eq];
        let mut points: Vec<(u64, u64)> = Vec::new();
        for part in entry[eq + 1..].split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (price, qty) = match part.split_once(|c| c == 'x' || c == 'X') {
                Some((price, qty)) => match (price.trim().parse::<u64>(), qty.trim().parse::<u64>()) {
                    (Ok(p), Ok(q)) => (p, q),
                    _ => continue,
                },
                None => match part.parse::<u64>() {
                    Ok(p) => (p, 1),
                    Err(_) => continue,
                },
            };
            if price == 0 || qty == 0 {
                continue;
            }
            points.push((price, qty));
        }
        if !points.is_empty() {
            items.push((item_string.to_string(), points));
        }
    }

    if items.is_empty() {
        return None;
    }
    Some(ScanRecord { scanned_at, realm_key, region_key, items })
}

/// 扫描所有账号目录下的 TSM_CNScan.lua
fn collect_scans(wow_dir: &Path) -> Result<Vec<ScanRecord>, Box<dyn std::error::Error>> {
    let account_dir = wow_dir.join("WTF").join("Account");
    let mut records = Vec::new();
    if !account_dir.exists() {
        return Ok(records);
    }
    for entry in std::fs::read_dir(&account_dir)? {
        let entry = entry?;
        let scan_file = entry.path().join("SavedVariables").join("TSM_CNScan.lua");
        if !scan_file.is_file() {
            continue;
        }
        let bytes = std::fs::read(&scan_file)?;
        let content = String::from_utf8_lossy(&bytes);
        for line in parse_scan_file(&content) {
            if let Some(record) = parse_scan_line(&line) {
                records.push(record);
            }
        }
    }
    Ok(records)
}

/// 本地记录「已上传到服务器的最新扫描签名」，避免每次启动都重传
fn uploaded_state_path() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".tsm_cn_app_uploaded.json"))
}

pub fn last_uploaded_signature() -> Option<String> {
    let path = uploaded_state_path()?;
    let content = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    value.get("signature")?.as_str().map(|s| s.to_string())
}

fn save_uploaded_signature(signature: &str) {
    let Some(path) = uploaded_state_path() else { return };
    let payload = serde_json::json!({
        "signature": signature,
        "updatedAt": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    });
    if let Ok(text) = serde_json::to_string_pretty(&payload) {
        let _ = std::fs::write(path, text);
    }
}

/// 扫描数据签名：最近一次扫描时间 + 扫描条数；用于判断「有没有新数据」
pub fn scan_signature(wow_dir: &str) -> Option<String> {
    let records = collect_scans(Path::new(wow_dir)).ok()?;
    let latest = records.iter().map(|r| r.scanned_at).max()?;
    Some(format!("{}#{}", latest, records.len()))
}

/// 最近一次扫描所属的服务器/区域，用于下载 AppData
pub fn latest_scope(wow_dir: &str) -> Option<(String, String)> {
    let records = collect_scans(Path::new(wow_dir)).ok()?;
    let latest = records.iter().max_by_key(|r| r.scanned_at)?;
    Some((latest.realm_key.clone(), latest.region_key.clone()))
}

/// 游戏是否正在运行（Wow.exe / WowClassic.exe）
pub fn game_running() -> bool {
    use sysinfo::{ProcessRefreshKind, RefreshKind, System};
    let mut system = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
    );
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    system.processes().values().any(|process| {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        let stem = name.strip_suffix(".exe").unwrap_or(&name);
        matches!(stem, "wow" | "wowclassic" | "wow-64" | "wowt")
    })
}

/// 只拉取（不要求有新数据）：下载聚合后的 AppData.lua
pub async fn pull_appdata(config: &AppConfig) -> Result<usize, String> {
    let (realm_key, region_key) = latest_scope(&config.wow_dir)
        .ok_or_else(|| "还没有扫描记录，无法确定服务器/区域".to_string())?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;
    download_appdata(&client, Path::new(&config.wow_dir), config, &realm_key, &region_key)
        .await
        .map_err(|e| e.to_string())
}
async fn upload_scan(
    client: &reqwest::Client,
    config: &AppConfig,
    scan: &ScanRecord,
) -> Result<String, String> {
    let url = format!("{}/api/v1/auction-scan", config.server_url.trim_end_matches('/'));
    let items: Vec<serde_json::Value> = scan
        .items
        .iter()
        .map(|(item_string, points)| {
            let points: Vec<serde_json::Value> = points
                .iter()
                .map(|(price, qty)| serde_json::json!([price, qty]))
                .collect();
            serde_json::json!([item_string, points])
        })
        .collect();

    let payload = serde_json::json!({
        "realmKey": scan.realm_key,
        "regionKey": scan.region_key,
        "scannedAt": scan.scanned_at,
        "items": items,
    });

    let response = client
        .post(&url)
        .bearer_auth(&config.api_key)
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("上传请求失败: {e}"))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let brief: String = body.chars().take(160).collect();
        return Err(format!("上传失败 HTTP {}: {}", status.as_u16(), brief));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("上传响应解析失败: {e}"))?;
    Ok(body
        .get("result")
        .and_then(|v| v.as_str())
        .unwrap_or("inserted")
        .to_string())
}

async fn download_appdata(
    client: &reqwest::Client,
    wow_dir: &Path,
    config: &AppConfig,
    realm_key: &str,
    region_key: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    let url = format!("{}/api/v1/appdata", config.server_url.trim_end_matches('/'));

    let response = client
        .get(&url)
        .bearer_auth(&config.api_key)
        .query(&[("realm", realm_key), ("region", region_key)])
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {e}"))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let brief: String = body.chars().take(160).collect();
        return Err(format!("下载失败 HTTP {}: {}", status.as_u16(), brief).into());
    }

    let content = response.text().await?;
    if content.trim().lines().count() < 6 {
        return Err("下载的 AppData 内容异常（行数过少）".into());
    }

    let appdata_path = wow_dir
        .join("Interface/AddOns/TradeSkillMaster_AppHelper/AppData.lua");
    if let Some(parent) = appdata_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if appdata_path.exists() {
        let backup = appdata_path.with_extension("lua.bak");
        std::fs::copy(&appdata_path, &backup)?;
    }
    std::fs::write(&appdata_path, content.as_bytes())?;
    println!(
        "AppData.lua 已更新: {} 字节, {} 行",
        content.len(),
        content.lines().count()
    );

    Ok(content.len())
}
fn install_required_addons(wow_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let addons_dir = wow_dir.join("Interface/AddOns");

    // 检查必要的插件是否已安装
    let required_addons = vec![
        "TSM_CNScan",
        "TradeSkillMaster_AppHelper",
    ];

    for addon in required_addons {
        let addon_path = addons_dir.join(addon);
        if !addon_path.exists() {
            // TODO: 从嵌入的资源或从服务器下载插件并安装
            println!("Plugin {} not found, would install from resources", addon);
        }
    }

    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scan_line() {
        let line = "1796811756#Roleplay PvP-Alliance#Forever-CN#i:248687=1100x25,1200x10,1400;i:1234=99";
        let record = parse_scan_line(line).expect("应能解析");
        assert_eq!(record.scanned_at, 1796811756);
        assert_eq!(record.realm_key, "Roleplay PvP-Alliance");
        assert_eq!(record.region_key, "Forever-CN");
        assert_eq!(record.items.len(), 2);
        assert_eq!(record.items[0].0, "i:248687");
        assert_eq!(record.items[0].1, vec![(1100, 25), (1200, 10), (1400, 1)]);
        assert_eq!(record.items[1].1, vec![(99, 1)]);
    }

    #[test]
    fn ignores_broken_lines() {
        assert!(parse_scan_line("not-a-scan").is_none());
        assert!(parse_scan_line("1796811756#realm#region#").is_none());
        assert!(parse_scan_line("1796811756#realm#region#i:1=abc").is_none());
    }

    #[test]
    fn extracts_scan_lines_from_savedvars() {
        let content = "TSM_CNScanDB = {\n\t[\"scans\"] = {\n\t\t\"1796811756#R#G#i:1=10\",\n\t\t\"1796811760#R#G#i:2=20x3\",\n\t},\n}\n";
        let lines = parse_scan_file(content);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("1796811756#R#G#"));
    }


}
