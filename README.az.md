<p align="center">
  <img src="assets/logo.png" alt="Buta Downloader" width="108" />
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Azərbaycan</b> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/sumdevaz/buta-downloader/releases/latest"><img src="https://img.shields.io/github/v/release/sumdevaz/buta-downloader?color=D94E28" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" /></a>
</p>

# Buta Downloader

Rust (`eframe`/`egui`) və `yt-dlp` əsasında hazırlanmış çoxplatformalı masaüstü video və musiqi yükləyicisi. YouTube, TikTok, Instagram, X (Twitter), SoundCloud, Facebook, Reddit, Twitch, Vimeo və 1000+ digər saytı dəstəkləyir.

## Görünüş
![Buta Downloader](assets/screenshots/main.png)

## İmkanlar
- **Video və Musiqi:** MP4, MKV, WEBM (360p – 4K) və MP3, M4A, FLAC, WAV, OPUS (128–320 kbps və ya lossless).
- **Birbaşa Axtarış:** Tətbiqdən çıxmadan əsas xanaya mahnı və ya video adını yazıb YouTube və SoundCloud-da axtarış edin.
- **Playlistlər:** Playlistləri önizləyin və yalnız istədiyiniz parçaları seçərək yükləyin.
- **Avtomatik Qovluq Quruluşu:** Tək fayllar `download/`, playlistlər isə `download/playlist/<gün-ay-il>/` qovluğuna düşür.
- **Media Emalı:** Zaman aralığı kəsmə (`00:30` – `02:15`), albom qapağı və ID3 metadata gömmə, SRT altyazılar və SponsorBlock.
- **Çərəzlər və Yeniləmə:** `cookie.txt` və brauzer çərəzləri (Brave, Firefox, Chrome, Edge, Chromium, Opera, Vivaldi, Safari), həmçinin avtomatik və 1 kliklə `yt-dlp` yenilənməsi.
- **İnterfeys:** Azərbaycan (`AZ`), Türk (`TR`), İngilis (`EN`) və Rus (`RU`) dilləri, qaranlıq və işıqlı mövzu.

## Hazır Faylları Endir (Rust tələb olunmur)
[Releases](https://github.com/sumdevaz/buta-downloader/releases/latest) səhifəsindən əməliyyat sisteminizə uyğun hazır faylı endirib birbaşa işə salın:
- **Windows:** `buta-downloader-windows-x64.exe`
- **Linux (AppImage):** `buta-downloader-linux-x64.AppImage` (`chmod +x` edib işə salın)
- **Linux (Binar):** `buta-downloader-linux-x64`
- **macOS:** `buta-downloader-macos-arm64` (Apple Silicon) və ya `buta-downloader-macos-x64` (Intel)

> **Qeyd:** MP3/FLAC çevirmə, kəsmə və albom qapağı üçün sisteminizdə `ffmpeg` quraşdırılmış olmalıdır. `yt-dlp` ilk açılışda avtomatik olaraq `.engine/` qovluğuna yüklənir.

## Mənbə Koddan Qurulma

### Tələblər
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

## Dəstək
Telegram: [T.me/Sumdevaz](https://t.me/Sumdevaz)

## Lisenziya
[MIT](LICENSE)
