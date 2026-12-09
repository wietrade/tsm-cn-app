#!/bin/bash
# TSM CN - 三仓库推送脚本（macOS/Linux）
# 一键推送应用程序、插件和后端到各自的 GitHub 仓库

echo ""
echo "🚀 TSM CN - 三仓库 GitHub 推送"
echo "=============================="
echo ""

# 颜色定义
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# 应用程序仓库
echo -e "${YELLOW}[1/3] 推送应用程序（app/）...${NC}"
cd app || { echo -e "${RED}❌ app 目录不存在${NC}"; exit 1; }

git init
git remote add origin https://github.com/wietrade/tsm-cn-app.git 2>/dev/null
git branch -M main
git add .
git commit -m "Initial commit - Tauri desktop application" 2>/dev/null
git push -u origin main

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ 应用程序推送失败${NC}"
    cd ..
    exit 1
fi

git tag -a v1.0.0 -m "Initial release - App" 2>/dev/null
git push origin v1.0.0 2>/dev/null

echo -e "${GREEN}✅ 应用程序推送成功${NC}"
cd ..

echo ""

# 插件仓库
echo -e "${YELLOW}[2/3] 推送插件（addon/）...${NC}"
cd addon || { echo -e "${RED}❌ addon 目录不存在${NC}"; exit 1; }

git init
git remote add origin https://github.com/wietrade/tsm-cn-addon.git 2>/dev/null
git branch -M main
git add .
git commit -m "Initial commit - TSM CN game plugins" 2>/dev/null
git push -u origin main

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ 插件推送失败${NC}"
    cd ..
    exit 1
fi

git tag -a v1.0.0 -m "Initial release - Plugins" 2>/dev/null
git push origin v1.0.0 2>/dev/null

echo -e "${GREEN}✅ 插件推送成功${NC}"
cd ..

echo ""

# 后端仓库
echo -e "${YELLOW}[3/3] 推送后端（backend/）...${NC}"
cd backend || { echo -e "${RED}❌ backend 目录不存在${NC}"; exit 1; }

git init
git remote add origin https://github.com/wietrade/tsm-cn-backend.git 2>/dev/null
git branch -M main
git add .
git commit -m "Initial commit - TSM CN backend server" 2>/dev/null
git push -u origin main

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ 后端推送失败${NC}"
    cd ..
    exit 1
fi

git tag -a v1.0.0 -m "Initial release - Backend" 2>/dev/null
git push origin v1.0.0 2>/dev/null

echo -e "${GREEN}✅ 后端推送成功${NC}"
cd ..

echo ""
echo -e "${GREEN}✅ 所有仓库推送完成！${NC}"
echo ""
echo "📊 GitHub 仓库："
echo "   应用程序: https://github.com/wietrade/tsm-cn-app"
echo "   插件:    https://github.com/wietrade/tsm-cn-addon"
echo "   后端:    https://github.com/wietrade/tsm-cn-backend"
echo ""
