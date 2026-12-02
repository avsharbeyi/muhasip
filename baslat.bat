@echo off
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;%PATH%"
taskkill /F /IM muhasip-api.exe >nul 2>&1
echo [MUHASIP] Rust API (8080) ve Next.js Panel (3000) baslatiliyor...
start "Muhasip Rust API" /D "%~dp0" cmd /k cargo run -p muhasip-api
start "Muhasip Web Panel" /D "%~dp0web" cmd /k npm.cmd run dev
echo Tarayicidan http://localhost:3000 adresini acabilirsiniz.
