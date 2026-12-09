@echo off
chcp 65001 >nul

echo.
echo Push TSM CN Addon to GitHub
echo ============================
echo.

cd addon
if errorlevel 1 (
    echo Error: addon folder not found
    pause
    exit /b 1
)

echo Adding files...
git add .

echo Committing changes...
git commit -m "Update addon files - %date% %time%"

echo Pushing to GitHub...
git push origin main

if errorlevel 1 (
    echo.
    echo Error: Push failed
    pause
    exit /b 1
)

echo.
echo Success! Addon pushed to GitHub
echo Repository: https://github.com/wietrade/tsm-cn-addon
echo.

cd ..
pause
