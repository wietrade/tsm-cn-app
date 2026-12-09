// 程序自身更新检查：依次尝试自定义域名、GitHub Pages、自建 API，任一可用即可。
//   https://www3.nowhub.org/update.json                  （app 仓库 docs/ + 自定义域名）
//   https://wietrade.github.io/tsm-cn-app/update.json    （GitHub Pages 默认域名）
//   https://api-tsmcn.nowhub.org/api/v1/app/update       （自建服务器 data/app-update.json）

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::time::Duration;

use crate::addons::compare_versions;

pub const APP_UPDATE_URLS: &[&str] = &[
    "https://www3.nowhub.org/update.json",
    "https://wietrade.github.io/tsm-cn-app/update.json",
    "https://api-tsmcn.nowhub.org/api/v1/app/update",
];
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManifest {
    pub latest: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default, alias = "published_at")]
    pub published_at: Option<String>,
    #[serde(default, alias = "release_url")]
    pub release_url: Option<String>,
    #[serde(default)]
    pub downloads: Option<Downloads>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Downloads {
    #[serde(default)]
    pub windows: Option<String>,
    #[serde(default)]
    pub macos: Option<String>,
    #[serde(default)]
    pub linux: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub current: String,
    pub latest: Option<String>,
    /// ok | outdated | newer | unknown
    pub state: String,
    pub notes: Option<String>,
    pub published_at: Option<String>,
    pub download_url: Option<String>,
    pub release_url: Option<String>,
    pub error: Option<String>,
}

fn platform_download(downloads: &Option<Downloads>) -> Option<String> {
    let downloads = downloads.as_ref()?;
    let url = if cfg!(target_os = "windows") {
        downloads.windows.clone()
    } else if cfg!(target_os = "macos") {
        downloads.macos.clone()
    } else {
        downloads.linux.clone()
    };
    url.or_else(|| downloads.windows.clone())
}

pub fn evaluate(manifest: &UpdateManifest) -> (String, Option<String>) {
    let state = match compare_versions(CURRENT_VERSION, &manifest.latest) {
        Ordering::Less => "outdated",
        Ordering::Greater => "newer",
        Ordering::Equal => "ok",
    };
    (state.to_string(), platform_download(&manifest.downloads))
}

pub async fn check() -> AppUpdateInfo {
    match fetch().await {
        Ok(manifest) => {
            let (state, download_url) = evaluate(&manifest);
            AppUpdateInfo {
                current: CURRENT_VERSION.to_string(),
                latest: Some(manifest.latest),
                state,
                notes: manifest.notes,
                published_at: manifest.published_at,
                download_url,
                release_url: manifest.release_url,
                error: None,
            }
        }
        Err(err) => AppUpdateInfo {
            current: CURRENT_VERSION.to_string(),
            latest: None,
            state: "unknown".to_string(),
            notes: None,
            published_at: None,
            download_url: None,
            release_url: None,
            error: Some(err),
        },
    }
}

async fn fetch() -> Result<UpdateManifest, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let mut last_error = String::from("没有可用的更新清单地址");
    for url in APP_UPDATE_URLS {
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
        match response.json::<UpdateManifest>().await {
            Ok(manifest) => return Ok(manifest),
            Err(err) => last_error = format!("{url}: {err}"),
        }
    }
    Err(last_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(latest: &str) -> UpdateManifest {
        UpdateManifest {
            latest: latest.to_string(),
            notes: None,
            published_at: None,
            release_url: Some("https://example.com/r".to_string()),
            downloads: Some(Downloads {
                windows: Some("https://example.com/win".to_string()),
                macos: None,
                linux: None,
            }),
        }
    }

    #[test]
    fn compares_against_current_version() {
        let (state, _) = evaluate(&manifest(CURRENT_VERSION));
        assert_eq!(state, "ok");
        let (state, _) = evaluate(&manifest("99.0.0"));
        assert_eq!(state, "outdated");
        let (state, _) = evaluate(&manifest("0.0.1"));
        assert_eq!(state, "newer");
    }

    #[test]
    fn reads_camel_case_manifest() {
        let json = r#"{"latest":"1.2.0","publishedAt":"2026-12-09","releaseUrl":"https://e/r","downloads":{"windows":"https://e/w"}}"#;
        let manifest: UpdateManifest = serde_json::from_str(json).unwrap();
        assert_eq!(manifest.published_at.as_deref(), Some("2026-12-09"));
        assert_eq!(manifest.release_url.as_deref(), Some("https://e/r"));
        let (_, download) = evaluate(&manifest);
        assert!(download.is_some());
    }
}
