# TSM CN - 项目总目录结构

项目分为 3 个独立的 GitHub 仓库，`I:\tsm-cn-server` 只是本地总目录（本身不是 git 仓库）。

## 📁 目录结构

```
I:\tsm-cn-server/                    # 本地总目录
│
├── app/                             # 🖥️ Tauri 桌面应用
│   ├── src/                         # Vue 3 前端（App.vue 单文件界面）
│   ├── src-tauri/                   # Rust 端
│   │   ├── src/main.rs              # 入口、托盘、所有命令
│   │   ├── src/config.rs            # 配置（内置服务器地址/密钥、主题、托盘、游戏目录）
│   │   ├── src/versions.rs          # 6 个游戏版本定义 + 目录识别
│   │   ├── src/addons.rs            # 插件扫描 / 清单比对 / 下载安装
│   │   ├── src/update.rs            # 程序自身更新检查
│   │   ├── src/sync.rs              # 上传扫描 + 下载 AppData
│   │   ├── src/scheduler.rs         # 自动同步调度
│   │   ├── capabilities/default.json# Tauri v2 权限（core / dialog / opener）
│   │   └── tauri.conf.json          # Tauri 配置（窗口 620×520，版本号）
│   ├── docs/                        # GitHub Pages：update.json（程序更新清单）
│   ├── .github/workflows/            # CI：tag v* 触发三平台构建
│   ├── README.md · BUILD_GUIDE.md · DEVELOPMENT.md
│   │
│   📤 https://github.com/wietrade/tsm-cn-app.git
│
├── addon/                           # 🎮 游戏内插件
│   ├── TSM_CNScan/                  # 自研扫描插件（Version 2.0.0）
│   ├── TradeSkillMaster/            # 第三方（遵循其许可证，不再分发）
│   ├── TradeSkillMaster_AppHelper/  # 第三方
│   ├── docs/                        # GitHub Pages：addons.json + addons/*.zip
│   ├── README.md · PLUGIN_MODIFICATION_GUIDE.md
│   │
│   📤 https://github.com/wietrade/tsm-cn-addon.git
│
├── backend/                         # 📡 后端服务器（Node.js + SQLite）
│   ├── src/app.js                   # 路由：扫描上传 / AppData / 清单 / 程序更新
│   ├── src/addons.js                # 插件清单读取与下载
│   ├── src/db.js · aggregate/ · appdata/
│   ├── test/                        # 6 个测试套件（npm test）
│   ├── data/                        # 运行时数据：tsm-cn.db、addons.json、addons/*.zip、app-update.json
│   ├── .env.example
│   ├── tools/appdata-verify/        # 用 TSM 源码原文验证 AppData.lua（fengari）
│   ├── DATA_PIPELINE.md         # 数据全流程（扫描 → 上传 → 聚合 → 下载 → TSM）
│   ├── SERVER_DEPLOYMENT_TESTING.md
│   └── APPDATA_FORMAT.md        # AppData.lua 格式与 TSM 读取方式（含踩坑）
│   │
│   📤 https://github.com/wietrade/tsm-cn-backend.git
│
└── 其他
    ├── README.md / README.EN.md     # 主说明（中/英）
    ├── PROJECT_STRUCTURE.md         # 本文件
    ├── CONTRIBUTING.md · CODE_OF_CONDUCT.md · LICENSE
    └── FINAL_PUSH_GUIDE.md · MULTI_REPO_PUSH_GUIDE.md  # 历史文档（frontend/ 时代）
```

## 🌐 线上地址

| 用途 | 地址 |
|------|------|
| API | `https://api-tsmcn.nowhub.org` |
| 程序更新清单 | `https://www3.nowhub.org/update.json` |
| 插件清单 | `https://www1.nowhub.org/addons.json` |

## 🔄 三个仓库的日常提交

```bash
# 应用
cd I:\tsm-cn-server\app
git add -A ; git commit -m "feat: ..." ; git push origin main

# 插件
cd I:\tsm-cn-server\addon
git add -A ; git commit -m "feat: ..." ; git push origin main

# 后端
cd I:\tsm-cn-server\backend
git add -A ; git commit -m "feat: ..." ; git push origin main
```

## 🏷️ 发布应用版本

```bash
cd I:\tsm-cn-server\app
# 1) 改三处版本号：package.json / src-tauri/Cargo.toml / src-tauri/tauri.conf.json
$env:TSM_CN_API_KEY="<api-key>"
npx tauri build                 # 本地出 exe + MSI（可选，CI 也会出）
git add -A ; git commit -m "chore: 版本号升至 X.Y.Z"
git push origin main
git tag -a vX.Y.Z -m "TSM CN App vX.Y.Z" ; git push origin vX.Y.Z
# 2) CI 三平台构建完成后建 Release（挂 exe/MSI/dmg）
# 3) 改 app/docs/update.json 的 latest / notes / publishedAt 并推送
```

推送 tag 时 CI 需要仓库 Secret `TSM_CN_API_KEY`（Settings → Secrets → Actions），
本地打包时用环境变量 `TSM_CN_API_KEY` 注入。

## 🧩 发布插件版本

1. 打包 `TSM_CNScan-X.Y.Z.zip`，压缩包内顶层目录必须是 `TSM_CNScan/`
2. 放到 `addon/docs/addons/`
3. 改 `addon/docs/addons.json`：`latest`、`files[].version/url/sha256/size`
4. 推送后用 `https://www1.nowhub.org/addons.json` 验证（几十秒生效）

## 📦 CI

`app/.github/workflows/tauri-build.yml`：仅 `tag v*` 或手动触发，构建 Windows / macOS / Linux 三平台并上传 artifacts。