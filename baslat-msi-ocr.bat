@echo off
chcp 65001 >nul
cd /d "%~dp0"

echo [0/3] Eski muhasip-api sureci varsa kapatiliyor...
taskkill /F /IM muhasip-api.exe >nul 2>&1

echo [1/3] MSI RTX 4060 Ollama SSH Tuneli aciliyor (127.0.0.1:11434 -> 192.168.1.103:11434)...
start "Muhasip MSI Ollama Tunnel" /min ssh -N -i "C:\Users\Atmaca\.ssh\id_ed25519" -L 11434:127.0.0.1:11434 msi@192.168.1.103

timeout /t 2 /nobreak >nul

echo [2/3] Muhasip API + Canli Ollama OCR Worker baslatiliyor (http://localhost:8080)...
set PORT=8080
set OLLAMA_BASE_URL=http://127.0.0.1:11434
set OLLAMA_VISION_MODEL=gemma4:e4b
set OLLAMA_TEXT_MODEL=gemma4:e4b
set MUHASIP_STATE_FILE=data\state.json
start "Muhasip API (Ollama OCR)" cmd /k "target\release\muhasip-api.exe"

timeout /t 2 /nobreak >nul

echo [3/3] Muhasip Web Paneli baslatiliyor (http://localhost:3000)...
start "Muhasip Web UI" cmd /k "cd /d %~dp0web && npm.cmd run dev"

echo.
echo Hazir! Tarayicida http://localhost:3000 adresini acabilirsin.
echo Giris: smmm@ofis.com.tr / muhasip2026
echo Yukledigin her fis/fatura fotografi (PNG/JPG/PDF/TXT) MSI RTX 4060 gemma4:e4b ile otomatik okunup yevmiye fisine donusur.
