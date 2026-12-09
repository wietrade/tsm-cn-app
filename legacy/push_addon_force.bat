@echo off
chcp 65001 >nul

echo.
echo Force Push TSM CN Addon to GitHub (OVERWRITE)
echo ==============================================
echo.
echo WARNING: This will OVERWRITE remote repository!
echo.
pause

cd addon
if errorlevel 1 (
    echo Error: addon folder not found
    pause
    exit /b 1
)

echo Adding all files...
git add .

echo Committing changes...
git commit -m "Complete overwrite - fresh addon files"

echo Force pushing to GitHub...
git push -f origin main

if errorlevel 1 (
    echo.
    echo Error: Force push failed
    pause
    exit /b 1
)

echo.
echo Success! Addon forcefully pushed to GitHub
echo Repository: https://github.com/wietrade/tsm-cn-addon
echo Remote files have been OVERWRITTEN
echo.

cd ..
pause
