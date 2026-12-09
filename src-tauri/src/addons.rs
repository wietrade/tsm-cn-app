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

async fn fetch_manifest(server_url: &str) -> Result<Vec<ManifestAddon>, String> {
    let url = format!("{}/api/v1/addons/manifest", server_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status().as_u16()));
    }
    let body: ManifestResponse = response.json().await.map_err(|e| e.to_string())?;
    Ok(body.addons)
}

pub async fn check(server_url: &str, exe_path: &str) -> AddonCheck {
    let dir = addons_dir(exe_path);
    let dir_exists = dir.as_ref().map(|d| d.is_dir()).unwrap_or(false);

    let (manifest, source, error) = match fetch_manifest(server_url).await {
        Ok(list) if !list.is_empty() => (list, "server", None),
        Ok(_) => (
            fallback_list(),
            "fallback",
            Some("服务器清单为空".to_string()),
        ),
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
        })
        .collect()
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
    fn evaluates_real_addon_folders() {
        let root = std::env::temp_dir().join(format!("tsm-addons-test-{}", std::process::id()));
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
            ManifestAddon { id: "TSM_CNScan".into(), title: None, required: Some(true), latest: Some("2.0.0".into()), download_url: None },
            ManifestAddon { id: "TradeSkillMaster".into(), title: None, required: Some(true), latest: Some("4.15.12".into()), download_url: None },
            ManifestAddon { id: "TradeSkillMaster_AppHelper".into(), title: Some("TSM App Helper".into()), required: Some(true), latest: None, download_url: None },
        ];
        let result = evaluate(Some(&addons), &manifest);
        assert_eq!(result[0].state, "outdated");
        assert_eq!(result[0].version.as_deref(), Some("1.9.0"));
        assert_eq!(result[1].state, "ok");
        assert_eq!(result[2].state, "missing");
        assert_eq!(result[2].title, "TSM App Helper");

        std::fs::remove_dir_all(&root).ok();
    }
}
