> ⚠️ **历史文档**：本文写于项目早期（当时插件目录叫 `frontend/`，仓库还未拆分）。
> 当前目录结构为 `app/` + `addon/` + `backend/`，三个独立仓库，日常提交与发版流程请看
> [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) 与 [app/BUILD_GUIDE.md](app/BUILD_GUIDE.md)。
# 三仓库推送快速参考

完整的 TSM CN 项目分为 3 个独立 GitHub 仓库。按以下顺序推送：

## 1️⃣ 应用程序仓库（app/）

**状态**: ✅ 准备就绪

```bash
cd app
git init
git remote add origin https://github.com/wietrade/tsm-cn-app.git
git branch -M main
git add .
git commit -m "Initial commit - Tauri desktop application"
git push -u origin main
git tag -a v1.0.0 -m "Initial release"
git push origin v1.0.0
```

**包含**:
- Tauri 应用程序（Rust + Vue 3）
- GitHub Actions CI/CD 配置
- 应用相关文档

---

## 2️⃣ 插件仓库（addon/）

**状态**: ✅ 已准备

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
```

**包含**:
- TSM_CNScan（扫描插件）
- TradeSkillMaster_AppHelper（数据插件）

---

## 3️⃣ 后端仓库（backend/）

**状态**: ✅ 准备就绪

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
```

**包含**:
- Node.js 服务器代码
- 数据库和聚合逻辑
- AppData 生成模块

---

## 📊 推送完成后

| 仓库 | 状态 | 自动化 |
|------|------|--------|
| tsm-cn-app | ✅ | GitHub Actions |
| tsm-cn-addon | ✅ | - |
| tsm-cn-backend | ✅ | - |

---

## 🎯 预期的 GitHub 自动流程

推送应用程序仓库标签后，GitHub Actions 会：

1. **检测到 v1.0.0 标签** (1 分钟)
2. **启动构建流程** (1 分钟)
3. **Windows 构建** (~5 分钟) → `TSM_CN_App.exe`
4. **macOS 构建** (~5 分钟) → `TSM_CN_App.dmg`
5. **Linux 构建** (~5 分钟) → `tsm-cn-app_*.AppImage`
6. **创建 Release** (1 分钟) → 自动上传所有文件

**总耗时**: 10-15 分钟

---

## ✨ 完成标志

- [ ] 应用程序仓库已推送
- [ ] GitHub Actions 完成构建
- [ ] Release 页面自动生成
- [ ] 插件仓库已推送
- [ ] 后端仓库已推送
- [ ] 所有仓库都可以访问

---

## 📝 相关文件

| 文件 | 用途 |
|------|------|
| `FINAL_PUSH_GUIDE.md` | 完整推送指南 |
| `PROJECT_STRUCTURE.md` | 项目结构详解 |
| `push_all_repos.bat` | Windows 自动推送脚本 |
| `push_all_repos.sh` | Linux/Mac 自动推送脚本 |

---

## 🚀 现在就开始

**立即推送所有仓库：**

**Windows:**
```bash
双击 push_all_repos.bat
```

**macOS/Linux:**
```bash
./push_all_repos.sh
```

**完成！** ✅
