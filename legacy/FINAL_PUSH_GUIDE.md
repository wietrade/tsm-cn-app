> ⚠️ **历史文档**：本文写于项目早期（当时插件目录叫 `frontend/`，仓库还未拆分）。
> 当前目录结构为 `app/` + `addon/` + `backend/`，三个独立仓库，日常提交与发版流程请看
> [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) 与 [app/BUILD_GUIDE.md](app/BUILD_GUIDE.md)。
# TSM CN 完整项目 - 推送指南

## 📁 项目结构

```
I:\tsm-cn-server/                    ← 项目总目录
│
├── app/                             ← 🖥️ Tauri 应用程序
│   └── 📤 推送到 tsm-cn-app
│
├── addon/                           ← 🎮 游戏插件
│   └── 📤 推送到 tsm-cn-addon
│
├── backend/                         ← 📡 后端服务器
│   └── 📤 推送到 tsm-cn-backend
│
└── 配置文件（LICENSE、README.md 等）
```

---

## 🚀 推送方式

### 方式 1️⃣: 一键推送所有仓库（推荐）

**Windows:**
```bash
双击 push_all_repos.bat
```

**macOS/Linux:**
```bash
chmod +x push_all_repos.sh
./push_all_repos.sh
```

**预期输出:**
```
🚀 TSM CN - 三仓库 GitHub 推送
==============================

[1/3] 推送应用程序（app/）...
✅ 应用程序推送成功

[2/3] 推送插件（frontend/）...
✅ 插件推送成功

[3/3] 推送后端（backend/）...
✅ 后端推送成功

✅ 所有仓库推送完成！

📊 GitHub 仓库：
   应用程序: https://github.com/wietrade/tsm-cn-server
   插件:    https://github.com/wietrade/tsm-cn-plugin
   后端:    https://github.com/wietrade/tsm-cn-backend
```

---

### 方式 2️⃣: 分别推送（手动）

#### Step 1: 推送应用程序
```bash
cd app
git init
git remote add origin https://github.com/wietrade/tsm-cn-server.git
git branch -M main
git add .
git commit -m "Initial commit - Tauri desktop application"
git push -u origin main
git tag -a v1.0.0 -m "Initial release"
git push origin v1.0.0
cd ..
```

#### Step 2: 推送插件
```bash
cd addon
git init
git remote add origin https://github.com/wietrade/tsm-cn-addon.git
git branch -M main
git add .
git commit -m "Initial commit - TSM CN game plugins"
git push -u origin main
git tag -a v1.0.0 -m "Initial release"
git push origin v1.0.0
cd ..
```

#### Step 3: 推送后端
```bash
cd backend
git init
git remote add origin https://github.com/wietrade/tsm-cn-backend.git
git branch -M main
git add .
git commit -m "Initial commit - TSM CN backend server"
git push -u origin main
git tag -a v1.0.0 -m "Initial release"
git push origin v1.0.0
cd ..
```

---

### 方式 3️⃣: VSCode 推送（每个仓库分别）

**对应用程序（app/）:**
1. VSCode 打开 `app/` 文件夹
2. 源控制 → 初始化仓库
3. 添加 Remote: `https://github.com/wietrade/tsm-cn-server.git`
4. 发布分支

**对插件（frontend/）:**
1. VSCode 打开 `frontend/` 文件夹
2. 源控制 → 初始化仓库
3. 添加 Remote: `https://github.com/wietrade/tsm-cn-plugin.git`
4. 发布分支

**对后端（backend/）:**
1. VSCode 打开 `backend/` 文件夹
2. 源控制 → 初始化仓库
3. 添加 Remote: `https://github.com/wietrade/tsm-cn-backend.git`
4. 发布分支

---

## ✅ 推送完成后会发生什么

### 应用程序仓库（tsm-cn-server）
1. ✅ 代码推送到 GitHub
2. ✅ 检测到 v1.0.0 标签
3. ✅ GitHub Actions 自动构建
4. ✅ 生成 Windows/macOS/Linux 可执行文件
5. ✅ Release 自动生成

**耗时:** 10-15 分钟

**产物:**
- `TSM_CN_App.exe` (Windows)
- `TSM_CN_App.dmg` (macOS)
- `tsm-cn-app_*.AppImage` (Linux)

### 插件仓库（tsm-cn-plugin）
1. ✅ 代码推送到 GitHub
2. ✅ Release 创建

**产物:**
- 游戏插件代码（供用户克隆或下载）

### 后端仓库（tsm-cn-backend）
1. ✅ 代码推送到 GitHub
2. ✅ Release 创建

**产物:**
- 后端服务器代码（供开发者部署）

---

## 📊 推送后的仓库结构

```
GitHub 组织（wietrade）
│
├── tsm-cn-server/
│   ├── 应用程序代码
│   ├── GitHub Actions CI/CD ⭐ 自动构建
│   ├── Release（包含可执行文件）
│   └── 文档（README.md、DEVELOPMENT.md）
│
├── tsm-cn-plugin/
│   ├── 插件代码
│   ├── Release
│   └── 文档
│
└── tsm-cn-backend/
    ├── 服务器代码
    ├── Release
    └── 文档
```

---

## 🎯 推送检查清单

推送前：
- [ ] 本地三个目录都存在（app/, frontend/, backend/）
- [ ] 三个 GitHub 仓库都已创建
- [ ] 确认 GitHub 推送权限

推送时：
- [ ] 使用 `push_all_repos.bat` 或 `push_all_repos.sh`
- [ ] 或按 Step 1-3 手动推送

推送后：
- [ ] 检查三个 GitHub 仓库都有代码
- [ ] 应用程序仓库的 GitHub Actions 开始运行
- [ ] 应用程序 Release 自动生成（10-15 分钟）

---

## 📈 完成后

| 仓库 | URL | 用户 |
|------|-----|------|
| **应用程序** | https://github.com/wietrade/tsm-cn-app | 游戏玩家 |
| **插件** | https://github.com/wietrade/tsm-cn-addon | 插件开发者 |
| **后端** | https://github.com/wietrade/tsm-cn-backend | 后端开发者 |

**用户可以：**
- ✅ 从应用程序 Release 下载可执行文件
- ✅ 从插件仓库获取游戏内插件
- ✅ 从后端仓库部署自己的服务器

---

## 🎉 现在就开始

**最简单的方式：**

**Windows:**
```bash
双击 push_all_repos.bat
```

**macOS/Linux:**
```bash
./push_all_repos.sh
```

**完成！** ✨

---

## 📝 相关文件

- `PROJECT_STRUCTURE.md` - 项目结构说明
- `MULTI_REPO_PUSH_GUIDE.md` - 多仓库推送指南
- `push_all_repos.bat` - Windows 一键推送
- `push_all_repos.sh` - Linux/Mac 一键推送

---

**祝贺！你的 TSM CN 项目已完全准备好发布！** 🚀
