// 插件（AddOn）检测：扫描游戏目录下 Interface\AddOns，读取 .toc 里的版本号，
// 与服务器清单（/api/v1/addons/manifest）里的最新版本比较，给出「未安装 / 需更新 / 已最新」。

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 服务器清单拿不到时的兜底列表（只判断是否安装，不提供下载）
pub const FALLBACK_ADDONS: &[(&str, &str, bool)] = &[
    ("TSM_CNScan", "TSM CN Scan", true),
    ("TradeSkillMaster", "TradeSkillMaster", true),
    ("TradeSkillMaster_AppHelper", "TSM App Helper", true),
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonStatus {
    pub id: String,
    pub title: String,
    pub required: bool,
    pub installed: bool,
    pub version: Option<String>,
    pub latest: Option<String>,
    pub download_url: Option<String>,
    pub sha256: Option<String>,
    /// missing | outdated | ok | newer | installed
    pub state: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestAddon {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub required: Option<bool>,
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default, rename = "downloadUrl")]
    pub download_url: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ManifestResponse {
    #[serde(default)]
    addons: Vec<ManifestAddon>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonCheck {
    pub addons_dir: String,
    pub dir_exists: bool,
    /// server | fallback
    pub manifest_source: String,
    pub manifest_error: Option<String>,
    pub addons: Vec<AddonStatus>,
}

/// 由 Wow.exe / WowClassic.exe 路径推出 Interface\AddOns 目录
pub fn addons_dir(exe_path: &str) -> Option<PathBuf> {
    let path = Path::new(exe_path);
    let version_dir = if path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false)
    {
        path.parent()?
    } else {
        path
    };
    Some(version_dir.join("Interface").join("AddOns"))
}

/// 解析 .toc：返回 (Version, Interface)
pub fn parse_toc(text: &str) -> (Option<String>, Option<String>) {
    let mut version = None;
    let mut interface = None;
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("##") {
            let rest = line[2..].trim_start();
            if let Some((key, value)) = rest.split_once(':') {
                let key = key.trim().to_ascii_lowercase();
                let value = value.trim();
                if key == "version" && version.is_none() {
                    version = Some(value.to_string());
                } else if key == "interface" && interface.is_none() {
                    interface = Some(value.to_string());
                }
            }
        }
    }
    (version, interface)
}

/// 去掉 v 前缀与多余空白，便于比较
fn normalize_version(v: &str) -> String {
    let trimmed = v.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    stripped.trim().to_string()
}

/// 逐段数字比较：2.10.1 > 2.9.9
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let an = normalize_version(a);
    let bn = normalize_version(b);
    let mut ai = an.split('.');
    let mut bi = bn.split('.');
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return Ordering::Equal,
            (x, y) => {
                let xs = x.unwrap_or("0");
                let ys = y.unwrap_or("0");
                let ord = match (xs.parse::<u64>(), ys.parse::<u64>()) {
                    (Ok(p), Ok(q)) => p.cmp(&q),
                    _ => xs.to_ascii_lowercase().cmp(&ys.to_ascii_lowercase()),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// 读取某个插件目录下的 .toc（优先 <id>.toc，否则取第一个 .toc）
fn read_addon_toc(addons_dir: &Path, id: &str) -> Option<(Option<String>, Option<String>)> {
    let dir = addons_dir.join(id);
    if !dir.is_dir() {
        return None;
    }
    let preferred = dir.join(format!("{}.toc", id));
    let toc = if preferred.is_file() {
        Some(preferred)
    } else {
        std::fs::read_dir(&dir).ok().and_then(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .find(|p| {
                    p.extension()
                        .map(|ext| ext.eq_ignore_ascii_case("toc"))
                        .unwrap_or(false)
                })
        })
    }?;
    let bytes = std::fs::read(&toc).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(parse_toc(&text))
}

fn state_of(installed: bool, version: Option<&str>, latest: Option<&str>) -> &'static str {
    match (installed, version, latest) {
        (false, _, _) => "missing",
        (true, _, None) => "installed",
        (true, Some(v), Some(l)) => match compare_versions(v, l) {
            Ordering::Less => "outdated",
            Ordering::Greater => "newer",
            Ordering::Equal => "ok",
        },
        (true, None, Some(_)) => "outdated",
    }
}

/// 插件清单地址：优先插件仓库的自定义域名，其次 GitHub Pages，最后回退自建 API
pub const ADDON_MANIFEST_URLS: &[&str] = &[
    "https://www1.nowhub.org/addons.json",
    "https://wietrade.github.io/tsm-cn-addon/addons.json",
    "https://api-tsmcn.nowhub.org/api/v1/addons/manifest",
];

fn source_of(url: &str) -> &'static str {
    if url.contains("nowhub.org") {
        "pages-domain"
    } else if url.contains("github.io") {
        "github"
    } else {
        "api"
    }
}

async fn fetch_manifest() -> Result<(&'static str, Vec<ManifestAddon>), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let mut last_error = String::from("没有可用的插件清单地址");
    for url in ADDON_MANIFEST_URLS {
        let response = match client.get(*url).header("Accept", "application/json").send().await {
            Ok(response) => response,
            Err(err) => {
                last_error = format!("{url}: {err}");
                continue;
            }
        };
        if !response.status().is_success() {
            last_error = format!("{url}: HTTP {}", response.status().as_u16());
            continue;
        }
        match response.json::<ManifestResponse>().await {
            Ok(body) if !body.addons.is_empty() => return Ok((source_of(url), body.addons)),
            Ok(_) => last_error = format!("{url}: 清单为空"),
            Err(err) => last_error = format!("{url}: {err}"),
        }
    }
    Err(last_error)
}

pub async fn check(exe_path: &str) -> AddonCheck {
    let dir = addons_dir(exe_path);
    let dir_exists = dir.as_ref().map(|d| d.is_dir()).unwrap_or(false);

    let (manifest, source, error) = match fetch_manifest().await {
        Ok((source, list)) => (list, source, None),
        Err(err) => (fallback_list(), "fallback", Some(err)),
    };

    let addons = evaluate(dir.as_deref().filter(|d| d.is_dir()), &manifest);

    AddonCheck {
        addons_dir: dir.map(|d| d.to_string_lossy().to_string()).unwrap_or_default(),
        dir_exists,
        manifest_source: source.to_string(),
        manifest_error: error,
        addons,
    }
}

/// 本地扫描 + 清单比对（不涉及网络，便于单测）
pub fn evaluate(addons_dir: Option<&Path>, manifest: &[ManifestAddon]) -> Vec<AddonStatus> {
    manifest
        .iter()
        .map(|item| {
            let toc = addons_dir.and_then(|d| read_addon_toc(d, &item.id));
            let installed = toc.is_some();
            let version = toc.as_ref().and_then(|(v, _)| v.clone());
            let latest = item.latest.clone();
            let state = state_of(installed, version.as_deref(), latest.as_deref()).to_string();
            AddonStatus {
                id: item.id.clone(),
                title: item.title.clone().unwrap_or_else(|| item.id.clone()),
                required: item.required.unwrap_or(true),
                installed,
                version,
                latest,
                download_url: item.download_url.clone(),
                sha256: item.sha256.clone(),
                state,
            }
        })
        .collect()
}

fn fallback_list() -> Vec<ManifestAddon> {
    FALLBACK_ADDONS
        .iter()
        .map(|(id, title, required)| ManifestAddon {
            id: id.to_string(),
            title: Some(title.to_string()),
            required: Some(*required),
            latest: None,
            download_url: None,
            sha256: None,
        })
        .collect()
}

async fn download(url: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("下载失败: HTTP {}", response.status().as_u16()));
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    Ok(bytes.to_vec())
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

/// 把压缩包解到 <AddOns>/<addon_id>/，要求包内所有条目都在该目录下
fn extract_addon(addons_dir: &Path, addon_id: &str, bytes: &[u8]) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| format!("压缩包损坏: {e}"))?;

    let mut names: Vec<(usize, String, bool)> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().replace('\\', "/");
        let is_dir = entry.is_dir();
        if name.split('/').next() != Some(addon_id) || name.contains("..") {
            return Err(format!("压缩包结构不对（应以 {addon_id}/ 开头）: {name}"));
        }
        names.push((i, name, is_dir));
    }

    let target = addons_dir.join(addon_id);
    if target.exists() {
        std::fs::remove_dir_all(&target)
            .map_err(|e| format!("无法替换旧版本（游戏可能正在运行，请先关闭游戏）: {e}"))?;
    }
    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;

    for (index, name, is_dir) in names {
        let out = addons_dir.join(&name);
        if !out.starts_with(addons_dir) {
            return Err(format!("非法路径: {name}"));
        }
        if is_dir {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let mut file = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 下载并安装最新版插件，成功后重新检测并返回最新状态
pub async fn install_and_recheck(
    exe_path: &str,
    addon_id: &str,
) -> Result<AddonCheck, String> {
    let addons_dir = addons_dir(exe_path).ok_or_else(|| "游戏目录不正确".to_string())?;
    if !addons_dir.is_dir() {
        return Err(format!("找不到插件目录: {}", addons_dir.display()));
    }

    let (_, manifest) = fetch_manifest().await.map_err(|e| format!("获取插件清单失败: {e}"))?;
    let entry = manifest
        .iter()
        .find(|a| a.id == addon_id)
        .ok_or_else(|| format!("服务器清单里没有 {addon_id}"))?;
    let url = entry
        .download_url
        .clone()
        .ok_or_else(|| format!("{addon_id} 没有提供下载地址"))?;

    let bytes = download(&url).await?;
    if let Some(expected) = entry.sha256.as_deref() {
        let actual = sha256_hex(&bytes);
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(format!("校验失败：期望 {expected}，实际 {actual}"));
        }
    }
    extract_addon(&addons_dir, addon_id, &bytes)?;
    Ok(check(exe_path).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_toc_version_and_interface() {
        let text = "## Interface: 16001\n## Title: TSM CN Scan\n## Version: 2.0.0\n## SavedVariables: X\n\nA.lua\n";
        let (version, interface) = parse_toc(text);
        assert_eq!(version.as_deref(), Some("2.0.0"));
        assert_eq!(interface.as_deref(), Some("16001"));
    }

    #[test]
    fn compares_versions_numerically() {
        assert_eq!(compare_versions("2.10.1", "2.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("v4.15.12", "4.15.12"), Ordering::Equal);
        assert_eq!(compare_versions("2.0", "2.0.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.9.9", "2.0.0"), Ordering::Less);
    }

    #[test]
    fn derives_addons_dir_from_exe() {
        let dir = addons_dir(r"D:\WoW\_retail_\Wow.exe").unwrap();
        assert!(dir.ends_with(Path::new("_retail_").join("Interface").join("AddOns")));
    }

    #[test]
    fn computes_states() {
        assert_eq!(state_of(false, None, Some("2.0.0")), "missing");
        assert_eq!(state_of(true, Some("1.9.0"), Some("2.0.0")), "outdated");
        assert_eq!(state_of(true, Some("2.0.0"), Some("2.0.0")), "ok");
        assert_eq!(state_of(true, Some("3.0.0"), Some("2.0.0")), "newer");
        assert_eq!(state_of(true, Some("4.15.12"), None), "installed");
    }

    #[test]
    fn evaluates_real_addon_folders() {        let root = std::env::temp_dir().join(format!("tsm-addons-test-{}", std::process::id()));
        let addons = root.join("_retail_").join("Interface").join("AddOns");
        let scan = addons.join("TSM_CNScan");
        std::fs::create_dir_all(&scan).unwrap();
        std::fs::write(
            scan.join("TSM_CNScan.toc"),
            "## Interface: 16001\n## Version: 1.9.0\n\nTSM_CNScan.lua\n",
        )
        .unwrap();
        let tsm = addons.join("TradeSkillMaster");
        std::fs::create_dir_all(&tsm).unwrap();
        std::fs::write(tsm.join("TradeSkillMaster.toc"), "## Version: v4.15.12\n").unwrap();

        let manifest = vec![
            ManifestAddon { id: "TSM_CNScan".into(), title: None, required: Some(true), latest: Some("2.0.0".into()), download_url: None, sha256: None },
            ManifestAddon { id: "TradeSkillMaster".into(), title: None, required: Some(true), latest: Some("4.15.12".into()), download_url: None, sha256: None },
            ManifestAddon { id: "TradeSkillMaster_AppHelper".into(), title: Some("TSM App Helper".into()), required: Some(true), latest: None, download_url: None, sha256: None },
        ];
        let result = evaluate(Some(&addons), &manifest);
        assert_eq!(result[0].state, "outdated");
        assert_eq!(result[0].version.as_deref(), Some("1.9.0"));
        assert_eq!(result[1].state, "ok");
        assert_eq!(result[2].state, "missing");
        assert_eq!(result[2].title, "TSM App Helper");

        std::fs::remove_dir_all(&root).ok();
    }

    fn build_zip(entries: &[(&str, &str)]) -> Vec<u8> {
        use std::io::Write;
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut buf);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, content) in entries {
                writer.start_file(*name, options).unwrap();
                writer.write_all(content.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn installs_zip_over_addon_folder() {
        let root = std::env::temp_dir().join(format!("tsm-addons-zip-{}", std::process::id()));
        let addons = root.join("_retail_").join("Interface").join("AddOns");
        let old = addons.join("TSM_CNScan");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("obsolete.lua"), "-- 旧文件应被清掉").unwrap();
        std::fs::write(old.join("TSM_CNScan.toc"), "## Version: 1.0.0\n").unwrap();

        let bytes = build_zip(&[
            ("TSM_CNScan/TSM_CNScan.toc", "## Interface: 16001\n## Version: 2.0.0\n"),
            ("TSM_CNScan/TSM_CNScan.lua", "-- lua"),
        ]);
        assert_eq!(sha256_hex(&bytes).len(), 64);
        extract_addon(&addons, "TSM_CNScan", &bytes).unwrap();

        assert!(!old.join("obsolete.lua").exists(), "旧文件应被清掉");
        assert!(old.join("TSM_CNScan.lua").exists());
        let content = std::fs::read_to_string(old.join("TSM_CNScan.toc")).unwrap();
        let (version, _) = parse_toc(&content);
        assert_eq!(version.as_deref(), Some("2.0.0"));

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn rejects_zip_outside_addon_folder() {
        let root = std::env::temp_dir().join(format!("tsm-addons-evil-{}", std::process::id()));
        let addons = root.join("_retail_").join("Interface").join("AddOns");
        std::fs::create_dir_all(&addons).unwrap();

        let wrong_top = build_zip(&[("Other/evil.lua", "x")]);
        assert!(extract_addon(&addons, "TSM_CNScan", &wrong_top).is_err());

        let traversal = build_zip(&[("TSM_CNScan/../../evil.lua", "x")]);
        assert!(extract_addon(&addons, "TSM_CNScan", &traversal).is_err());

        std::fs::remove_dir_all(&root).ok();
    }
}
