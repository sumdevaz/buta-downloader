<p align="center">
  <img src="assets/logo.png" alt="Buta Downloader" width="108" />
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.az.md">Azərbaycan</a> · <b>Türkçe</b> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/sumdevaz/buta-downloader/releases/latest"><img src="https://img.shields.io/github/v/release/sumdevaz/buta-downloader?color=D94E28" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" /></a>
</p>

# Buta Downloader

Rust (`eframe`/`egui`) ve `yt-dlp` ile geliştirilmiş çapraz platform masaüstü video ve müzik indirici. YouTube, TikTok, Instagram, X (Twitter), SoundCloud, Facebook, Reddit, Twitch, Vimeo ve 1000+ diğer siteyi destekler.

## Ekran Görüntüsü
![Buta Downloader](assets/screenshots/main.png)

## Özellikler
- **Video ve Müzik:** MP4, MKV, WEBM (360p – 4K) ve MP3, M4A, FLAC, WAV, OPUS (128–320 kbps veya kayıpsız).
- **Doğrudan Arama:** Uygulamadan çıkmadan ana çubuğa şarkı veya video adını yazarak YouTube ve SoundCloud üzerinden arama yapın.
- **Oynatma Listeleri:** Playlist içeriğini önizleyin ve yalnızca istediğiniz parçaları seçerek indirin.
- **Otomatik Klasör Düzeni:** Tekli indirmeler `download/`, playlistler `download/playlist/<gün-ay-yıl>/` klasörüne kaydedilir.
- **Medya İşleme:** Zaman aralığı kesme (`00:30` – `02:15`), albüm kapağı ve ID3 metadata gömme, SRT altyazı ve SponsorBlock.
- **Çerezler ve Güncelleme:** `cookie.txt` ve tarayıcı çerezleri (Brave, Firefox, Chrome, Edge, Chromium, Opera, Vivaldi, Safari), ayrıca otomatik ve tek tıkla `yt-dlp` güncellemesi.
- **Arayüz:** Azerbaycan (`AZ`), Türkçe (`TR`), İngilizce (`EN`) ve Rusça (`RU`) dilleri, koyu ve açık tema.

## Hazır Dosyaları İndir (Rust gerekmez)
[Releases](https://github.com/sumdevaz/buta-downloader/releases/latest) sayfasından işletim sisteminize uygun hazır dosyayı indirip doğrudan çalıştırın:
- **Windows:** `buta-downloader-windows-x64.exe`
- **Linux (AppImage):** `buta-downloader-linux-x64.AppImage` (`chmod +x` yapıp çalıştırın)
- **Linux (Binary):** `buta-downloader-linux-x64`
- **macOS:** `buta-downloader-macos-arm64` (Apple Silicon) veya `buta-downloader-macos-x64` (Intel)

> **Not:** MP3/FLAC dönüştürme, kesme ve kapak resmi gömme için sisteminizde `ffmpeg` kurulu olmalıdır. `yt-dlp` ilk açılışta otomatik olarak `.engine/` klasörüne indirilir.

## Kaynak Koddan Derleme

### Gereksinimler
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

## Destek
Telegram: [T.me/Sumdevaz](https://t.me/Sumdevaz)

## Lisans
[MIT](LICENSE)
