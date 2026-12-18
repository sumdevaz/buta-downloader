@echo off
chcp 65001 >nul
cd /d "%~dp0"

if exist "buta-downloader.exe" (
    start "" "buta-downloader.exe" %*
    exit /b 0
)
if exist "target\release\buta-downloader.exe" (
    start "" "target\release\buta-downloader.exe" %*
    exit /b 0
)
echo [Buta Downloader] Rust tətbiqi yığılır...
cargo build --release
if exist "target\release\buta-downloader.exe" (
    copy /y "target\release\buta-downloader.exe" "buta-downloader.exe" >nul
    start "" "buta-downloader.exe" %*
    exit /b 0
)
pause
