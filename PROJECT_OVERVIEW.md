# TSM CN — 魔兽世界拍卖行数据同步（应用 · 插件 · 后端）

不依赖 TSM Desktop App，把游戏内扫描到的拍卖行价格同步到自建服务器，聚合成
`AppData.lua` 后回灌给 TSM 使用。

**当前版本：** App `1.2.4` · 插件 `TSM_CNScan 2.0.0` · 后端 `2.0.0`
**最后更新：** 2026-12-09

---

## 📁 仓库结构

```
tsm-cn-server/                  # 本地总目录（不是 git 仓库，三个子项目各自独立）
│
├── app/          🖥️ Tauri 桌面应用（Vue 3 + Rust）
│   └── → https://github.com/wietrade/tsm-cn-app
│
├── addon/        🎮 游戏内插件（TSM_CNScan + 第三方 TSM / AppHelper）
│   └── → https://github.com/wietrade/tsm-cn-addon
│
├── backend/      📡 后端服务器（Node.js + SQLite）
│   └── → https://github.com/wietrade/tsm-cn-backend
│
└── 文档
```

## 🌐 线上地址

| 用途 | 地址 |
|------|------|
| API（上传 / 下载 AppData） | `https://api-tsmcn.nowhub.org` |
| 程序更新清单 | `https://www3.nowhub.org/update.json` |
| 插件清单（版本 + 下载） | `https://www1.nowhub.org/addons.json` |
| 兜底 | `https://wietrade.github.io/...` → 自建 API |

服务器：`43.165.167.132`，nginx + Let's Encrypt，systemd 服务 `tsm-cn-server.service`
（部署细节见 [backend/SERVER_DEPLOYMENT_TESTING.md](https://github.com/wietrade/tsm-cn-backend/blob/main/SERVER_DEPLOYMENT_TESTING.md)）。

---

## ✨ 功能

### 桌面应用
- **服务器地址与 API 密钥内置**，用户装完即用，无需填写
- **多游戏目录**：选 `Wow.exe` / `WowClassic.exe` 自动识别版本（至暗之夜 / 经典旧世 / 熊猫人之谜 / 泰坦重铸 / 燃烧的远征 / 无限服）并显示对应图标
- **插件检测与一键安装/更新**：扫描 `Interface\AddOns`，显示 TSM CN Scan / TradeSkillMaster / AppHelper 的安装与版本状态，官方插件可直接下载（sha256 校验后覆盖安装）
- **自动检查更新**：启动时检测程序与插件更新，有新版本在顶部提示
- 外观（跟随系统 / 浅色 / 深色）、关闭窗口可退出或最小化到系统托盘
- 自动同步（可设间隔）、账号目录识别、日志页

### 插件（TSM_CNScan）
- `/cnscan scan` 扫描当前拍卖行全量挂单，结果保存到 `TSM_CNScanDB`
- 配合客户端上传到服务器，不依赖 TSM Desktop App
- 需要同时安装 `TradeSkillMaster` 与 `TradeSkillMaster_AppHelper`（第三方，需自行更新）

### 后端
- `POST /api/v1/auction-scan` 上传扫描（需 API Key）
- `GET /api/v1/appdata` 下载聚合后的 `AppData.lua`（需 API Key）
- `GET /api/v1/status` 统计信息
- `GET /api/v1/addons/manifest`、`GET /addons/<file>` 插件清单与下载
- `GET /api/v1/app/update` 程序更新清单

---

## 🚀 给使用者

1. 从 [Releases](https://github.com/wietrade/tsm-cn-app/releases/latest) 下载并安装（Windows `.msi` / 免安装 `.exe`，macOS `.dmg`）
2. 打开应用 → 「配置」→ 点「浏览」选择你的 `Wow.exe` 或 `WowClassic.exe`
3. 插件状态里若显示「未安装」，直接点「安装」
4. 游戏内 `/cnscan scan` 扫描一次，随后客户端会自动同步
5. TSM 里就能看到价格

> 更新插件前请先完全退出游戏，否则 `AddOns` 目录被占用会替换失败。

## 🛠️ 给开发者

### 应用
```bash
cd app
npm install
npm run dev            # 前端热更新（Tauri 窗口用 npx tauri dev）

# 本地打包（密钥在编译期注入）
$env:TSM_CN_API_KEY="<api-key>"     # PowerShell
npx tauri build
```
详见 [app/README.md](README.md)、[app/BUILD_GUIDE.md](BUILD_GUIDE.md)、[app/DEVELOPMENT.md](DEVELOPMENT.md)。

### 后端
```bash
cd backend
npm test               # 6 个测试套件
npm start              # 需 .env：PORT / HOST / API_KEYS
```

### 发布新版本
| 要发什么 | 怎么做 |
|---|---|
| 应用 | 改版本号（`package.json` / `src-tauri/Cargo.toml` / `src-tauri/tauri.conf.json`）→ `npx tauri build` → 产物放 `app/release/` → 提交 → `git tag vX.Y.Z` + push → CI 出三平台包 → 建 Release → 改 `app/docs/update.json` 的 `latest` |
| 插件 | 打包 `TSM_CNScan-X.Y.Z.zip`（顶层目录必须是 `TSM_CNScan/`）→ 放进 `addon/docs/addons/` → 改 `addon/docs/addons.json` 的 `latest` / `files` |

两个 JSON 都由 GitHub Pages 托管（自定义域名 `www3` / `www1`），改完几十秒生效，**无需重启任何服务**。

---

## 📖 文档索引

| 文档 | 位置 | 说明 |
|------|------|------|
| [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) | 本仓库 | 三个仓库的目录结构、提交与发版命令 |
| [README.md](README.md) | 本仓库 | 应用功能、构建、配置、测试 |
| [BUILD_GUIDE.md](BUILD_GUIDE.md) | 本仓库 | 多平台构建 + 完整发版流程 |
| [DEVELOPMENT.md](DEVELOPMENT.md) | 本仓库 | 开发环境与模块说明 |
| [插件 README](https://github.com/wietrade/tsm-cn-addon/blob/main/README.md) · [PLUGIN_MODIFICATION_GUIDE.md](https://github.com/wietrade/tsm-cn-addon/blob/main/PLUGIN_MODIFICATION_GUIDE.md) | addon 仓库 | 插件说明 / 修改与发版 |
| [DATA_PIPELINE.md](https://github.com/wietrade/tsm-cn-backend/blob/main/DATA_PIPELINE.md) | backend 仓库 | **数据全流程**：扫描 → 上传 → 聚合 → 生成 AppData → TSM 读取 |
| [SERVER_DEPLOYMENT_TESTING.md](https://github.com/wietrade/tsm-cn-backend/blob/main/SERVER_DEPLOYMENT_TESTING.md) | backend 仓库 | 服务端部署与测试 |
| [PROJECT_OVERVIEW.EN.md](PROJECT_OVERVIEW.EN.md) | 本仓库 | English overview |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 本仓库 | 贡献 / 行为准则 |

> `legacy/FINAL_PUSH_GUIDE.md`、`legacy/MULTI_REPO_PUSH_GUIDE.md` 是早期（`frontend/` 目录时代）的推送记录，仅作历史参考。

## 📝 许可证

本项目代码为 GPL-2.0，详见 [LICENSE](LICENSE)。
`TradeSkillMaster*` 属于第三方，遵循其各自许可证，本仓库不主张再分发权利。