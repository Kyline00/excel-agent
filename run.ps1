# Excel AI Agent - Run script (PowerShell)
# Usage: .\run.ps1   or  powershell -ExecutionPolicy Bypass -File .\run.ps1

$ErrorActionPreference = "Stop"
$ProjectRoot = $PSScriptRoot

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Excel AI Agent - Startup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# 1. Check Node.js
Write-Host "[1/5] Checking Node.js..." -ForegroundColor Yellow
try {
    $nodeVersion = node -v 2>$null
    if (-not $nodeVersion) { throw "not found" }
    Write-Host "      OK: $nodeVersion" -ForegroundColor Green
} catch {
    Write-Host "      Error: Node.js not found. Install Node.js 18+ from https://nodejs.org" -ForegroundColor Red
    exit 1
}

# 2. Check Rust (required by Tauri)
Write-Host "[2/5] Checking Rust..." -ForegroundColor Yellow
try {
    $rustVersion = cargo -v 2>$null | Select-Object -First 1
    if (-not $rustVersion) { throw "not found" }
    $ver = cargo --version 2>$null
    Write-Host "      OK: $ver" -ForegroundColor Green
} catch {
    Write-Host "      Error: Rust not found. Tauri requires Rust. Install from https://rustup.rs" -ForegroundColor Red
    exit 1
}

# 3. Install npm deps if needed
$nodeModules = Join-Path $ProjectRoot "node_modules"
if (-not (Test-Path $nodeModules)) {
    Write-Host "[3/5] First run, installing npm dependencies..." -ForegroundColor Yellow
    Set-Location $ProjectRoot
    npm install
    if ($LASTEXITCODE -ne 0) {
        Write-Host "      npm install failed" -ForegroundColor Red
        exit 1
    }
    Write-Host "      Dependencies installed" -ForegroundColor Green
} else {
    Write-Host "[3/5] node_modules exists, skip install" -ForegroundColor Green
}

# 4. Ensure Tauri icon exists (required for Windows build)
$iconPath = Join-Path $ProjectRoot "src-tauri\icons\icon.ico"
if (-not (Test-Path $iconPath)) {
    Write-Host "[4/5] Generating icon.ico for Windows build..." -ForegroundColor Yellow
    node (Join-Path $ProjectRoot "scripts\gen-icon.cjs")
    if ($LASTEXITCODE -ne 0) {
        Write-Host "      Icon generation failed" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "[4/5] icon.ico exists" -ForegroundColor Green
}

# 5. Start dev mode
Write-Host "[5/5] Starting Tauri dev (npm run tauri dev)..." -ForegroundColor Yellow
Write-Host ""
Set-Location $ProjectRoot
npm run tauri dev

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "Startup failed, exit code: $LASTEXITCODE" -ForegroundColor Red
    exit $LASTEXITCODE
}
