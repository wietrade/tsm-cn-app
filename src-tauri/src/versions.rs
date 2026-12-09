use serde::{Deserialize, Serialize};
use std::path::Path;

/// 魔兽世界的各个版本分支。key 用于配置文件里索引，folder/exe 用于从可执行文件反推版本。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameVersion {
    pub key: String,
    pub name: String,
    pub subtitle: String,
    pub folder: String,
    pub exe: String,
    pub icon: String,
}

const DEFINITIONS: [(&str, &str, &str, &str, &str, &str); 6] = [
    ("retail", "至暗之夜", "正式服 - 至暗之夜", "_retail_", "Wow.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/midnight.svg"),
    ("classic_era", "经典旧世", "怀旧服 - 经典旧世", "_classic_era_", "WowClassic.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/vanilla.svg"),
    ("classic", "熊猫人之谜", "怀旧服 - 熊猫人之谜", "_classic_", "WowClassic.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/mop.svg"),
    ("classic_titan", "泰坦重铸", "时光服 - 泰坦重铸", "_classic_titan_", "WowClassic.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/titan.svg"),
    ("anniversary", "燃烧的远征", "周年服 - 燃烧的远征", "_anniversary_", "WowClassic.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/tbc.svg"),
    ("forever", "魔兽世界无限服", "无限服 - 全新冒险", "_forever_", "Wow.exe",
     "https://cdn.modus.cool/modus/wow/assets/flavors/forever.svg"),
];

pub fn list() -> Vec<GameVersion> {
    DEFINITIONS
        .iter()
        .map(|(key, name, subtitle, folder, exe, icon)| GameVersion {
            key: key.to_string(),
            name: name.to_string(),
            subtitle: subtitle.to_string(),
            folder: folder.to_string(),
            exe: exe.to_string(),
            icon: icon.to_string(),
        })
        .collect()
}

/// 校验用户选中的可执行文件，并按「所在目录名 + 文件名」识别版本。
/// 返回 (版本 key, 该版本的游戏目录)。
pub fn detect_from_exe(exe_path: &str) -> Result<(String, String), String> {
    let path = Path::new(exe_path);
    if !path.is_file() {
        return Err(format!("不是有效的文件: {}", exe_path));
    }

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("无法读取文件名: {}", exe_path))?
        .to_lowercase();

    if file_name != "wow.exe" && file_name != "wowclassic.exe" {
        return Err("请选择 Wow.exe 或 WowClassic.exe".to_string());
    }

    let dir = path
        .parent()
        .ok_or_else(|| format!("无法读取所在目录: {}", exe_path))?;
    let folder = dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();

    for (key, _, _, expected_folder, expected_exe, _) in DEFINITIONS {
        if folder == expected_folder.to_lowercase() && file_name == expected_exe.to_lowercase() {
            return Ok((key.to_string(), dir.to_string_lossy().to_string()));
        }
    }

    Err(format!(
        "无法识别游戏版本：文件是 {}，所在目录是 {}。支持的目录名：_retail_ / _classic_era_ / _classic_ / _classic_titan_ / _anniversary_ / _forever_",
        file_name, folder
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_cover_six_versions() {
        assert_eq!(list().len(), 6);
    }

    #[test]
    fn rejects_missing_file() {
        assert!(detect_from_exe(r"C:\not\exists\_retail_\Wow.exe").is_err());
    }
}
