@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion

REM TSM CN - Push all repos to GitHub
REM App, Addon, and Backend to their respective repositories

echo.
echo Push TSM CN - All Repos to GitHub
echo ==================================
echo.

REM Color codes
set "GREEN=[92m"
set "YELLOW=[93m"
set "RED=[91m"
set "RESET=[0m"

REM Push app repo
echo %YELLOW%[1/3] Pushing app to tsm-cn-app...%RESET%
cd app
if errorlevel 1 (
    echo %RED%Error: app folder not found%RESET%
    exit /b 1
)

git init
git remote add origin https://github.com/wietrade/tsm-cn-app.git 2>nul
git branch -M main
git add .
git commit -m "Initial commit - Tauri desktop application" 2>nul
git push -u origin main

if errorlevel 1 (
    echo %RED%Error: app push failed%RESET%
    cd ..
    exit /b 1
)

git tag -a v1.0.0 -m "Initial release - App" 2>nul
git push origin v1.0.0 2>nul

echo %GREEN%Success: app pushed%RESET%
cd ..

echo.

REM Push addon repo
echo %YELLOW%[2/3] Pushing addon to tsm-cn-addon...%RESET%
cd addon
if errorlevel 1 (
    echo %RED%Error: addon folder not found%RESET%
    exit /b 1
)

git init
git remote add origin https://github.com/wietrade/tsm-cn-addon.git 2>nul
git branch -M main
git add .
git commit -m "Initial commit - TSM CN game plugins" 2>nul
git push -u origin main

if errorlevel 1 (
    echo %RED%Error: addon push failed%RESET%
    cd ..
    exit /b 1
)

git tag -a v1.0.0 -m "Initial release - Plugins" 2>nul
git push origin v1.0.0 2>nul

echo %GREEN%Success: addon pushed%RESET%
cd ..

echo.

REM Push backend repo
echo %YELLOW%[3/3] Pushing backend to tsm-cn-backend...%RESET%
cd backend
if errorlevel 1 (
    echo %RED%Error: backend folder not found%RESET%
    exit /b 1
)

git init
git remote add origin https://github.com/wietrade/tsm-cn-backend.git 2>nul
git branch -M main
git add .
git commit -m "Initial commit - TSM CN backend server" 2>nul
git push -u origin main

if errorlevel 1 (
    echo %RED%Error: backend push failed%RESET%
    cd ..
    exit /b 1
)

git tag -a v1.0.0 -m "Initial release - Backend" 2>nul
git push origin v1.0.0 2>nul

echo %GREEN%Success: backend pushed%RESET%
cd ..

echo.
echo %GREEN%Success: All repos pushed!%RESET%
echo.
echo GitHub Repositories:
echo    App: https://github.com/wietrade/tsm-cn-app
echo    Addon: https://github.com/wietrade/tsm-cn-addon
echo    Backend: https://github.com/wietrade/tsm-cn-backend
echo.

pause
