# Tauri App 多平台构建指南

**状态：** 2026-12-09 完成  
**目标：** 在 Windows、macOS、Linux 上生成可发行的可执行文件

## 前置准备

### 所有平台共需
1. Node.js 18+ 和 npm
2. Git
3. 至少 5GB 磁盘空间
4. 稳定网络连接

### Windows 要求
- Windows 7、8、10、11（64-bit）
- Rust 1.70+（从 https://rustup.rs 安装）
- Visual Studio Build Tools 2022（MSVC 工具链）
  ```bash
  # 或通过 winget
  winget install Microsoft.VisualStudio.BuildTools
  ```

### macOS 要求
- macOS 10.14+
- Xcode Command Line Tools
  ```bash
  xcode-select --install
  ```
- Rust 1.70+
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### Linux 要求
- Ubuntu 20.04+ / Debian 11+ 或其他 Linux 发行版
- Rust 1.70+
- 构建依赖：
  ```bash
  sudo apt-get install -y \
    libwebkit2gtk-4.1-dev \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
  ```

## 构建步骤

### 1. 克隆和安装

```bash
git clone https://github.com/wietrade/tsm-cn-app.git
cd tsm-cn-server/app
npm install
```

### 2. 开发测试（可选）

在提交构建前，先在开发模式测试功能：

```bash
# 启动开发模式（带热重载）
npm run tauri dev
```

在应用中测试：
- 游戏目录检测
- 账号识别
- 同步流程
- 日志显示

> ⚠️ **必须注入 API 密钥**：服务器地址写死在 `src-tauri/src/config.rs`，但 API 密钥是编译期从环境变量读的（`option_env!("TSM_CN_API_KEY")`）。不注入的话，打出来的包同步会报「内置 API 密钥缺失」。
>
> ```powershell
> $env:TSM_CN_API_KEY="<你的密钥>"      # PowerShell
> ```
> ```bash
> export TSM_CN_API_KEY="<你的密钥>"    # bash / zsh
> ```

### 3. 生成发布版本
#### 在 Windows 上构建 EXE

```bash
npx tauri build
# 输出：src-tauri/target/release/tsm-cn-app.exe + bundle/msi/*.msi
```

**测试 EXE：**
1. 双击运行
2. 验证界面正常显示
3. 测试游戏目录自动检测
4. 测试同步功能

#### 在 macOS 上构建 DMG

```bash
npx tauri build
# 输出：src-tauri/target/release/bundle/dmg/*.dmg
```

**测试 DMG：**
1. 打开 DMG 文件
2. 拖拽应用到应用程序文件夹
3. 从应用程序启动
4. 验证功能

#### 在 Linux 上构建 AppImage

```bash
npx tauri build
# 输出：src-tauri/target/release/bundle/appimage/tsm-cn-app_*.AppImage (~25-35 MB)
```

**测试 AppImage：**
```bash
chmod +x tsm-cn-app_*.AppImage
./tsm-cn-app_*.AppImage
```

## 文件大小对比

| 平台 | 文件大小 | 格式 |
|------|---------|------|
| Windows | 30-40 MB | EXE |
| macOS | 35-45 MB | DMG |
| Linux | 25-35 MB | AppImage |

**说明：** 大小包含完整的 Rust 运行时和所有依赖

## 常见问题

### Q: 编译失败，提示缺少依赖？

**A:** 
1. 确保已安装 Rust：`rustc --version`
2. 更新 Rust：`rustup update`
3. 清空构建缓存：`rm -rf src-tauri/target`
4. 重新构建：`npx tauri build`

### Q: 在 macOS 上编译很慢？

**A:** 这是正常的。第一次编译需要编译 Rust 和所有依赖，可能需要 5-10 分钟。后续增量编译会快得多。

### Q: 在 Linux 上出现 libwebkit 错误？

**A:** 安装缺失的依赖：
```bash
sudo apt-get install libwebkit2gtk-4.1-dev
```

### Q: 生成的文件大小太大了？

**A:** 这是正常的。Tauri 应用包含完整的 Chromium 引擎。如需减小，可以配置 `Cargo.toml`：
```toml
[profile.release]
opt-level = "z"      # 最小化大小
lto = true           # 链接时优化
strip = true         # 移除符号
```

### Q: 如何签名应用（企业发布）？

**A:** 参考 Tauri 官方文档的代码签名部分。需要有效的开发者证书。

## 发布工作流（概要）

1. 本地 `npx tauri build` 自测 → 得到 exe / MSI
2. 提交并打标签 `git tag vX.Y.Z` 推送 → GitHub Actions 自动构建三平台
3. 建 Release 挂上安装包
4. 改 `docs/update.json` 的 `latest` → 客户端启动即提示更新

完整命令见下方「发布一个版本（完整流程）」。

## 验证检查清单

构建完成后，检查以下项：

- [ ] 应用可以启动
- [ ] 游戏目录自动检测正常
- [ ] 账号列表正确显示
- [ ] 同步流程可以启动
- [ ] 日志输出清晰
- [ ] 配置可以保存
- [ ] 没有控制台错误

## 性能基准

| 操作 | 时间 |
|------|------|
| 首次编译 | 5-10 分钟 |
| 增量编译 | 10-30 秒 |
| 应用启动 | 0.5-1 秒 |
| 内存占用 | 20-50 MB |

## 资源链接

- [Tauri 官方文档](https://tauri.app/start/)
- [Rust 官方文档](https://www.rust-lang.org/learn)
- [Vue 3 官方文档](https://vuejs.org/guide/)

## 发布一个版本（完整流程）

当前 CI 已配好（`.github/workflows/tauri-build.yml`，仅 `tag v*` 或手动触发）。

### 1. 改版本号（三处必须一致）

- `package.json` → `"version"`
- `src-tauri/Cargo.toml` → `version`
- `src-tauri/tauri.conf.json` → `"version"`

### 2. 本地打包并自测

```powershell
$env:TSM_CN_API_KEY="<api-key>"
npx tauri build
# 产物：src-tauri/target/release/tsm-cn-app.exe
#       src-tauri/target/release/bundle/msi/TSM CN App_<版本>_x64_en-US.msi

# 复制到项目内分发目录（不要放到项目外/其他盘）
New-Item -ItemType Directory -Force -Path release | Out-Null
Copy-Item src-tauri/target/release/tsm-cn-app.exe release\ -Force
Copy-Item "src-tauri/target/release/bundle/msi/TSM CN App_<版本>_x64_en-US.msi" release\ -Force
```

> **约定**：可分发文件统一放 `app/release/`（已加入 .gitignore，不进仓库）；
> `src-tauri/target/` 是中间产物，每次构建会累积旧的 MSI，可随时清理。

### 3. 提交 + 打标签（会触发 CI 三平台构建）

```bash
git add -A
git commit -m "chore: 版本号升至 X.Y.Z"
git push origin main

git tag -a vX.Y.Z -m "TSM CN App vX.Y.Z"
git push origin vX.Y.Z
```

> CI 需要仓库 Secret `TSM_CN_API_KEY`（Settings → Secrets and variables → Actions），
> 否则 CI 产出的包没有密钥。本地打包用环境变量，二者互不影响。

### 4. 建 Release

```bash
gh release create vX.Y.Z --title "TSM CN App vX.Y.Z" --notes-file notes.md \
  "TSM CN App_X.Y.Z_x64_en-US.msi" tsm-cn-app.exe
# 需要 macOS 包时，从 CI artifacts 下载 *aarch64.dmg 再 gh release upload
```

### 5. 更新线上清单（客户端下次启动就会提示更新）

改 `docs/update.json`：

```json
{
  "latest": "X.Y.Z",
  "publishedAt": "YYYY-MM-DD",
  "releaseUrl": "https://github.com/wietrade/tsm-cn-app/releases/latest",
  "notes": "本版变更",
  "downloads": { "windows": "...", "macos": "...", "linux": "..." }
}
```

推送后 GitHub Pages 几十秒生效，地址：`https://www3.nowhub.org/update.json`。
同时建议同步一份到服务器（`backend/data/app-update.json` → `/api/v1/app/update`）作为兜底。

## 下一步

1. ✅ 完成本地构建和测试
2. ✅ GitHub Actions 自动构建（tag 触发）
3. ✅ 创建 Release 页面
4. ⏳ 分享给用户使用

---

**提示：** 如果遇到问题，查看完整的编译输出日志，通常能找到问题原因。
