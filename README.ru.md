<p align="center">
  <img src="assets/logo.png" alt="Buta Downloader" width="108" />
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.az.md">Azərbaycan</a> · <a href="README.tr.md">Türkçe</a> · <b>Русский</b>
</p>

<p align="center">
  <a href="https://github.com/sumdevaz/buta-downloader/releases/latest"><img src="https://img.shields.io/github/v/release/sumdevaz/buta-downloader?color=D94E28" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" /></a>
</p>

# Buta Downloader

Кроссплатформенный настольный загрузчик видео и музыки на Rust (`eframe`/`egui`) и `yt-dlp`. Поддерживает YouTube, TikTok, Instagram, X (Twitter), SoundCloud, Facebook, Reddit, Twitch, Vimeo и более 1000 других сайтов.

## Скриншот
![Buta Downloader](assets/screenshots/main.png)

## Возможности
- **Видео и музыка:** MP4, MKV, WEBM (360p – 4K) и MP3, M4A, FLAC, WAV, OPUS (128–320 кбит/с или без потерь).
- **Встроенный поиск:** Введите название песни или видео прямо в основную строку для поиска на YouTube и SoundCloud.
- **Плейлисты:** Предпросмотр плейлистов и выборочная загрузка нужных треков.
- **Автоматическая структура папок:** Одиночные файлы сохраняются в `download/`, а плейлисты — в `download/playlist/<ДД-ММ-ГГГГ>/`.
- **Обработка медиа:** Обрезка по времени (`00:30` – `02:15`), встраивание обложки и ID3 метаданных, субтитры SRT и SponsorBlock.
- **Куки и обновления:** Поддержка `cookie.txt` и импорта куки из браузеров (Brave, Firefox, Chrome, Edge, Chromium, Opera, Vivaldi, Safari), а также автоматическое и ручное обновление `yt-dlp`.
- **Интерфейс:** Азербайджанский (`AZ`), турецкий (`TR`), английский (`EN`) и русский (`RU`) языки, тёмная и светлая темы.

## Скачать готовые файлы (Rust не требуется)
Скачайте готовую сборку со страницы [Releases](https://github.com/sumdevaz/buta-downloader/releases/latest) и запустите сразу:
- **Windows:** `buta-downloader-windows-x64.exe`
- **Linux (AppImage):** `buta-downloader-linux-x64.AppImage` (`chmod +x` и запуск)
- **Linux (Binary):** `buta-downloader-linux-x64`
- **macOS:** `buta-downloader-macos-arm64` (Apple Silicon) или `buta-downloader-macos-x64` (Intel)

> **Примечание:** Для конвертации в MP3/FLAC, обрезки и встраивания обложек в системе должен быть установлен `ffmpeg`. `yt-dlp` скачивается автоматически в папку `.engine/` при первом запуске.

## Сборка из исходников

### Требования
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

## Поддержка
Telegram: [T.me/Sumdevaz](https://t.me/Sumdevaz)

## Лицензия
[MIT](LICENSE)
