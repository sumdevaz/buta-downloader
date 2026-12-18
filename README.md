<p align="center">
  <img src="assets/logo.png" alt="Buta Downloader" width="108" />
</p>

<p align="center">
  <b>English</b> · <a href="README.az.md">Azərbaycan</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/sumdevaz/buta-downloader/releases/latest"><img src="https://img.shields.io/github/v/release/sumdevaz/buta-downloader?color=D94E28" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" /></a>
</p>

# Buta Downloader

Cross-platform desktop video and music downloader built with Rust (`eframe`/`egui`) and `yt-dlp`. Supports YouTube, TikTok, Instagram, X (Twitter), SoundCloud, Facebook, Reddit, Twitch, Vimeo, and 1,000+ other sites.

## Screenshot
![Buta Downloader](assets/screenshots/main.png)

## Features
- **Video & Audio:** MP4, MKV, WEBM (360p – 4K) and MP3, M4A, FLAC, WAV, OPUS (128–320 kbps or lossless).
- **Direct Search:** Type any song or video name right into the main bar to search YouTube or SoundCloud without leaving the app.
- **Playlists:** Preview full playlists and select individual tracks before downloading.
- **Automatic Folder Layout:** Single downloads save to `download/`, and playlists save to `download/playlist/<DD-MM-YYYY>/`.
- **Media Processing:** Time-range trimming (`00:30` – `02:15`), cover art & ID3 metadata embedding, SRT subtitles, and SponsorBlock.
- **Cookies & Updates:** Supports `cookie.txt` and browser cookie import (Brave, Firefox, Chrome, Edge, Chromium, Opera, Vivaldi, Safari) plus automatic & one-click `yt-dlp` updates.
- **Interface:** Azerbaijani (`AZ`), Turkish (`TR`), English (`EN`), and Russian (`RU`), with dark and light themes.

## Download (Ready-to-Run Binaries)
Download the latest prebuilt release from the [Releases](https://github.com/sumdevaz/buta-downloader/releases/latest) page — no Rust installation required:
- **Windows:** `buta-downloader-windows-x64.exe`
- **Linux (AppImage):** `buta-downloader-linux-x64.AppImage` (`chmod +x` and run)
- **Linux (Binary):** `buta-downloader-linux-x64`
- **macOS:** `buta-downloader-macos-arm64` (Apple Silicon) or `buta-downloader-macos-x64` (Intel)

> **Note:** Make sure `ffmpeg` is installed on your system for MP3/FLAC conversion, trimming, and cover art embedding. `yt-dlp` is downloaded automatically into `.engine/` on first launch.

## Build from Source

### Prerequisites
- [Rust](https://rustup.rs) (`cargo`)
- `ffmpeg`

### Linux (Ubuntu / Linux Mint / Debian)
```bash
sudo apt update
sudo apt install ffmpeg build-essential pkg-config libgtk-3-dev libegl1-mesa-dev libxkbcommon-dev
git clone https://github.com/sumdevaz/buta-downloader.git
cd buta-downloader
chmod +x run_linux.sh
./run_linux.sh
```

### Windows (10 / 11)
```powershell
winget install Gyan.FFmpeg
git clone https://github.com/sumdevaz/buta-downloader.git
cd buta-downloader
.\run_windows.bat
```

### macOS
```bash
xcode-select --install
brew install ffmpeg
git clone https://github.com/sumdevaz/buta-downloader.git
cd buta-downloader
chmod +x run_macos.command
./run_macos.command
```

## Support
Telegram: [T.me/Sumdevaz](https://t.me/Sumdevaz)

## License
[MIT](LICENSE)
