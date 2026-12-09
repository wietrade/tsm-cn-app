use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// 内置服务器地址（非机密，直接写死在程序里）
pub const BUILTIN_SERVER_URL: &str = "https://api-tsmcn.nowhub.org";

/// 内置 API 密钥：编译时由环境变量 TSM_CN_API_KEY 注入，
/// 避免把密钥提交到公开仓库；未注入时为空字符串（同步时会给出明确报错）。
pub fn builtin_api_key() -> &'static str {
    option_env!("TSM_CN_API_KEY").unwrap_or("")
}

fn default_theme() -> String {
    "system".to_string()
}

fn default_close_action() -> String {
    "exit".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub wow_dir: String,
    #[serde(default)]
    pub server_url: String,
    #[serde(default)]
    pub api_key: String,
    pub auto_sync: bool,
    pub interval: u32,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_close_action")]
    pub close_action: String,
    /// 各版本的游戏目录：key 见 versions::DEFINITIONS（retail/classic_era/...）
    #[serde(default)]
    pub game_paths: BTreeMap<String, String>,
}

impl AppConfig {
    pub fn load() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let config_path = Self::config_file()?;

        if !config_path.exists() {
            return Ok(None);
        }

        let content = std::fs::read_to_string(&config_path)?;
        let mut config: AppConfig = serde_json::from_str(&content)?;
        config.apply_builtin_credentials();
        Ok(Some(config))
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_file()?;
        let mut config = self.clone();
        config.apply_builtin_credentials();
        let content = serde_json::to_string_pretty(&config)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }

    /// 服务器地址与 API 密钥固定使用程序内置值，忽略配置文件里的旧值
    pub fn apply_builtin_credentials(&mut self) {
        self.server_url = BUILTIN_SERVER_URL.to_string();
        self.api_key = builtin_api_key().to_string();
    }

    fn config_file() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let home = dirs::home_dir()
            .ok_or("无法获取用户主目录")?;
        Ok(home.join(".tsm_cn_app.json"))
    }
}
