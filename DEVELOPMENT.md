# Tauri 版 TSM CN App - 开发和构建指南

## 项目结构

```
app/
├── src/                        Vue 前端源代码
│   ├── App.vue                主应用组件
│   ├── main.js                入口文件
│   └── ...
├── src-tauri/                  Rust 后端源代码
│   ├── src/
│   │   ├── main.rs            主程序（托盘 + 命令注册）
│   │   ├── config.rs          配置（内置凭据、主题、托盘、game_paths）
│   │   ├── versions.rs        游戏版本定义与目录识别
│   │   ├── addons.rs          插件扫描 / 清单比对 / 下载安装
│   │   ├── update.rs          程序更新检查
│   │   ├── sync.rs            同步逻辑（上传扫描、下载 AppData）
│   │   └── scheduler.rs       自动同步调度
│   ├── capabilities/          Tauri v2 权限（core / dialog / opener）
│   ├── Cargo.toml             Rust 依赖
│   └── build.rs               构建脚本
├── src-tauri/tauri.conf.json  Tauri 配置
├── package.json               Node 依赖
├── vite.config.js             Vite 配置
├── index.html                 HTML 入口
└── ...
```

### 开发必读

- 打包/运行时行为依赖编译期注入的 API 密钥：`$env:TSM_CN_API_KEY="<api-key>"`（PowerShell）
- 单元测试：`cd src-tauri && cargo test --release`（11 项：版本识别、插件扫描/解压、更新比较）
- 三个线上地址常量：`config.rs`（API）、`update.rs`（程序更新清单）、`addons.rs`（插件清单），均带多源兜底
- 前端热更新时 `vite.config.js` 已忽略 `src-tauri/**`，避免 cargo 编译锁住 exe 导致 EBUSY

## 前置要求

### 所有平台
- Node.js 18+
- npm 或 yarn

### Windows
- Rust 1.70+ (https://www.rust-lang.org/tools/install)
- Visual Studio Build Tools 2022（MSVC 工具链）

### macOS
- Rust 1.70+
- Xcode Command Line Tools：`xcode-select --install`

### Linux
- Rust 1.70+
- 构建工具：
  ```bash
  sudo apt-get install libwebkit2gtk-4.1-dev \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
  ```

## 开发流程

### 1. 安装依赖

```bash
cd app
npm install
```

### 2. 开发模式运行

```bash
npx tauri dev
```

这会：
- 启动 Vite 开发服务器（http://localhost:5173）
- 启动 Tauri 应用窗口
- 支持热重载

### 3. 编译 Rust 代码（可选）

如果修改了 Rust 代码，使用：
```bash
npx tauri build --debug
```

## 构建发布版本

### 单个平台构建

**Windows (EXE)：**
```bash
npx tauri build
# 输出: src-tauri/target/release/tsm-cn-app.exe
```

**macOS (DMG)：**
```bash
npx tauri build
# 输出: src-tauri/target/release/bundle/dmg/*.dmg
```

**Linux (AppImage)：**
```bash
npx tauri build
# 输出: src-tauri/target/release/bundle/appimage/tsm-cn-app_*.AppImage
```

### 跨平台构建

在 CI/CD 中：
1. Windows Runner: 生成 EXE
2. macOS Runner: 生成 DMG
3. Linux Runner: 生成 AppImage

## 文件大小对比

| 格式 | Python tkinter | Tauri |
|------|---|---|
| EXE / App | 50-80 MB | 20-40 MB |
| 内存占用 | 50-100 MB | 20-50 MB |
| 启动时间 | 2-3 秒 | 0.5-1 秒 |

## 核心功能实现

### 1. 游戏目录检测（Rust）
- Windows: `D:\Games\World of Warcraft\_forever_`
- macOS: `~/Games/World of Warcraft/_forever_`
- Linux: `~/Games/World of Warcraft/_forever_`

### 2. 账号检测（Rust）
- 读取 WTF/Account 目录
- 解析 SavedVariables/TSM_CNScan.lua
- 提取服务器键和区域键

### 3. 同步流程（Rust + 网络）
- 上传扫描数据到服务器
- 下载 AppData.lua
- 保存到游戏目录

### 4. UI 交互（Vue 3）
- 配置管理（游戏目录、外观、托盘、内置服务器地址与密钥）
- 账号选择
- 同步控制
- 实时日志显示

## 配置文件

### src-tauri/tauri.conf.json
```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "app": {
    "windows": [{
      "title": "TSM CN App",
      "width": 1000,
      "height": 900
    }]
  },
  "bundle": {
    "targets": ["msi", "dmg", "deb", "app"]
  }
}
```

## 命令参考

| 命令 | 功能 |
|------|------|
| `npm run dev` | 开发模式（前端只） |
| `npm run build` | 构建前端（Vite） |
| `npx tauri dev` | 完整开发模式（Rust + Vue） |
| `npx tauri build` | 构建发布版本 |
| `npx tauri build --debug` | 调试构建 |

## 调试

### 在 Rust 中打印日志
```rust
println!("调试信息");
```

### 在 Vue 中打印日志
```javascript
console.log('调试信息')
```

### 查看完整日志
```bash
npx tauri dev 2>&1 | tee build.log
```

## 常见问题

### Q: 编译失败，提示缺少依赖？
**A:** 
1. 确保已安装 Rust
2. 更新 Rust：`rustup update`
3. 重新构建：`npx tauri build`

### Q: macOS 编译很慢？
**A:** 这是正常的，第一次编译会很慢（需要编译 Rust 和所有依赖）。后续会快得多。

### Q: 如何减小文件大小？
**A:** 在 Cargo.toml 中使用：
```toml
[profile.release]
opt-level = "z"      # 最小化大小
lto = true           # 链接时优化
strip = true         # 移除符号
```

### Q: 如何进行代码签名？
**A:** 对于企业分发，可以配置代码签名（需要证书）。

## 发布流程

1. **代码提交**
   ```bash
   git commit -am "v1.0.0"
   git tag v1.0.0
   git push --tags
   ```

2. **GitHub Actions 自动构建**
   - Windows: 生成 TSM_CN_App.exe
   - macOS: 生成 TSM_CN_App.dmg
   - Linux: 生成 TSM_CN_App.AppImage

3. **创建 Release**
   - 上传构建产物
   - 添加版本说明

4. **用户下载**
   - Windows 用户：下载 EXE，双击运行
   - macOS 用户：下载 DMG，拖到应用程序
   - Linux 用户：下载 AppImage，`chmod +x` 后运行

## 资源链接

- Tauri 官网: https://tauri.app/
- Vue 3 官网: https://vuejs.org/
- Rust 官网: https://www.rust-lang.org/

## 下一步

1. ✅ 完成基本 UI 和 Rust 后端
2. ⏳ 实现完整的同步逻辑
3. ⏳ 测试所有平台
4. ⏳ 发布到 GitHub Release

---

**开发效率提示：**
- 使用 `npx tauri dev` 进行开发（支持热重载）
- 修改 Vue 组件会自动刷新
- 修改 Rust 代码需要重新启动
- 使用 Chrome DevTools 调试前端（F12）
