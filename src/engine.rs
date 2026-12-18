use crate::i18n::detect_platform;
use crate::models::{
    app_base_dir, DownloadJob, HistoryItem, JobStatus, LogKind, MediaPreview, MediaType,
    PlaylistEntry, SearchSource, Settings, ToastKind,
};
use anyhow::{anyhow, Context, Result};
use egui::ColorImage;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug)]
pub enum EngineEvent {
    EngineReady {
        ytdlp_version: String,
        has_ffmpeg: bool,
    },
    EngineUpdated(Result<String, String>),
    InspectResult {
        seq: u64,
        res: Result<MediaPreview, String>,
    },
    SearchResult {
        seq: u64,
        res: Result<Vec<PlaylistEntry>, String>,
    },
    ThumbnailLoaded {
        url: String,
        image: ColorImage,
    },
    JobStatusUpdate {
        id: String,
        status: JobStatus,
        progress: f32,
        speed: String,
        eta: String,
        item_index: usize,
        item_total: usize,
        title: Option<String>,
        thumbnail: Option<String>,
        download_dir: Option<String>,
    },
    JobFinished {
        id: String,
        result: Result<(String, Option<HistoryItem>), String>,
        cancelled: bool,
    },
    Log {
        kind: LogKind,
        level: ToastKind,
    },
}

pub fn command_exists(bin: &str) -> bool {
    std::process::Command::new(bin)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

pub fn has_ffmpeg() -> bool {
    command_exists("ffmpeg")
}

pub fn has_node() -> bool {
    command_exists("node")
}

fn find_python() -> Option<&'static str> {
    for candidate in ["python3", "python", "py"] {
        if command_exists(candidate) {
            return Some(candidate);
        }
    }
    None
}

pub fn resolve_ytdlp_launcher() -> Option<(String, Vec<String>)> {
    let base = app_base_dir();
    let engine_dir = base.join(".engine");

    #[cfg(target_os = "windows")]
    {
        let exe = engine_dir.join("yt-dlp.exe");
        if exe.is_file() {
            return Some((exe.to_string_lossy().into_owned(), vec![]));
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let bin = engine_dir.join("yt-dlp_bin");
        if bin.is_file() {
            return Some((bin.to_string_lossy().into_owned(), vec![]));
        }
    }

    let pyz = engine_dir.join("yt_dlp_latest.pyz");
    if pyz.is_file() {
        if let Some(py) = find_python() {
            return Some((py.to_string(), vec![pyz.to_string_lossy().into_owned()]));
        }
    }

    if command_exists("yt-dlp") {
        return Some(("yt-dlp".into(), vec![]));
    }

    None
}

pub async fn ensure_and_probe_engine(tx: UnboundedSender<EngineEvent>) {
    let ff = has_ffmpeg();
    let mut ver = query_ytdlp_version().await.unwrap_or_default();
    let year = ver
        .split('.')
        .next()
        .and_then(|y| y.parse::<u32>().ok())
        .unwrap_or(0);

    if ver.is_empty() || year < 2026 {
        let kind = if ver.is_empty() {
            LogKind::YtdlpMissing
        } else {
            LogKind::YtdlpOutdated { version: ver.clone() }
        };
        let _ = tx.send(EngineEvent::Log {
            kind,
            level: ToastKind::Info,
        });
        if let Ok(updated) = download_latest_ytdlp().await {
            ver = updated;
            let _ = tx.send(EngineEvent::Log {
                kind: LogKind::YtdlpReady { version: ver.clone() },
                level: ToastKind::Success,
            });
        }
    }

    if ver.is_empty() {
        ver = "unknown".into();
    }
    let _ = tx.send(EngineEvent::EngineReady {
        ytdlp_version: ver,
        has_ffmpeg: ff,
    });
}

pub async fn query_ytdlp_version() -> Result<String> {
    let (prog, mut args) = resolve_ytdlp_launcher().ok_or_else(|| anyhow!("yt-dlp tapılmadı"))?;
    args.push("--version".into());
    let out = Command::new(&prog)
        .args(&args)
        .output()
        .await
        .context("yt-dlp işə salına bilmədi")?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub async fn download_latest_ytdlp() -> Result<String> {
    let base = app_base_dir();
    let engine_dir = base.join(".engine");
    tokio::fs::create_dir_all(&engine_dir).await?;

    #[cfg(target_os = "windows")]
    let (dl_url, target) = (
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
        engine_dir.join("yt-dlp.exe"),
    );

    #[cfg(not(target_os = "windows"))]
    let (dl_url, target) = if find_python().is_some() {
        (
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp",
            engine_dir.join("yt_dlp_latest.pyz"),
        )
    } else if cfg!(target_os = "macos") {
        (
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos",
            engine_dir.join("yt-dlp_bin"),
        )
    } else {
        (
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux",
            engine_dir.join("yt-dlp_bin"),
        )
    };

    let client = reqwest::Client::builder()
        .user_agent("Buta-Downloader/2.1")
        .build()?;
    let resp = client.get(dl_url).send().await?.error_for_status()?;
    let bytes = resp.bytes().await?;
    if bytes.len() < 100_000 {
        return Err(anyhow!("Yüklənmiş yt-dlp faylı natamamdır"));
    }

    let tmp = target.with_extension("tmp");
    tokio::fs::write(&tmp, &bytes).await?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }

    tokio::fs::rename(&tmp, &target).await?;
    query_ytdlp_version().await
}

fn build_common_args(cfg: &Settings) -> (Vec<String>, Option<PathBuf>) {
    let mut args = vec![
        "--no-warnings".to_string(),
        "--retries".into(),
        "5".into(),
        "--fragment-retries".into(),
        "5".into(),
        "--extractor-retries".into(),
        "3".into(),
        "--socket-timeout".into(),
        "30".into(),
        "--user-agent".into(),
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Safari/537.36".into(),
    ];

    if has_node() {
        args.push("--js-runtimes".into());
        args.push("node".into());
        args.push("--remote-components".into());
        args.push("ejs:github".into());
    }

    let proxy = cfg.proxy.trim();
    if !proxy.is_empty() {
        args.push("--proxy".into());
        args.push(proxy.to_string());
    }

    let mut temp_cookie = None;
    let cmode = cfg.cookie_mode.trim();
    if cmode == "file" {
        let cpath = Path::new(cfg.cookie_file.trim());
        if cpath.is_file() {
            let tmp = std::env::temp_dir().join(format!(
                "buta_ck_{}_{}.txt",
                std::process::id(),
                chrono::Utc::now().timestamp_millis()
            ));
            if std::fs::copy(cpath, &tmp).is_ok() {
                args.push("--cookies".into());
                args.push(tmp.to_string_lossy().into_owned());
                temp_cookie = Some(tmp);
            }
        }
    } else if !cmode.is_empty() && cmode != "none" {
        args.push("--cookies-from-browser".into());
        args.push(cmode.to_string());
    }

    (args, temp_cookie)
}

fn pick_best_thumb(v: &Value) -> String {
    if let Some(s) = v.get("thumbnail").and_then(Value::as_str) {
        if s.starts_with("http") {
            return s.to_string();
        }
    }
    if let Some(arr) = v.get("thumbnails").and_then(Value::as_array) {
        for item in arr.iter().rev() {
            if let Some(u) = item.get("url").and_then(Value::as_str) {
                if u.starts_with("http") {
                    return u.to_string();
                }
            }
        }
    }
    if let Some(id) = v.get("id").and_then(Value::as_str) {
        let ie = v
            .get("ie_key")
            .or_else(|| v.get("extractor_key"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        if id.len() == 11 && (ie.contains("youtube") || ie.is_empty()) {
            return format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg");
        }
    }
    String::new()
}

fn normalize_entry_url(v: &Value, parent_url: &str) -> String {
    for key in ["webpage_url", "original_url", "url"] {
        if let Some(s) = v.get(key).and_then(Value::as_str) {
            if s.starts_with("http://") || s.starts_with("https://") {
                return s.to_string();
            }
        }
    }
    let raw_id = v
        .get("url")
        .or_else(|| v.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let ie = v
        .get("ie_key")
        .or_else(|| v.get("extractor_key"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_lowercase();
    if !raw_id.is_empty()
        && (ie.contains("youtube")
            || (raw_id.len() == 11 && detect_platform(parent_url).unwrap_or("").contains("youtube")))
    {
        return format!("https://www.youtube.com/watch?v={raw_id}");
    }
    parent_url.to_string()
}

pub async fn inspect_url_async(url: String, cfg: Settings) -> Result<MediaPreview> {
    let (prog, mut args) = resolve_ytdlp_launcher().ok_or_else(|| anyhow!("yt-dlp mühərriki tapılmadı"))?;
    let (common, tmp_ck) = build_common_args(&cfg);
    args.extend(common);
    args.extend([
        "--dump-single-json".into(),
        "--flat-playlist".into(),
        "--playlist-end".into(),
        "200".into(),
        url.clone(),
    ]);

    let output = Command::new(&prog).args(&args).output().await;
    if let Some(ck) = tmp_ck {
        let _ = tokio::fs::remove_file(ck).await;
    }
    let out = output.context("yt-dlp prosesi başladıla bilmədi")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(anyhow!(if err.is_empty() {
            "Link məlumatı oxuna bilmədi".into()
        } else {
            err
        }));
    }

    let info: Value = serde_json::from_slice(&out.stdout).context("Media JSON oxuna bilmədi")?;
    let web_url = info
        .get("webpage_url")
        .and_then(Value::as_str)
        .unwrap_or(&url)
        .to_string();
    let platform = detect_platform(&web_url).unwrap_or("generic").to_string();

    let is_playlist = info.get("_type").and_then(Value::as_str) == Some("playlist")
        || info
            .get("entries")
            .and_then(Value::as_array)
            .map(|a| a.len() > 1)
            .unwrap_or(false);

    if is_playlist {
        let arr = info
            .get("entries")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut entries = Vec::with_capacity(arr.len());
        let mut total_dur = 0.0;
        for (i, item) in arr.iter().enumerate() {
            if item.is_null() {
                continue;
            }
            let title = item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Media")
                .to_string();
            let unavailable = title == "[Deleted video]" || title == "[Private video]";
            let dur = item.get("duration").and_then(Value::as_f64);
            if let Some(d) = dur {
                total_dur += d;
            }
            entries.push(PlaylistEntry {
                index: i + 1,
                title,
                uploader: item
                    .get("channel")
                    .or_else(|| item.get("uploader"))
                    .or_else(|| info.get("uploader"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                duration: dur,
                url: normalize_entry_url(item, &url),
                thumbnail: pick_best_thumb(item),
                unavailable,
                selected: !unavailable,
            });
        }

        let thumb = {
            let t = pick_best_thumb(&info);
            if !t.is_empty() {
                t
            } else {
                entries.first().map(|e| e.thumbnail.clone()).unwrap_or_default()
            }
        };

        return Ok(MediaPreview {
            is_playlist: true,
            platform,
            title: info
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Playlist")
                .to_string(),
            uploader: info
                .get("uploader")
                .or_else(|| info.get("channel"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            duration: if total_dur > 0.0 { Some(total_dur) } else { None },
            view_count: info.get("view_count").and_then(Value::as_u64),
            thumbnail: thumb,
            url: web_url,
            available_heights: vec![],
            entries,
        });
    }

    let target = info
        .get("entries")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .unwrap_or(&info);

    let mut heights: Vec<u32> = target
        .get("formats")
        .and_then(Value::as_array)
        .map(|fmts| {
            fmts.iter()
                .filter_map(|f| f.get("height").and_then(Value::as_u64))
                .filter(|&h| h >= 144)
                .map(|h| h as u32)
                .collect()
        })
        .unwrap_or_default();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();

    let thumb = {
        let t = pick_best_thumb(target);
        if t.is_empty() {
            pick_best_thumb(&info)
        } else {
            t
        }
    };

    Ok(MediaPreview {
        is_playlist: false,
        platform,
        title: target
            .get("title")
            .or_else(|| info.get("title"))
            .and_then(Value::as_str)
            .unwrap_or("Media")
            .to_string(),
        uploader: target
            .get("channel")
            .or_else(|| target.get("uploader"))
            .or_else(|| info.get("uploader"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        duration: target.get("duration").and_then(Value::as_f64),
        view_count: target.get("view_count").and_then(Value::as_u64),
        thumbnail: thumb,
        url: target
            .get("webpage_url")
            .and_then(Value::as_str)
            .filter(|s| s.starts_with("http://") || s.starts_with("https://"))
            .unwrap_or(&web_url)
            .to_string(),
        available_heights: heights,
        entries: vec![],
    })
}

pub async fn search_media_async(
    query: String,
    source: SearchSource,
    cfg: Settings,
) -> Result<Vec<PlaylistEntry>> {
    let (prog, mut args) = resolve_ytdlp_launcher().ok_or_else(|| anyhow!("yt-dlp mühərriki tapılmadı"))?;
    let (common, tmp_ck) = build_common_args(&cfg);
    args.extend(common);

    let prefix = match source {
        SearchSource::YouTube => "ytsearch12",
        SearchSource::SoundCloud => "scsearch12",
    };
    let parent_domain = match source {
        SearchSource::YouTube => "https://www.youtube.com",
        SearchSource::SoundCloud => "https://soundcloud.com",
    };

    args.extend([
        "--dump-single-json".into(),
        "--flat-playlist".into(),
        format!("{prefix}:{query}"),
    ]);

    let output = Command::new(&prog).args(&args).output().await;
    if let Some(ck) = tmp_ck {
        let _ = tokio::fs::remove_file(ck).await;
    }
    let out = output?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(anyhow!(if err.is_empty() {
            "Axtarış zamanı xəta baş verdi".into()
        } else {
            err
        }));
    }

    let info: Value = serde_json::from_slice(&out.stdout)?;
    let arr = info
        .get("entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut results = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        if item.is_null() {
            continue;
        }
        results.push(PlaylistEntry {
            index: idx + 1,
            title: item
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("Bilinməyən")
                .to_string(),
            uploader: item
                .get("channel")
                .or_else(|| item.get("uploader"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            duration: item.get("duration").and_then(Value::as_f64),
            url: normalize_entry_url(item, parent_domain),
            thumbnail: pick_best_thumb(item),
            unavailable: false,
            selected: idx == 0,
        });
    }
    Ok(results)
}

pub async fn fetch_thumbnail_image(url: String) -> Result<ColorImage> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/133.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    let bytes = client.get(&url).send().await?.error_for_status()?.bytes().await?;
    let decoded = tokio::task::spawn_blocking(move || -> Result<ColorImage> {
        let dyn_img = image::load_from_memory(&bytes)?;
        let scaled = dyn_img.thumbnail(360, 204);
        let rgba = scaled.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice()))
    })
    .await??;
    Ok(decoded)
}

pub async fn execute_download_job(job: DownloadJob, tx: UnboundedSender<EngineEvent>) {
    let id = job.id.clone();
    let cancel_flag = job.cancel_flag.clone();

    if cancel_flag.load(Ordering::Relaxed) {
        let _ = tx.send(EngineEvent::JobFinished {
            id,
            result: Err("Ləğv edildi".into()),
            cancelled: true,
        });
        return;
    }

    let _ = tx.send(EngineEvent::JobStatusUpdate {
        id: id.clone(),
        status: JobStatus::Fetching,
        progress: 0.0,
        speed: String::new(),
        eta: String::new(),
        item_index: 1,
        item_total: job.item_total.max(1),
        title: None,
        thumbnail: None,
        download_dir: None,
    });

    let mut items: Vec<(String, String)> = Vec::new();
    let mut resolved_title = job.title.clone();
    let mut resolved_thumb = job.thumbnail.clone();
    let mut resolved_uploader = job.uploader.clone();
    let mut is_playlist = false;

    if let Some(sel) = &job.selected_entries {
        is_playlist = true;
        for entry in sel {
            items.push((entry.url.clone(), entry.title.clone()));
        }
    } else {
        match inspect_url_async(job.url.clone(), job.settings_snapshot.clone()).await {
            Ok(meta) => {
                resolved_title = meta.title.clone();
                if resolved_thumb.is_empty() {
                    resolved_thumb = meta.thumbnail.clone();
                }
                if resolved_uploader.is_empty() {
                    resolved_uploader = meta.uploader.clone();
                }
                if meta.is_playlist {
                    is_playlist = true;
                    for e in meta.entries {
                        if !e.unavailable {
                            items.push((e.url, e.title));
                        }
                    }
                } else {
                    items.push((meta.url, meta.title));
                }
            }
            Err(_) => {
                items.push((job.url.clone(), job.title.clone()));
            }
        }
    }

    if items.is_empty() {
        let _ = tx.send(EngineEvent::JobFinished {
            id,
            result: Err("Yüklənəcək aktiv media tapılmadı.".into()),
            cancelled: false,
        });
        return;
    }

    let total = items.len();
    let mut target_dir = PathBuf::from(&job.download_dir);
    if is_playlist {
        let date_folder = chrono::Local::now().format("%d-%m-%Y").to_string();
        target_dir = target_dir.join("playlist").join(date_folder);
    }
    let _ = tokio::fs::create_dir_all(&target_dir).await;
    let target_dir_str = target_dir.to_string_lossy().into_owned();

    let mut success_count = 0usize;
    let mut last_file = String::new();
    let mut last_error = String::new();

    for (idx0, (item_url, item_title)) in items.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = tx.send(EngineEvent::JobFinished {
                id,
                result: Err("Ləğv edildi".into()),
                cancelled: true,
            });
            return;
        }

        let pos = idx0 + 1;
        let _ = tx.send(EngineEvent::Log {
            kind: if total > 1 {
                LogKind::DownloadingItem {
                    pos,
                    total,
                    title: item_title.clone(),
                }
            } else {
                LogKind::Downloading {
                    title: item_title.clone(),
                }
            },
            level: ToastKind::Info,
        });

        let _ = tx.send(EngineEvent::JobStatusUpdate {
            id: id.clone(),
            status: JobStatus::Downloading,
            progress: ((idx0 as f32) / (total as f32)) * 100.0,
            speed: String::new(),
            eta: String::new(),
            item_index: pos,
            item_total: total,
            title: Some(resolved_title.clone()),
            thumbnail: if resolved_thumb.is_empty() {
                None
            } else {
                Some(resolved_thumb.clone())
            },
            download_dir: Some(target_dir_str.clone()),
        });

        match download_single_stream(
            &id,
            item_url,
            &target_dir,
            pos,
            total,
            &job,
            cancel_flag.clone(),
            &tx,
        )
        .await
        {
            Ok(fp) => {
                success_count += 1;
                if !fp.is_empty() {
                    last_file = fp;
                }
            }
            Err(e) => {
                if cancel_flag.load(Ordering::Relaxed) {
                    let _ = tx.send(EngineEvent::JobFinished {
                        id,
                        result: Err("Ləğv edildi".into()),
                        cancelled: true,
                    });
                    return;
                }
                last_error = e.to_string();
                if total > 1 {
                    let _ = tx.send(EngineEvent::Log {
                        kind: LogKind::SkippedItem {
                            pos,
                            total,
                            error: last_error.clone(),
                        },
                        level: ToastKind::Warn,
                    });
                }
            }
        }
    }

    if success_count == 0 {
        let msg = if last_error.is_empty() {
            "Yükləmə uğursuz oldu. Çərəz və ya bağlantını yoxlayın.".into()
        } else {
            last_error
        };
        let _ = tx.send(EngineEvent::Log {
            kind: LogKind::Error { error: msg.clone() },
            level: ToastKind::Error,
        });
        let _ = tx.send(EngineEvent::JobFinished {
            id,
            result: Err(msg),
            cancelled: false,
        });
        return;
    }

    let final_path = if total == 1 && !last_file.is_empty() {
        last_file.clone()
    } else {
        target_dir_str.clone()
    };

    let filesize = if total == 1 && !last_file.is_empty() {
        tokio::fs::metadata(&last_file)
            .await
            .map(|m| m.len())
            .unwrap_or(0)
    } else {
        0
    };

    let hist = HistoryItem {
        id: id.clone(),
        title: resolved_title.clone(),
        uploader: resolved_uploader,
        thumbnail: resolved_thumb,
        platform: job.platform.clone(),
        format: job.format.clone(),
        quality_label: job.quality_label.clone(),
        item_total: total,
        filepath: final_path.clone(),
        download_dir: target_dir_str,
        filesize,
        url: job.url.clone(),
        finished_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };

    let _ = tx.send(EngineEvent::Log {
        kind: LogKind::Completed {
            title: resolved_title.clone(),
        },
        level: ToastKind::Success,
    });

    let _ = tx.send(EngineEvent::JobFinished {
        id,
        result: Ok((final_path, Some(hist))),
        cancelled: false,
    });
}

#[allow(clippy::too_many_arguments)]
async fn download_single_stream(
    job_id: &str,
    item_url: &str,
    target_dir: &Path,
    pos: usize,
    total: usize,
    job: &DownloadJob,
    cancel_flag: Arc<AtomicBool>,
    tx: &UnboundedSender<EngineEvent>,
) -> Result<String> {
    let (prog, mut args) = resolve_ytdlp_launcher().ok_or_else(|| anyhow!("yt-dlp tapılmadı"))?;
    let cfg = &job.settings_snapshot;
    let (common, tmp_ck) = build_common_args(cfg);
    args.extend(common);

    let tpl_name = match cfg.filename_template.as_str() {
        "artist_title" => "%(uploader,channel|Media)s - %(title)s.%(ext)s".to_string(),
        "index_title" if total > 1 => format!("{pos:02} - %(title)s.%(ext)s"),
        _ => "%(title)s.%(ext)s".to_string(),
    };
    let out_tmpl = target_dir.join(tpl_name).to_string_lossy().into_owned();

    args.extend([
        "--no-playlist".into(),
        "--newline".into(),
        "--no-simulate".into(),
        "--progress-template".into(),
        "download:__OMNI__|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s".into(),
        "--print".into(),
        "after_move:__OMNI_FILE__|%(filepath)s".into(),
        "-o".into(),
        out_tmpl,
    ]);

    if cfg!(target_os = "windows") {
        args.push("--windows-filenames".into());
    }

    let ff = has_ffmpeg();
    let fmt = job.format.as_str();
    let qual = job.quality.as_str();

    match job.media_type {
        MediaType::Audio => {
            args.extend(["-f".into(), "bestaudio[acodec!=none]/best[acodec!=none]/bestaudio/best".into()]);
            if ff {
                args.extend(["-x".into(), "--audio-format".into(), fmt.into()]);
                if fmt != "flac" && fmt != "wav" {
                    let qarg = match qual {
                        "320" => "320K",
                        "256" => "256K",
                        "192" => "192K",
                        "128" => "128K",
                        _ => "320K",
                    };
                    args.extend(["--audio-quality".into(), qarg.into()]);
                }
            }
        }
        MediaType::Video => {
            let selector = if qual == "best" || qual.parse::<u32>().is_err() {
                "bestvideo[vcodec!=none]+bestaudio[acodec!=none]/best[vcodec!=none][acodec!=none]/bestvideo+bestaudio/best".to_string()
            } else {
                let h = qual;
                format!(
                    "bestvideo[height<={h}][vcodec!=none]+bestaudio[acodec!=none]/best[height<={h}][vcodec!=none][acodec!=none]/best[vcodec!=none][acodec!=none]/bestvideo+bestaudio/best"
                )
            };
            args.extend(["-f".into(), selector]);
            if fmt == "mp4" {
                let sort_expr = if qual == "best" || qual.parse::<u32>().is_err() {
                    "vcodec:h264,acodec:aac,ext:mp4:m4a".to_string()
                } else {
                    format!("res:{qual},vcodec:h264,acodec:aac,ext:mp4:m4a")
                };
                args.extend(["-S".into(), sort_expr]);
            }
            if ff {
                args.extend(["--merge-output-format".into(), fmt.into()]);
                if fmt == "mp4" {
                    args.extend([
                        "--postprocessor-args".into(),
                        "Merger+ffmpeg_o:-c:v copy -c:a aac -b:a 192k".into(),
                    ]);
                }
            }
        }
    }

    if cfg.subtitles && job.media_type == MediaType::Video {
        let langs = if cfg.subtitle_langs.trim().is_empty() {
            "az,tr,en"
        } else {
            cfg.subtitle_langs.trim()
        };
        args.extend([
            "--write-subs".into(),
            "--write-auto-subs".into(),
            "--sub-langs".into(),
            langs.into(),
        ]);
        if ff {
            args.extend(["--convert-subs".into(), "srt".into()]);
            if fmt == "mp4" || fmt == "mkv" {
                args.push("--embed-subs".into());
            }
        }
    }

    if cfg.sponsorblock && ff {
        args.extend(["--sponsorblock-remove".into(), "sponsor,selfpromo,interaction".into()]);
    }

    if ff && cfg.embed_metadata {
        args.extend(["--embed-metadata".into(), "--embed-chapters".into()]);
    }
    if ff && cfg.embed_thumbnail && matches!(fmt, "mp3" | "m4a" | "flac" | "opus" | "mp4" | "mkv") {
        args.extend([
            "--embed-thumbnail".into(),
            "--convert-thumbnails".into(),
            "jpg".into(),
        ]);
    }

    let ts = job.trim_start.trim();
    let te = job.trim_end.trim();
    if ff && (!ts.is_empty() || !te.is_empty()) {
        let s_part = if ts.is_empty() { "0" } else { ts };
        let e_part = if te.is_empty() { "inf" } else { te };
        args.extend([
            "--download-sections".into(),
            format!("*{s_part}-{e_part}"),
            "--force-keyframes-at-cuts".into(),
        ]);
    }

    args.push(item_url.to_string());

    let mut child = Command::new(&prog)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("yt-dlp başladıla bilmədi")?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();

    let stderr_task = tokio::spawn(async move {
        let mut rdr = BufReader::new(stderr).lines();
        let mut last_line = String::new();
        while let Ok(Some(l)) = rdr.next_line().await {
            if !l.trim().is_empty() {
                last_line = l;
            }
        }
        last_line
    });

    let mut lines = BufReader::new(stdout).lines();
    let mut final_filepath = String::new();
    let mut ticker = tokio::time::interval(std::time::Duration::from_millis(120));

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                if cancel_flag.load(Ordering::Relaxed) {
                    let _ = child.kill().await;
                    if let Some(ck) = tmp_ck {
                        let _ = tokio::fs::remove_file(ck).await;
                    }
                    return Err(anyhow!("Ləğv edildi"));
                }
            }
            line_res = lines.next_line() => {
                match line_res {
                    Ok(Some(line)) => {
                        let trimmed = line.trim();
                        if let Some(rest) = trimmed.strip_prefix("__OMNI__|") {
                            let parts: Vec<&str> = rest.split('|').collect();
                            let raw_pct = parts.first().copied().unwrap_or("0").trim().trim_end_matches('%').trim();
                            let item_pct = raw_pct.parse::<f32>().unwrap_or(0.0).clamp(0.0, 100.0);
                            let overall = (((pos - 1) as f32 + item_pct / 100.0) / (total as f32)) * 100.0;
                            let spd_raw = parts.get(1).copied().unwrap_or("").trim();
                            let eta_raw = parts.get(2).copied().unwrap_or("").trim();

                            let speed = if spd_raw.contains("Unknown") || spd_raw == "NA" { "" } else { spd_raw };
                            let eta = if eta_raw.contains("Unknown") || eta_raw == "NA" { "" } else { eta_raw };

                            let st = if item_pct >= 99.8 {
                                JobStatus::Processing
                            } else {
                                JobStatus::Downloading
                            };

                            let _ = tx.send(EngineEvent::JobStatusUpdate {
                                id: job_id.to_string(),
                                status: st,
                                progress: overall.clamp(0.0, 99.6),
                                speed: speed.to_string(),
                                eta: eta.to_string(),
                                item_index: pos,
                                item_total: total,
                                title: None,
                                thumbnail: None,
                                download_dir: None,
                            });
                        } else if let Some(fp) = trimmed.strip_prefix("__OMNI_FILE__|") {
                            final_filepath = fp.trim().to_string();
                        }
                    }
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
        }
    }

    let status = child.wait().await?;
    if let Some(ck) = tmp_ck {
        let _ = tokio::fs::remove_file(ck).await;
    }
    let err_tail = stderr_task.await.unwrap_or_default();

    if !status.success() {
        return Err(anyhow!(if err_tail.is_empty() {
            "Media yüklənə bilmədi".into()
        } else {
            err_tail
        }));
    }

    Ok(final_filepath)
}

pub fn open_or_reveal_path(path_str: &str, reveal: bool) {
    if path_str.is_empty() {
        return;
    }
    let mut p = PathBuf::from(path_str);
    if !p.exists() {
        if let Some(parent) = p.parent() {
            if parent.exists() {
                p = parent.to_path_buf();
            } else {
                return;
            }
        } else {
            return;
        }
    }

    #[cfg(target_os = "windows")]
    {
        if reveal && p.is_file() {
            let _ = std::process::Command::new("explorer")
                .arg(format!("/select,{}", p.display()))
                .spawn();
        } else {
            let _ = std::process::Command::new("explorer").arg(&p).spawn();
        }
    }

    #[cfg(target_os = "macos")]
    {
        if reveal && p.is_file() {
            let _ = std::process::Command::new("open").arg("-R").arg(&p).spawn();
        } else {
            let _ = std::process::Command::new("open").arg(&p).spawn();
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = if reveal && p.is_file() {
            p.parent().unwrap_or(&p).to_path_buf()
        } else {
            p
        };
        let _ = std::process::Command::new("xdg-open")
            .arg(&target)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
