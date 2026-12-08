use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub wow_dir: String,
    pub server_url: String,
    pub api_key: String,
    pub auto_sync: bool,
    pub interval: u32,
}

impl AppConfig {
    pub fn load() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let config_path = Self::config_file()?;

        if !config_path.exists() {
            return Ok(None);
        }

        let content = std::fs::read_to_string(&config_path)?;
        let config: AppConfig = serde_json::from_str(&content)?;
        Ok(Some(config))
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_file()?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_file() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let home = dirs::home_dir()
            .ok_or("无法获取用户主目录")?;
        Ok(home.join(".tsm_cn_app.json"))
    }
}
