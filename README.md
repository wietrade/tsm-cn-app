# Tauri 版 TSM CN App — 项目说明

> 整个项目（应用 + 插件 + 后端）的总览见 [PROJECT_OVERVIEW.md](PROJECT_OVERVIEW.md)，目录结构见 [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md)。

## 简介

跨平台桌面客户端：扫描游戏内的拍卖行数据 → 上传服务器 → 拉回聚合好的 `AppData.lua`。
技术栈 **Vue 3 + Tauri v2 + Rust**，窗口 620×520，内存占用 ~20-50 MB。

**当前版本：** 1.2.4

## 功能一览

| 页面 | 功能 |
|------|------|
| ⚙️ 配置 | 添加游戏目录（多行，＋号增加）；选择 `Wow.exe` / `WowClassic.exe` 自动识别版本；目录下方显示插件安装/版本状态，可一键「安装 / 更新」 |
| 👤 账号 | 自动识别 `WTF\Account` 下的账号，选择要同步的角色 |
| 🔄 同步 | 手动同步、自动同步开关与间隔、进度与结果 |
| 📋 日志 | 运行日志（成功/警告/错误分级） |
| 🎨 设置 | 外观（跟随系统/浅色/深色）、关闭窗口时（退出/最小化到托盘）、版本与更新 |

**其他**
- 服务器地址与 API 密钥**内置**，界面不提供填写
- 启动时自动检查程序更新与插件更新；有新版本时顶部显示提示条
- 系统托盘图标：左键恢复窗口，右键菜单「显示主窗口 / 退出」

## 项目组织

```
app/
├── src/
│   ├── App.vue                 主界面（所有页面 + 样式）
│   └── main.js
├── src-tauri/
│   ├── src/
│   │   ├── main.rs             入口、托盘、命令注册
│   │   ├── config.rs           配置（内置凭据、主题、托盘、game_paths）
│   │   ├── versions.rs         6 个游戏版本定义与目录识别（含单测）
│   │   ├── addons.rs           插件扫描 / 清单比对 / 下载安装（含单测）
│   │   ├── update.rs           程序更新检查（含单测）
│   │   ├── sync.rs             上传扫描、下载 AppData、目录/账号识别
│   │   └── scheduler.rs        自动同步调度
│   ├── capabilities/default.json  Tauri v2 权限（core / dialog / opener）
│   ├── tauri.conf.json         窗口与打包配置
│   └── Cargo.toml
├── docs/update.json            程序更新清单（GitHub Pages 托管）
├── .github/workflows/          tag v* 触发三平台构建
├── package.json · vite.config.js · index.html
└── README.md · BUILD_GUIDE.md · DEVELOPMENT.md
```

## 快速开始

```bash
cd app
npm install
npm run dev                # 只跑前端（浏览器预览 http://localhost:5173）
npx tauri dev              # 跑完整桌面应用
```

## 构建发布版

```bash
$env:TSM_CN_API_KEY="<api-key>"    # PowerShell（密钥在编译期注入，不写进仓库）
npx tauri build
```

产物：`src-tauri/target/release/tsm-cn-app.exe`、`bundle/msi/*.msi`。
详见 [BUILD_GUIDE.md](BUILD_GUIDE.md)。

## 内置地址

| 用途 | 地址 |
|------|------|
| API | `https://api-tsmcn.nowhub.org`（`src-tauri/src/config.rs`） |
| 程序更新清单 | `https://www3.nowhub.org/update.json`（`src-tauri/src/update.rs`） |
| 插件清单 | `https://www1.nowhub.org/addons.json`（`src-tauri/src/addons.rs`） |

三处都带兜底（github.io → 自建 API），换域名只需改这三个常量。

## 配置文件

`%USERPROFILE%\.tsm_cn_app.json`（macOS/Linux 为 `~/.tsm_cn_app.json`）：

```json
{
  "wow_dir": "D:\\Games\\World of Warcraft\\_retail_",
  "theme": "system",
  "close_action": "exit",
  "auto_sync": true,
  "interval": 15,
  "game_paths": { "retail": "D:\\...\\_retail_\\Wow.exe" }
}
```

`server_url` / `api_key` 会被程序内置值覆盖，无需手写。

## 测试

```bash
cd src-tauri
cargo test --release     # 11 项：版本识别、插件扫描/解压、更新比较
```