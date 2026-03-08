@echo off
chcp 65001 >nul
title Excel AI Agent

cd /d "%~dp0"

echo.
echo ========================================
echo   Excel AI Agent - 启动
echo ========================================
echo.

where node >nul 2>nul
if %errorlevel% neq 0 (
    echo [错误] 未找到 Node.js，请先安装 Node.js 18+
    echo 下载: https://nodejs.org
    pause
    exit /b 1
)

if not exist "node_modules" (
    echo [提示] 首次运行，正在安装依赖...
    call npm install
    if %errorlevel% neq 0 (
        echo [错误] npm install 失败
        pause
        exit /b 1
    )
)

echo [启动] 运行 Tauri 开发模式...
echo.
call npm run tauri dev

if %errorlevel% neq 0 (
    echo.
    echo [错误] 启动失败
    pause
    exit /b 1
)

pause
