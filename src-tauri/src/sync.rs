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

    // 1. 自动安装必要插件
    install_required_addons(&wow_dir)?;

    // 2. 上传扫描数据
    let uploaded = upload_scans(&wow_dir, config).await?;

    // 3. 下载 AppData.lua
    download_appdata(&wow_dir, config).await?;

    Ok(SyncResult {
        uploaded,
        duplicate: 0,
        skipped: 0,
        failed: 0,
    })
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

async fn upload_scans(wow_dir: &Path, config: &AppConfig) -> Result<usize, Box<dyn std::error::Error>> {
    let wtf_path = wow_dir.join("WTF");
    let mut uploaded_count = 0;

    // 遍历所有账号的扫描数据
    if let Ok(accounts) = std::fs::read_dir(wtf_path.join("Account")) {
        for account_entry in accounts {
            if let Ok(entry) = account_entry {
                let scan_file = entry.path()
                    .join("SavedVariables")
                    .join("TSM_CNScan.lua");

                if scan_file.exists() {
                    // 读取扫描数据
                    if let Ok(content) = std::fs::read_to_string(&scan_file) {
                        // 上传到服务器
                        match upload_scan_data(config, &content).await {
                            Ok(count) => uploaded_count += count,
                            Err(e) => eprintln!("Upload failed: {}", e),
                        }
                    }
                }
            }
        }
    }

    Ok(uploaded_count)
}

async fn upload_scan_data(config: &AppConfig, scan_data: &str) -> Result<usize, Box<dyn std::error::Error>> {
    // 构建请求
    let client = reqwest::Client::new();
    let url = format!("{}/api/scan", config.server_url);

    let payload = serde_json::json!({
        "data": scan_data,
        "timestamp": chrono::Utc::now().timestamp(),
    });

    // 发送 POST 请求
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .json(&payload)
        .send()
        .await?;

    if response.status().is_success() {
        // 解析响应，获取上传的项目数
        let result: serde_json::Value = response.json().await?;
        Ok(result.get("uploaded")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as usize)
    } else {
        Err(format!("Upload failed with status: {}", response.status()).into())
    }
}

async fn download_appdata(wow_dir: &Path, config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    // 从服务器获取 AppData.lua
    let client = reqwest::Client::new();
    let url = format!("{}/api/appdata", config.server_url);

    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .send()
        .await?;

    if response.status().is_success() {
        let content = response.bytes().await?;

        // 保存到 TradeSkillMaster_AppHelper 目录
        let appdata_path = wow_dir
            .join("Interface/AddOns/TradeSkillMaster_AppHelper/AppData.lua");

        // 确保目录存在
        if let Some(parent) = appdata_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // 写入文件
        std::fs::write(&appdata_path, content)?;
        println!("AppData.lua downloaded successfully");

        Ok(())
    } else {
        Err(format!("Download failed with status: {}", response.status()).into())
    }
}
