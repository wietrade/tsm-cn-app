# 归档：root 仓库时代的 CI 配置

这里放的是**项目根目录还是 git 仓库时**（`frontend/` 时代）的 GitHub Actions 配置，已失效，仅作留档：

- `build.yml` —— 早期通用构建
- `tauri-build.yml` —— 早期 Tauri 构建（路径、密钥注入方式都已过时）

当前生效的 CI 是 [../../.github/workflows/tauri-build.yml](../../.github/workflows/tauri-build.yml)：
仅 `tag v*` 或手动触发，构建 Windows / macOS / Linux 三平台并上传 artifacts，
构建时通过仓库 Secret `TSM_CN_API_KEY` 注入 API 密钥。