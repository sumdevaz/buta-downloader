use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Az,
    Tr,
    En,
    Ru,
}

impl Default for Lang {
    fn default() -> Self {
        Self::Az
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Dark
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Video,
    Audio,
}

impl Default for MediaType {
    fn default() -> Self {
        Self::Audio
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Url,
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchSource {
    YouTube,
    SoundCloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeckTab {
    Queue,
    History,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Lang,
    pub theme: ThemeMode,
    pub download_dir: String,
    pub media_type: MediaType,
    pub video_format: String,
    pub video_quality: String,
    pub audio_format: String,
    pub audio_quality: String,
    pub embed_metadata: bool,
    pub embed_thumbnail: bool,
    pub subtitles: bool,
    pub subtitle_langs: String,
    pub sponsorblock: bool,
    pub playlist_subfolder: bool,
    pub filename_template: String,
    pub cookie_mode: String,
    pub cookie_file: String,
    pub proxy: String,
}

impl Default for Settings {
    fn default() -> Self {
        let app_dir = app_base_dir();
        let default_cookie = app_dir.join("cookie.txt");
        let has_cookie = default_cookie.is_file();

        let dl_path = app_dir.join("download");
        let _ = std::fs::create_dir_all(&dl_path);
        let dl_dir = dl_path.to_string_lossy().into_owned();

        Self {
            language: Lang::Az,
            theme: ThemeMode::Dark,
            download_dir: dl_dir,
            media_type: MediaType::Audio,
            video_format: "mp4".into(),
            video_quality: "1080".into(),
            audio_format: "mp3".into(),
            audio_quality: "320".into(),
            embed_metadata: true,
            embed_thumbnail: true,
            subtitles: false,
            subtitle_langs: "az,tr,en,ru".into(),
            sponsorblock: false,
            playlist_subfolder: true,
            filename_template: "title".into(),
            cookie_mode: if has_cookie { "file".into() } else { "none".into() },
            cookie_file: if has_cookie {
                default_cookie.to_string_lossy().into_owned()
            } else {
                String::new()
            },
            proxy: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlaylistEntry {
    pub index: usize,
    pub title: String,
    pub uploader: String,
    pub duration: Option<f64>,
    pub url: String,
    pub thumbnail: String,
    pub unavailable: bool,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct MediaPreview {
    pub is_playlist: bool,
    pub platform: String,
    pub title: String,
    pub uploader: String,
    pub duration: Option<f64>,
    pub view_count: Option<u64>,
    pub thumbnail: String,
    pub url: String,
    pub available_heights: Vec<u32>,
    pub entries: Vec<PlaylistEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Fetching,
    Downloading,
    Processing,
    Completed,
    Cancelled,
    Error,
}

#[derive(Debug, Clone)]
pub struct DownloadJob {
    pub id: String,
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub thumbnail: String,
    pub platform: String,
    pub media_type: MediaType,
    pub format: String,
    pub quality: String,
    pub quality_label: String,
    pub trim_start: String,
    pub trim_end: String,
    pub status: JobStatus,
    pub progress: f32,
    pub displayed_progress: f32,
    pub speed: String,
    pub eta: String,
    pub item_index: usize,
    pub item_total: usize,
    pub filepath: String,
    pub download_dir: String,
    pub error: String,
    pub settings_snapshot: Settings,
    pub selected_entries: Option<Vec<PlaylistEntry>>,
    pub cancel_flag: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryItem {
    pub id: String,
    pub title: String,
    pub uploader: String,
    pub thumbnail: String,
    pub platform: String,
    pub format: String,
    pub quality_label: String,
    pub item_total: usize,
    pub filepath: String,
    pub download_dir: String,
    pub filesize: u64,
    pub url: String,
    pub finished_at: String,
}

impl Default for HistoryItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            uploader: String::new(),
            thumbnail: String::new(),
            platform: "generic".into(),
            format: "mp3".into(),
            quality_label: String::new(),
            item_total: 1,
            filepath: String::new(),
            download_dir: String::new(),
            filesize: 0,
            url: String::new(),
            finished_at: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
    pub created: Instant,
    pub duration_secs: f32,
}

#[derive(Debug, Clone)]
pub enum LogKind {
    Ready,
    Queued {
        title: String,
        format: String,
        quality: String,
    },
    YtdlpMissing,
    YtdlpOutdated {
        version: String,
    },
    YtdlpReady {
        version: String,
    },
    YtdlpUpdated {
        version: String,
    },
    UpdateError {
        error: String,
    },
    Downloading {
        title: String,
    },
    DownloadingItem {
        pos: usize,
        total: usize,
        title: String,
    },
    SkippedItem {
        pos: usize,
        total: usize,
        error: String,
    },
    Error {
        error: String,
    },
    Completed {
        title: String,
    },
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub time: String,
    pub kind: LogKind,
    pub level: ToastKind,
}

pub fn app_base_dir() -> PathBuf {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        if let Some(parent) = Path::new(&appimage).parent() {
            return parent.to_path_buf();
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if parent.ends_with("target/release") || parent.ends_with("target/debug") {
                if let Some(root) = parent.parent().and_then(Path::parent) {
                    return root.to_path_buf();
                }
            }
            if parent.join("cookie.txt").exists() || parent.join(".engine").exists() || parent.join("Cargo.toml").exists() {
                return parent.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
