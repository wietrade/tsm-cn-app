# 贡献指南

感谢你对 TSM CN 项目的兴趣！本文档将指导你如何为项目做出贡献。

## 如何开始

### 1. Fork 项目

在 GitHub 上 fork 本仓库到你的账户。

### 2. 克隆到本地

```bash
git clone https://github.com/你的用户名/tsm-cn-server.git
cd tsm-cn-server
```

### 3. 添加 upstream

```bash
git remote add upstream https://github.com/原作者/tsm-cn-server.git
```

### 4. 创建功能分支

```bash
git checkout -b feature/你的功能名称
```

## 开发指南

### 环境要求

- Node.js 18+
- Rust 1.70+
- 平台特定要求详见 [app/DEVELOPMENT.md](app/DEVELOPMENT.md)

### 本地开发

```bash
cd app
npm install

# 开发模式
npm run tauri dev

# 构建发布版本
npm run tauri build
```

### 代码规范

#### Rust
- 使用 `cargo fmt` 格式化代码
- 运行 `cargo clippy` 检查代码质量
- 添加适当的文档注释

#### Vue/JavaScript
- 使用 ESLint 进行检查
- 遵循项目现有风格
- 添加必要的注释

### 提交规范

使用语义化提交信息：

```
feat: 添加新功能
fix: 修复 bug
docs: 文档更新
style: 格式调整
refactor: 代码重构
test: 添加测试
chore: 其他改动
```

示例：
```bash
git commit -m "feat: 添加系统托盘支持"
git commit -m "fix: 修复 Windows 路径问题"
```

## 提交 Pull Request

### 1. 推送到你的 fork

```bash
git push origin feature/你的功能名称
```

### 2. 创建 Pull Request

在 GitHub 上点击 "New Pull Request"，选择你的分支

### 3. 编写 PR 描述

**标题：** 简明扼要描述改动

**描述内容：**
```
## 描述
简要描述你的改动

## 变更类型
- [ ] Bug 修复
- [ ] 新功能
- [ ] 文档更新
- [ ] 其他

## 测试
描述你进行了哪些测试

## 检查清单
- [ ] 代码遵循项目风格
- [ ] 已通过本地测试
- [ ] 添加了必要的文档
- [ ] 没有引入新的 warning
```

## 报告问题

### 提交 Issue 前

1. 检查是否已有相同的 issue
2. 确保使用最新版本
3. 收集必要的信息

### Issue 信息

```
## 问题描述
清晰描述你遇到的问题

## 重现步骤
1. ...
2. ...
3. ...

## 预期行为
应该发生什么

## 实际行为
实际发生了什么

## 环境信息
- 操作系统：
- 应用版本：
- 其他相关信息：

## 日志/截图
附加日志或截图
```

## 项目结构

```
tsm-cn-server/
├── app/                 # Tauri 桌面应用
│   ├── src/            # Vue 3 前端
│   └── src-tauri/      # Rust 后端
├── backend/            # Node.js 服务器
├── addon/           # WoW 插件
├── tools/              # 工具脚本
└── docs/               # 文档
```

## 开发优先级

优先考虑以下方向：

1. **Bug 修复** - 任何已报告的 bug
2. **性能优化** - 改进应用性能
3. **用户体验** - 改进 UI/UX
4. **新功能** - 有需求的新功能

## 许可证

通过提交代码，你同意将你的贡献用于 GPL-2.0 许可证下。

## 有问题？

- 查看 [项目文档](docs/)
- 阅读 [开发指南](app/DEVELOPMENT.md)
- 提交 Issue 或讨论

---

感谢贡献！🎉
