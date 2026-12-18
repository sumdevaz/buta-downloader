use crate::engine::{
    download_latest_ytdlp, ensure_and_probe_engine, execute_download_job, fetch_thumbnail_image,
    inspect_url_async, open_or_reveal_path, search_media_async, EngineEvent,
};
use crate::i18n::{detect_platform, format_log, platform_display_name, tr};
use crate::models::{
    app_base_dir, DeckTab, DownloadJob, HistoryItem, InputMode, JobStatus, Lang, LogEntry,
    LogKind, MediaPreview, MediaType, PlaylistEntry, SearchSource, Settings, ThemeMode, Toast,
    ToastKind,
};
use crate::widgets::{
    animated_check_tile, draw_icon, draw_mini_equalizer, draw_skeleton_card, icon_button,
    lerp_color, lerp_f32, liquid_progress_bar, platform_icon, primary_cta_button,
    sliding_segmented, IconKind, ThemePalette,
};
use egui::{
    Align, Align2, Color32, ComboBox, Context, FontFamily, FontId, Frame, Id, Key, Layout, Margin,
    Order, Pos2, Rect, RichText, Rounding, ScrollArea, Sense, Stroke, TextEdit, TextureHandle,
    TextureOptions, Ui, Vec2,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

pub struct TextureEntry {
    pub handle: TextureHandle,
    pub loaded_at: Instant,
}

pub struct ButaDownloaderApp {
    rt: Handle,
    tx: UnboundedSender<EngineEvent>,
    rx: UnboundedReceiver<EngineEvent>,

    settings: Settings,
    ytdlp_version: String,
    has_ffmpeg: bool,
    updating_engine: bool,

    input_mode: InputMode,
    search_source: SearchSource,
    deck_tab: DeckTab,

    input_text: String,
    trim_start: String,
    trim_end: String,
    error_banner: String,

    inspecting: bool,
    preview: Option<MediaPreview>,
    search_results: Vec<PlaylistEntry>,
    search_seq: u64,
    pending_search_at: Option<Instant>,
    last_searched_query: String,

    jobs: Vec<DownloadJob>,
    active_job_id: Option<String>,
    history: Vec<HistoryItem>,
    logs: Vec<LogEntry>,
    console_open: bool,
    settings_open: bool,

    textures: HashMap<String, TextureEntry>,
    logo_texture: Option<TextureHandle>,
    pending_thumbs: HashSet<String>,
    toasts: Vec<Toast>,
    quick_dirs: Vec<(&'static str, String)>,
    job_counter: u64,
}

impl ButaDownloaderApp {
    pub fn new(cc: &eframe::CreationContext<'_>, rt: Handle) -> Self {
        let (tx, rx) = unbounded_channel();

        let settings = load_settings();
        let history = load_history();

        let tx_init = tx.clone();
        rt.spawn(async move {
            ensure_and_probe_engine(tx_init).await;
        });

        let mut quick_dirs = Vec::new();
        let app_dl = app_base_dir().join("download");
        let _ = std::fs::create_dir_all(&app_dl);
        quick_dirs.push(("dir_app_dl", app_dl.to_string_lossy().into_owned()));
        if let Some(p) = dirs::audio_dir() {
            if p.is_dir() {
                quick_dirs.push(("dir_music", p.to_string_lossy().into_owned()));
            }
        }
        if let Some(p) = dirs::video_dir() {
            if p.is_dir() {
                quick_dirs.push(("dir_videos", p.to_string_lossy().into_owned()));
            }
        }
        if let Some(p) = dirs::download_dir() {
            if p.is_dir() {
                quick_dirs.push(("dir_downloads", p.to_string_lossy().into_owned()));
            }
        }
        if let Some(p) = dirs::desktop_dir() {
            if p.is_dir() {
                quick_dirs.push(("dir_desktop", p.to_string_lossy().into_owned()));
            }
        }

        let logo_texture = image::load_from_memory(include_bytes!("../assets/icon_128.png"))
            .ok()
            .map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
                cc.egui_ctx.load_texture("buta_app_logo", color_img, TextureOptions::LINEAR)
            });

        cc.egui_ctx.request_repaint();

        let now_str = chrono::Local::now().format("%H:%M:%S").to_string();
        Self {
            rt,
            tx,
            rx,
            settings,
            ytdlp_version: "...".into(),
            has_ffmpeg: true,
            updating_engine: false,
            input_mode: InputMode::Url,
            search_source: SearchSource::YouTube,
            deck_tab: DeckTab::Queue,
            input_text: String::new(),
            trim_start: String::new(),
            trim_end: String::new(),
            error_banner: String::new(),
            inspecting: false,
            preview: None,
            search_results: Vec::new(),
            search_seq: 0,
            pending_search_at: None,
            last_searched_query: String::new(),
            jobs: Vec::new(),
            active_job_id: None,
            history,
            logs: vec![LogEntry {
                time: now_str,
                kind: LogKind::Ready,
                level: ToastKind::Success,
            }],
            console_open: true,
            settings_open: false,
            textures: HashMap::new(),
            logo_texture,
            pending_thumbs: HashSet::new(),
            toasts: Vec::new(),
            quick_dirs,
            job_counter: 1,
        }
    }

    fn push_toast(&mut self, msg: impl Into<String>, kind: ToastKind) {
        self.toasts.push(Toast {
            message: msg.into(),
            kind,
            created: Instant::now(),
            duration_secs: 3.2,
        });
    }

    fn push_log(&mut self, kind: LogKind, level: ToastKind) {
        let ts = chrono::Local::now().format("%H:%M:%S").to_string();
        self.logs.push(LogEntry {
            time: ts,
            kind,
            level,
        });
        if self.logs.len() > 180 {
            self.logs.drain(0..(self.logs.len() - 180));
        }
    }

    fn save_settings_disk(&self) {
        let path = app_base_dir().join(".settings_indirici.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(path, json);
        }
    }

    fn save_history_disk(&self) {
        let path = app_base_dir().join(".history_indirici.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.history) {
            let _ = std::fs::write(path, json);
        }
    }

    fn request_thumbnail(&mut self, url: &str) {
        if url.is_empty() || !url.starts_with("http") {
            return;
        }
        if self.textures.contains_key(url) || self.pending_thumbs.contains(url) {
            return;
        }
        self.pending_thumbs.insert(url.to_string());
        let u = url.to_string();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            if let Ok(image) = fetch_thumbnail_image(u.clone()).await {
                let _ = tx.send(EngineEvent::ThumbnailLoaded { url: u, image });
            }
        });
    }

    fn paint_thumbnail(&mut self, ui: &mut Ui, rect: Rect, url: &str, pal: &ThemePalette, rounding: f32) {
        ui.painter().rect(
            rect,
            Rounding::same(rounding),
            pal.bg_control,
            Stroke::new(1.0_f32, pal.border_subtle),
        );
        self.request_thumbnail(url);

        if let Some(entry) = self.textures.get(url) {
            let elapsed = entry.loaded_at.elapsed().as_secs_f32();
            let alpha = (elapsed / 0.24).clamp(0.0, 1.0);
            if alpha < 1.0 {
                ui.ctx().request_repaint();
            }
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
            let mut mesh = egui::Mesh::with_texture(entry.handle.id());
            mesh.add_rect_with_uv(
                rect.shrink(1.0),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
            ui.painter().add(mesh);
        } else {
            let ic_r = Rect::from_center_size(rect.center(), Vec2::splat((rect.height() * 0.36).min(18.0)));
            draw_icon(ui.painter(), ic_r, IconKind::Video, pal.text_muted, 0.0);
        }
    }

    fn looks_like_url(raw: &str) -> bool {
        let s = raw.trim();
        if s.is_empty() || s.contains(char::is_whitespace) {
            return false;
        }
        s.starts_with("http://") || s.starts_with("https://") || detect_platform(s).is_some()
    }

    fn is_effective_search(&self) -> bool {
        if self.input_mode == InputMode::Search {
            return true;
        }
        let s = self.input_text.trim();
        !s.is_empty() && !Self::looks_like_url(s)
    }

    fn trigger_inspect_or_search(&mut self) {
        let q = self.input_text.trim().to_string();
        if q.is_empty() {
            self.error_banner = tr(self.settings.language, "err_empty").to_string();
            return;
        }
        self.error_banner.clear();
        self.pending_search_at = None;
        self.inspecting = true;
        self.search_seq += 1;
        let seq = self.search_seq;
        let cfg = self.settings.clone();
        let tx = self.tx.clone();

        if self.is_effective_search() {
            self.last_searched_query = q.clone();
            self.preview = None;
            let src = self.search_source;
            self.rt.spawn(async move {
                let res = search_media_async(q, src, cfg).await.map_err(|e| e.to_string());
                let _ = tx.send(EngineEvent::SearchResult { seq, res });
            });
        } else {
            self.search_results.clear();
            self.rt.spawn(async move {
                let res = inspect_url_async(q, cfg).await.map_err(|e| e.to_string());
                let _ = tx.send(EngineEvent::InspectResult { seq, res });
            });
        }
    }

    fn enqueue_job(
        &mut self,
        url: String,
        title: String,
        uploader: String,
        thumbnail: String,
        selected_entries: Option<Vec<PlaylistEntry>>,
    ) {
        let cfg = self.settings.clone();
        let (fmt, qual, qual_label) = match cfg.media_type {
            MediaType::Video => {
                let lbl = if cfg.video_quality == "best" {
                    "4K / Max".to_string()
                } else {
                    format!("{}p", cfg.video_quality)
                };
                (cfg.video_format.clone(), cfg.video_quality.clone(), lbl)
            }
            MediaType::Audio => {
                let lbl = if cfg.audio_format == "flac" || cfg.audio_format == "wav" {
                    "Lossless".to_string()
                } else {
                    format!("{} kbps", cfg.audio_quality)
                };
                (cfg.audio_format.clone(), cfg.audio_quality.clone(), lbl)
            }
        };

        self.job_counter += 1;
        let id = format!("job_{}_{}", chrono::Utc::now().timestamp_millis() % 100_000, self.job_counter);
        let item_total = selected_entries.as_ref().map(|v| v.len()).unwrap_or(1).max(1);
        let platform = detect_platform(&url).unwrap_or("generic").to_string();

        let job = DownloadJob {
            id,
            url,
            title: title.clone(),
            uploader,
            thumbnail,
            platform,
            media_type: cfg.media_type,
            format: fmt.clone(),
            quality: qual,
            quality_label: qual_label.clone(),
            trim_start: self.trim_start.trim().to_string(),
            trim_end: self.trim_end.trim().to_string(),
            status: JobStatus::Queued,
            progress: 0.0,
            displayed_progress: 0.0,
            speed: String::new(),
            eta: String::new(),
            item_index: 1,
            item_total,
            filepath: String::new(),
            download_dir: cfg.download_dir.clone(),
            error: String::new(),
            settings_snapshot: cfg,
            selected_entries,
            cancel_flag: Arc::new(AtomicBool::new(false)),
        };

        self.jobs.insert(0, job);
        self.deck_tab = DeckTab::Queue;
        self.push_log(
            LogKind::Queued {
                title,
                format: fmt.to_uppercase(),
                quality: qual_label,
            },
            ToastKind::Info,
        );
        self.push_toast(tr(self.settings.language, "queued_toast"), ToastKind::Info);
        self.pump_queue();
    }

    fn trigger_primary_download(&mut self) {
        self.error_banner.clear();
        let raw = self.input_text.trim().to_string();

        if self.is_effective_search() {
            let chosen: Vec<PlaylistEntry> = self
                .search_results
                .iter()
                .filter(|e| e.selected)
                .cloned()
                .collect();
            if !chosen.is_empty() {
                for item in chosen {
                    self.enqueue_job(item.url, item.title, item.uploader, item.thumbnail, None);
                }
                return;
            }
            if raw.is_empty() {
                self.error_banner = tr(self.settings.language, "err_empty").to_string();
                return;
            }
            self.trigger_inspect_or_search();
            return;
        }

        if let Some(prev) = &self.preview {
            if prev.is_playlist {
                let chosen: Vec<PlaylistEntry> = prev
                    .entries
                    .iter()
                    .filter(|e| e.selected && !e.unavailable)
                    .cloned()
                    .collect();
                if !chosen.is_empty() {
                    self.enqueue_job(
                        prev.url.clone(),
                        prev.title.clone(),
                        prev.uploader.clone(),
                        prev.thumbnail.clone(),
                        Some(chosen),
                    );
                    return;
                }
            }
        }

        if raw.is_empty() {
            self.error_banner = tr(self.settings.language, "err_empty").to_string();
            return;
        }

        let (title, uploader, thumb) = if let Some(prev) = &self.preview {
            (prev.title.clone(), prev.uploader.clone(), prev.thumbnail.clone())
        } else {
            (raw.clone(), String::new(), String::new())
        };
        self.enqueue_job(raw, title, uploader, thumb, None);
    }

    fn pump_queue(&mut self) {
        if self.active_job_id.is_some() {
            return;
        }
        if let Some(job) = self.jobs.iter_mut().rev().find(|j| j.status == JobStatus::Queued) {
            job.status = JobStatus::Fetching;
            let job_clone = job.clone();
            self.active_job_id = Some(job.id.clone());
            let tx = self.tx.clone();
            self.rt.spawn(async move {
                execute_download_job(job_clone, tx).await;
            });
        }
    }

    fn drain_events(&mut self, ctx: &Context) {
        let mut received = false;
        while let Ok(ev) = self.rx.try_recv() {
            received = true;
            match ev {
                EngineEvent::EngineReady {
                    ytdlp_version,
                    has_ffmpeg,
                } => {
                    self.ytdlp_version = ytdlp_version;
                    self.has_ffmpeg = has_ffmpeg;
                }
                EngineEvent::EngineUpdated(res) => {
                    self.updating_engine = false;
                    match res {
                        Ok(ver) => {
                            self.ytdlp_version = ver.clone();
                            let kind = LogKind::YtdlpUpdated { version: ver };
                            let toast_msg = format_log(self.settings.language, &kind);
                            self.push_log(kind, ToastKind::Success);
                            self.push_toast(toast_msg, ToastKind::Success);
                        }
                        Err(e) => {
                            let kind = LogKind::UpdateError { error: e.clone() };
                            self.push_log(kind, ToastKind::Error);
                            self.push_toast(e, ToastKind::Error);
                        }
                    }
                }
                EngineEvent::InspectResult { seq, res } => {
                    if seq != self.search_seq {
                        continue;
                    }
                    self.inspecting = false;
                    match res {
                        Ok(media) => {
                            if !media.thumbnail.is_empty() {
                                self.request_thumbnail(&media.thumbnail);
                            }
                            for entry in media.entries.iter().take(18) {
                                if !entry.thumbnail.is_empty() {
                                    self.request_thumbnail(&entry.thumbnail);
                                }
                            }
                            self.preview = Some(media);
                        }
                        Err(e) => {
                            self.error_banner = e;
                        }
                    }
                }
                EngineEvent::SearchResult { seq, res } => {
                    if seq != self.search_seq {
                        continue;
                    }
                    self.inspecting = false;
                    match res {
                        Ok(items) => {
                            for entry in items.iter().take(15) {
                                if !entry.thumbnail.is_empty() {
                                    self.request_thumbnail(&entry.thumbnail);
                                }
                            }
                            self.search_results = items;
                        }
                        Err(e) => {
                            self.error_banner = e;
                        }
                    }
                }
                EngineEvent::ThumbnailLoaded { url, image } => {
                    self.pending_thumbs.remove(&url);
                    let tex = ctx.load_texture(format!("thumb_{url}"), image, TextureOptions::LINEAR);
                    self.textures.insert(
                        url,
                        TextureEntry {
                            handle: tex,
                            loaded_at: Instant::now(),
                        },
                    );
                }
                EngineEvent::JobStatusUpdate {
                    id,
                    status,
                    progress,
                    speed,
                    eta,
                    item_index,
                    item_total,
                    title,
                    thumbnail,
                    download_dir,
                } => {
                    let mut thumb_to_load = None;
                    if let Some(job) = self.jobs.iter_mut().find(|j| j.id == id) {
                        job.status = status;
                        job.progress = progress;
                        job.speed = speed;
                        job.eta = eta;
                        job.item_index = item_index;
                        job.item_total = item_total;
                        if let Some(t) = title {
                            job.title = t;
                        }
                        if let Some(th) = thumbnail {
                            if !th.is_empty() {
                                thumb_to_load = Some(th.clone());
                                job.thumbnail = th;
                            }
                        }
                        if let Some(dd) = download_dir {
                            job.download_dir = dd;
                        }
                    }
                    if let Some(th) = thumb_to_load {
                        self.request_thumbnail(&th);
                    }
                }
                EngineEvent::JobFinished {
                    id,
                    result,
                    cancelled,
                } => {
                    if self.active_job_id.as_deref() == Some(id.as_str()) {
                        self.active_job_id = None;
                    }
                    let mut toast_msg = None;
                    if let Some(job) = self.jobs.iter_mut().find(|j| j.id == id) {
                        job.speed.clear();
                        job.eta.clear();
                        if cancelled {
                            job.status = JobStatus::Cancelled;
                        } else {
                            match result {
                                Ok((fp, hist_opt)) => {
                                    job.status = JobStatus::Completed;
                                    job.progress = 100.0;
                                    job.filepath = fp;
                                    toast_msg = Some((
                                        format!("{}: {}", tr(self.settings.language, "st_completed"), job.title),
                                        ToastKind::Success,
                                    ));
                                    if let Some(h) = hist_opt {
                                        self.history.insert(0, h);
                                        if self.history.len() > 120 {
                                            self.history.truncate(120);
                                        }
                                        self.save_history_disk();
                                    }
                                }
                                Err(err) => {
                                    job.status = JobStatus::Error;
                                    job.error = err.clone();
                                    toast_msg = Some((err, ToastKind::Error));
                                }
                            }
                        }
                    }
                    if let Some((m, k)) = toast_msg {
                        self.push_toast(m, k);
                    }
                    self.pump_queue();
                }
                EngineEvent::Log { kind, level } => {
                    self.push_log(kind, level);
                }
            }
        }
        if received {
            ctx.request_repaint();
        }
    }

    fn configure_visuals(&self, ctx: &Context, pal: &ThemePalette) {
        let mut style = (*ctx.style()).clone();
        style.visuals.dark_mode = self.settings.theme == ThemeMode::Dark;
        style.visuals.panel_fill = pal.bg_canvas;
        style.visuals.window_fill = pal.bg_panel;
        style.visuals.extreme_bg_color = pal.bg_control;
        style.visuals.faint_bg_color = pal.bg_panel_alt;
        style.visuals.override_text_color = Some(pal.text_primary);
        style.visuals.selection.bg_fill = pal.accent;
        style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

        style.visuals.widgets.noninteractive.bg_fill = pal.bg_panel;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border_subtle);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
        style.visuals.widgets.noninteractive.rounding = Rounding::same(7.0);

        style.visuals.widgets.inactive.bg_fill = pal.bg_control;
        style.visuals.widgets.inactive.weak_bg_fill = pal.bg_control;
        style.visuals.widgets.hovered.weak_bg_fill = pal.bg_control_hover;
        style.visuals.widgets.active.weak_bg_fill = pal.bg_control_hover;
        style.visuals.widgets.open.weak_bg_fill = pal.bg_control_hover;
        style.visuals.widgets.open.bg_fill = pal.bg_control_hover;
        style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.accent);
        style.visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border_subtle);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
        style.visuals.widgets.inactive.rounding = Rounding::same(7.0);

        style.visuals.widgets.hovered.bg_fill = pal.bg_control_hover;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.border_strong);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
        style.visuals.widgets.hovered.rounding = Rounding::same(7.0);

        style.visuals.widgets.active.bg_fill = pal.bg_control_hover;
        style.visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, pal.accent);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
        style.visuals.widgets.active.rounding = Rounding::same(7.0);

        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        ctx.set_style(style);
    }


    fn render_topbar(&mut self, ctx: &Context, pal: &ThemePalette) {
        let is_downloading = self.active_job_id.is_some();
        egui::TopBottomPanel::top("buta_topbar")
            .frame(
                Frame::none()
                    .fill(pal.bg_panel)
                    .inner_margin(Margin::symmetric(22.0, 11.0))
                    .stroke(Stroke::new(1.0_f32, pal.border_subtle)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (logo_r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    if is_downloading {
                        ui.ctx().request_repaint();
                        let pulse = (ui.input(|i| i.time as f32) * 4.5).sin() * 0.5 + 0.5;
                        ui.painter().rect_filled(
                            logo_r.expand(2.0 + pulse * 1.5),
                            Rounding::same(10.0),
                            Color32::from_rgba_unmultiplied(217, 78, 40, (45.0 + pulse * 55.0) as u8),
                        );
                    }
                    if let Some(tex) = &self.logo_texture {
                        let mut mesh = egui::Mesh::with_texture(tex.id());
                        mesh.add_rect_with_uv(
                            logo_r,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.painter().add(mesh);
                    } else {
                        ui.painter().rect_filled(logo_r, Rounding::same(9.0), pal.accent);
                        draw_icon(ui.painter(), logo_r.shrink(7.0), IconKind::Download, Color32::WHITE, 0.0);
                    }

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Buta Downloader")
                            .font(FontId::new(17.5, FontFamily::Name("semibold".into())))
                            .color(pal.text_primary),
                    );
                    if ui.available_width() > 540.0 {
                        ui.label(
                            RichText::new(tr(self.settings.language, "subtitle"))
                                .size(12.5)
                                .color(pal.text_secondary),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let lang = self.settings.language;
                        if icon_button(
                            ui,
                            "btn_settings",
                            Some(IconKind::Settings),
                            tr(lang, "settings"),
                            pal,
                            32.0,
                            false,
                        )
                        .clicked()
                        {
                            self.settings_open = true;
                        }

                        let theme_ic = if self.settings.theme == ThemeMode::Dark {
                            IconKind::Sun
                        } else {
                            IconKind::Moon
                        };
                        if icon_button(ui, "btn_theme", Some(theme_ic), "", pal, 32.0, false).clicked() {
                            self.settings.theme = match self.settings.theme {
                                ThemeMode::Dark => ThemeMode::Light,
                                ThemeMode::Light => ThemeMode::Dark,
                            };
                            self.save_settings_disk();
                        }

                        let cur_lang_idx = match self.settings.language {
                            Lang::Az => 0,
                            Lang::Tr => 1,
                            Lang::En => 2,
                            Lang::Ru => 3,
                        };
                        let next_lang_idx = sliding_segmented(
                            ui,
                            "lang_seg",
                            &[(None, "AZ"), (None, "TR"), (None, "EN"), (None, "RU")],
                            cur_lang_idx,
                            pal,
                            32.0,
                        );
                        if next_lang_idx != cur_lang_idx {
                            self.settings.language = match next_lang_idx {
                                0 => Lang::Az,
                                1 => Lang::Tr,
                                2 => Lang::En,
                                _ => Lang::Ru,
                            };
                            self.save_settings_disk();
                        }

                        if ui.available_width() > 210.0 {
                            Frame::none()
                                .fill(pal.bg_control)
                                .rounding(Rounding::same(7.0))
                                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                .inner_margin(Margin::symmetric(10.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let ff_txt = if self.has_ffmpeg { "FFmpeg" } else { "No FFmpeg" };
                                        ui.label(
                                            RichText::new(format!("yt-dlp {} · {}", self.ytdlp_version, ff_txt))
                                                .font(FontId::new(11.5, FontFamily::Monospace))
                                                .color(pal.text_secondary),
                                        );
                                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                        let dot_col = if self.has_ffmpeg { pal.status_ok } else { pal.status_warn };
                                        ui.painter().circle_filled(dot_r.center(), 3.6, dot_col);
                                    });
                                });
                        }
                    });
                });
            });
    }

    fn render_source_panel(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let lang = self.settings.language;

        Frame::none()
            .fill(pal.bg_panel)
            .rounding(Rounding::same(13.0))
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .inner_margin(Margin::same(18.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let cur_mode = if self.input_mode == InputMode::Url { 0 } else { 1 };
                    let next_mode = sliding_segmented(
                        ui,
                        "input_mode_seg",
                        &[
                            (Some(IconKind::Link), tr(lang, "mode_url")),
                            (Some(IconKind::Search), tr(lang, "mode_search")),
                        ],
                        cur_mode,
                        pal,
                        36.0,
                    );
                    if next_mode != cur_mode {
                        self.input_mode = if next_mode == 0 { InputMode::Url } else { InputMode::Search };
                        self.error_banner.clear();
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let search_active = self.is_effective_search();
                        let (plat_label, plat_ic, recognized) = if search_active {
                            match self.search_source {
                                SearchSource::YouTube => ("YouTube", IconKind::YouTube, true),
                                SearchSource::SoundCloud => ("SoundCloud", IconKind::SoundCloud, true),
                            }
                        } else if let Some(pk) = detect_platform(&self.input_text) {
                            (platform_display_name(pk), platform_icon(pk), true)
                        } else {
                            (tr(lang, "platforms_1000"), IconKind::Globe, false)
                        };

                        let rec_t = ui
                            .ctx()
                            .animate_bool_with_time(Id::new("plat_rec_anim"), recognized, 0.20);
                        let tint_opaque = lerp_color(pal.bg_control, pal.accent, 0.16);
                        let bg = lerp_color(pal.bg_control, tint_opaque, rec_t);
                        let bd = lerp_color(pal.border_subtle, pal.accent, rec_t * 0.7);

                        Frame::none()
                            .fill(bg)
                            .rounding(Rounding::same(99.0))
                            .stroke(Stroke::new(1.0_f32, bd))
                            .inner_margin(Margin::symmetric(11.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(plat_label)
                                            .font(FontId::new(12.0, FontFamily::Name("semibold".into())))
                                            .color(pal.text_primary),
                                    );
                                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                    draw_icon(ui.painter(), ir, plat_ic, pal.text_primary, 0.0);
                                });
                            });
                    });
                });

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let search_active = self.is_effective_search();
                    let action_btn_label = if search_active {
                        tr(lang, "search_btn")
                    } else {
                        tr(lang, "preview")
                    };
                    let clear_space = if self.input_text.is_empty() { 0.0 } else { 42.0 };
                    let reserved_right = 104.0 + 108.0 + clear_space;
                    let edit_w = (ui.available_width() - reserved_right).max(140.0);

                    let hint = if self.input_mode == InputMode::Search {
                        tr(lang, "search_hint")
                    } else {
                        tr(lang, "url_hint")
                    };

                    let prev_text = self.input_text.clone();
                    let edit_resp = ui.add_sized(
                        [edit_w, 40.0],
                        TextEdit::singleline(&mut self.input_text)
                            .hint_text(RichText::new(hint).color(pal.text_muted))
                            .margin(Margin::symmetric(12.0, 10.0)),
                    );

                    if self.input_text != prev_text {
                        let trimmed = self.input_text.trim();
                        if trimmed.is_empty() {
                            self.preview = None;
                            self.search_results.clear();
                            self.pending_search_at = None;
                            self.last_searched_query.clear();
                        } else if Self::looks_like_url(trimmed) && self.input_mode == InputMode::Url {
                            self.preview = None;
                            self.search_results.clear();
                            self.pending_search_at = None;
                            self.last_searched_query.clear();
                        } else if trimmed.chars().count() >= 2 {
                            self.preview = None;
                            self.pending_search_at = Some(Instant::now());
                        } else {
                            self.pending_search_at = None;
                        }
                    }

                    if edit_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        if self.is_effective_search() {
                            self.trigger_inspect_or_search();
                        } else {
                            self.trigger_primary_download();
                        }
                    }

                    if !self.input_text.is_empty()
                        && icon_button(ui, "btn_clear_inp", Some(IconKind::Close), "", pal, 40.0, false).clicked()
                    {
                        self.input_text.clear();
                        self.preview = None;
                        self.search_results.clear();
                        self.error_banner.clear();
                        self.pending_search_at = None;
                        self.last_searched_query.clear();
                    }

                    if icon_button(
                        ui,
                        "btn_paste",
                        Some(IconKind::Paste),
                        tr(lang, "paste"),
                        pal,
                        40.0,
                        false,
                    )
                    .clicked()
                    {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            if let Ok(txt) = cb.get_text() {
                                let clean = txt.trim().to_string();
                                if !clean.is_empty() {
                                    self.input_text = clean.clone();
                                    self.push_toast(tr(lang, "pasted_toast"), ToastKind::Info);
                                    if Self::looks_like_url(&clean) || clean.chars().count() >= 2 {
                                        self.trigger_inspect_or_search();
                                    }
                                }
                            }
                        }
                    }

                    let ic = if self.inspecting {
                        IconKind::Refresh
                    } else if self.is_effective_search() {
                        IconKind::Search
                    } else {
                        IconKind::Eye
                    };
                    if icon_button(
                        ui,
                        "btn_inspect_search",
                        Some(ic),
                        action_btn_label,
                        pal,
                        40.0,
                        self.inspecting,
                    )
                    .clicked()
                        && !self.inspecting
                    {
                        self.trigger_inspect_or_search();
                    }
                });

                ui.add_space(10.0);

                if !self.is_effective_search() {
                    ui.horizontal_wrapped(|ui| {
                        for (ic, name) in [
                            (Some(IconKind::YouTube), "YouTube"),
                            (Some(IconKind::TikTok), "TikTok"),
                            (Some(IconKind::Instagram), "Instagram"),
                            (Some(IconKind::TwitterX), "X / Twitter"),
                            (Some(IconKind::SoundCloud), "SoundCloud"),
                            (None, "Facebook · Reddit · Twitch · Vimeo"),
                        ] {
                            Frame::none()
                                .fill(pal.bg_panel_alt)
                                .rounding(Rounding::same(5.0))
                                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                .inner_margin(Margin::symmetric(8.0, 3.5))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(kind) = ic {
                                            let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                            draw_icon(ui.painter(), r, kind, pal.text_secondary, 0.0);
                                        }
                                        ui.label(RichText::new(name).size(11.5).color(pal.text_secondary));
                                    });
                                });
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr(lang, "search_source")).size(12.5).color(pal.text_secondary));
                        let cur_src = if self.search_source == SearchSource::YouTube { 0 } else { 1 };
                        let next_src = sliding_segmented(
                            ui,
                            "search_src_seg",
                            &[
                                (Some(IconKind::YouTube), "YouTube"),
                                (Some(IconKind::SoundCloud), "SoundCloud"),
                            ],
                            cur_src,
                            pal,
                            32.0,
                        );
                        if next_src != cur_src {
                            self.search_source = if next_src == 0 {
                                SearchSource::YouTube
                            } else {
                                SearchSource::SoundCloud
                            };
                            if !self.input_text.trim().is_empty() {
                                self.trigger_inspect_or_search();
                            }
                        }
                    });
                }

                if !self.error_banner.is_empty() {
                    ui.add_space(10.0);
                    let mut clear_err = false;
                    Frame::none()
                        .fill(Color32::from_rgba_unmultiplied(239, 68, 68, 32))
                        .rounding(Rounding::same(8.0))
                        .stroke(Stroke::new(1.0_f32, pal.status_err))
                        .inner_margin(Margin::symmetric(12.0, 9.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&self.error_banner).size(12.5).color(pal.text_primary));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icon_button(ui, "dismiss_err", Some(IconKind::Close), "", pal, 24.0, false)
                                        .clicked()
                                    {
                                        clear_err = true;
                                    }
                                });
                            });
                        });
                    if clear_err {
                        self.error_banner.clear();
                    }
                }

                if self.inspecting {
                    ui.add_space(12.0);
                    draw_skeleton_card(ui, pal);
                } else if self.is_effective_search() && !self.search_results.is_empty() {
                    ui.add_space(12.0);
                    self.render_search_results(ui, pal);
                } else if !self.is_effective_search() && self.preview.is_some() {
                    ui.add_space(12.0);
                    self.render_media_preview(ui, pal);
                }
            });
    }

    fn render_media_preview(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let Some(preview) = self.preview.clone() else { return };
        let lang = self.settings.language;

        Frame::none()
            .fill(pal.bg_panel_alt)
            .rounding(Rounding::same(10.0))
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (thumb_r, _) = ui.allocate_exact_size(Vec2::new(152.0, 86.0), Sense::hover());
                    self.paint_thumbnail(ui, thumb_r, &preview.thumbnail, pal, 7.0);

                    if let Some(d) = preview.duration {
                        let d_str = format_duration(d);
                        if !d_str.is_empty() {
                            let badge = Rect::from_min_max(
                                Pos2::new(thumb_r.right() - 52.0, thumb_r.bottom() - 22.0),
                                Pos2::new(thumb_r.right() - 5.0, thumb_r.bottom() - 5.0),
                            );
                            ui.painter().rect_filled(
                                badge,
                                Rounding::same(4.0),
                                Color32::from_rgba_unmultiplied(10, 12, 16, 215),
                            );
                            ui.painter().text(
                                badge.center(),
                                Align2::CENTER_CENTER,
                                d_str,
                                FontId::new(11.0, FontFamily::Monospace),
                                Color32::WHITE,
                            );
                        }
                    }

                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&preview.title)
                                .font(FontId::new(14.2, FontFamily::Name("semibold".into())))
                                .color(pal.text_primary),
                        );
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            draw_icon(ui.painter(), ir, platform_icon(&preview.platform), pal.accent, 0.0);
                            ui.label(
                                RichText::new(platform_display_name(&preview.platform))
                                    .font(FontId::new(12.2, FontFamily::Name("semibold".into())))
                                    .color(pal.text_primary),
                            );
                            if !preview.uploader.is_empty() {
                                ui.label(
                                    RichText::new(format!("· {}", preview.uploader))
                                        .size(12.2)
                                        .color(pal.text_secondary),
                                );
                            }
                            if let Some(vc) = preview.view_count {
                                ui.label(
                                    RichText::new(format!("· {}", format_compact(vc)))
                                        .font(FontId::new(11.8, FontFamily::Monospace))
                                        .color(pal.text_secondary),
                                );
                            }
                        });

                        if !preview.available_heights.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for h in preview.available_heights.iter().take(6) {
                                    Frame::none()
                                        .fill(pal.bg_control)
                                        .rounding(Rounding::same(4.0))
                                        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                        .inner_margin(Margin::symmetric(6.0, 2.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!("{h}p"))
                                                    .font(FontId::new(11.0, FontFamily::Monospace))
                                                    .color(pal.text_secondary),
                                            );
                                        });
                                }
                            });
                        }
                    });
                });

                if preview.is_playlist && !preview.entries.is_empty() {
                    ui.add_space(10.0);
                    let mut action_all = None;
                    let valid_total = preview.entries.iter().filter(|e| !e.unavailable).count();
                    let sel_count = preview.entries.iter().filter(|e| e.selected && !e.unavailable).count();

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Playlist ({sel_count} / {valid_total})"))
                                .font(FontId::new(12.5, FontFamily::Name("semibold".into())))
                                .color(pal.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, "pl_none", None, tr(lang, "select_none"), pal, 26.0, false).clicked() {
                                action_all = Some(false);
                            }
                            if icon_button(ui, "pl_all", None, tr(lang, "select_all"), pal, 26.0, false).clicked() {
                                action_all = Some(true);
                            }
                        });
                    });

                    ui.add_space(4.0);
                    let mut toggled_idx = None;
                    ScrollArea::vertical()
                        .id_salt("playlist_scroll")
                        .max_height(210.0)
                        .show(ui, |ui| {
                            for (idx, entry) in preview.entries.iter().enumerate() {
                                let row_bg = if entry.selected { pal.accent_tint } else { pal.bg_panel };
                                Frame::none()
                                    .fill(row_bg)
                                    .rounding(Rounding::same(6.0))
                                    .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                    .inner_margin(Margin::symmetric(10.0, 6.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let mut chk = entry.selected;
                                            if ui
                                                .add_enabled(!entry.unavailable, egui::Checkbox::new(&mut chk, ""))
                                                .changed()
                                            {
                                                toggled_idx = Some((idx, chk));
                                            }
                                            ui.label(
                                                RichText::new(format!("{:02}.", entry.index))
                                                    .font(FontId::new(11.5, FontFamily::Monospace))
                                                    .color(pal.text_muted),
                                            );
                                            ui.label(
                                                RichText::new(&entry.title)
                                                    .size(12.6)
                                                    .color(if entry.unavailable {
                                                        pal.text_muted
                                                    } else {
                                                        pal.text_primary
                                                    }),
                                            );
                                            if let Some(d) = entry.duration {
                                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                    ui.label(
                                                        RichText::new(format_duration(d))
                                                            .font(FontId::new(11.5, FontFamily::Monospace))
                                                            .color(pal.text_secondary),
                                                    );
                                                });
                                            }
                                        });
                                    });
                            }
                        });

                    if let Some(prev_mut) = &mut self.preview {
                        if let Some(val) = action_all {
                            for e in &mut prev_mut.entries {
                                if !e.unavailable {
                                    e.selected = val;
                                }
                            }
                        }
                        if let Some((i, v)) = toggled_idx {
                            if let Some(e) = prev_mut.entries.get_mut(i) {
                                e.selected = v;
                            }
                        }
                    }
                }
            });
    }

    fn render_search_results(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let lang = self.settings.language;
        let snapshot = self.search_results.clone();
        let total = snapshot.len();
        let sel_count = snapshot.iter().filter(|e| e.selected).count();

        let mut action_all = None;
        let mut toggled = None;
        let mut quick_dl = None;

        Frame::none()
            .fill(pal.bg_panel_alt)
            .rounding(Rounding::same(10.0))
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{sel_count} / {total}"))
                            .font(FontId::new(12.5, FontFamily::Name("semibold".into())))
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, "sr_none", None, tr(lang, "select_none"), pal, 26.0, false).clicked() {
                            action_all = Some(false);
                        }
                        if icon_button(ui, "sr_all", None, tr(lang, "select_all"), pal, 26.0, false).clicked() {
                            action_all = Some(true);
                        }
                    });
                });

                ui.add_space(6.0);
                ScrollArea::vertical()
                    .id_salt("search_results_scroll")
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for (idx, item) in snapshot.iter().enumerate() {
                            let bg = if item.selected { pal.accent_tint } else { pal.bg_panel };
                            Frame::none()
                                .fill(bg)
                                .rounding(Rounding::same(7.0))
                                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                .inner_margin(Margin::symmetric(9.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let mut chk = item.selected;
                                        if ui.checkbox(&mut chk, "").changed() {
                                            toggled = Some((idx, chk));
                                        }

                                        let (tr_rect, _) = ui.allocate_exact_size(Vec2::new(54.0, 31.0), Sense::hover());
                                        self.paint_thumbnail(ui, tr_rect, &item.thumbnail, pal, 4.0);

                                        ui.vertical(|ui| {
                                            ui.set_max_width((ui.available_width() - 95.0).max(90.0));
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&item.title)
                                                        .font(FontId::new(12.8, FontFamily::Name("semibold".into())))
                                                        .color(pal.text_primary),
                                                )
                                                .truncate(),
                                            );
                                            if !item.uploader.is_empty() {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&item.uploader)
                                                            .size(11.5)
                                                            .color(pal.text_secondary),
                                                    )
                                                    .truncate(),
                                                );
                                            }
                                        });

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if icon_button(
                                                ui,
                                                &format!("qdl_{idx}"),
                                                Some(IconKind::Download),
                                                "",
                                                pal,
                                                28.0,
                                                false,
                                            )
                                            .clicked()
                                            {
                                                quick_dl = Some(item.clone());
                                            }
                                            if let Some(d) = item.duration {
                                                ui.label(
                                                    RichText::new(format_duration(d))
                                                        .font(FontId::new(11.5, FontFamily::Monospace))
                                                        .color(pal.text_secondary),
                                                );
                                            }
                                        });
                                    });
                                });
                        }
                    });
            });

        if let Some(v) = action_all {
            for r in &mut self.search_results {
                r.selected = v;
            }
        }
        if let Some((i, v)) = toggled {
            if let Some(r) = self.search_results.get_mut(i) {
                r.selected = v;
            }
        }
        if let Some(item) = quick_dl {
            self.enqueue_job(item.url, item.title, item.uploader, item.thumbnail, None);
        }
    }

    fn render_studio_panel(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let lang = self.settings.language;

        Frame::none()
            .fill(pal.bg_panel)
            .rounding(Rounding::same(13.0))
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .inner_margin(Margin::same(18.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "studio_options"))
                            .font(FontId::new(15.0, FontFamily::Name("semibold".into())))
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let cur_m = if self.settings.media_type == MediaType::Video { 0 } else { 1 };
                        let next_m = sliding_segmented(
                            ui,
                            "media_type_seg",
                            &[
                                (Some(IconKind::Video), tr(lang, "video")),
                                (Some(IconKind::Music), tr(lang, "audio")),
                            ],
                            cur_m,
                            pal,
                            35.0,
                        );
                        if next_m != cur_m {
                            self.settings.media_type = if next_m == 0 {
                                MediaType::Video
                            } else {
                                MediaType::Audio
                            };
                            self.save_settings_disk();
                        }
                    });
                });

                ui.add_space(12.0);

                let is_video = self.settings.media_type == MediaType::Video;
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr(lang, "format")).size(12.2).color(pal.text_secondary));
                        if is_video {
                            let fmts = ["mp4", "mkv", "webm"];
                            let cur = fmts.iter().position(|&f| f == self.settings.video_format).unwrap_or(0);
                            let next = sliding_segmented(
                                ui,
                                "vid_fmt_seg",
                                &[(None, "MP4"), (None, "MKV"), (None, "WEBM")],
                                cur,
                                pal,
                                36.0,
                            );
                            if next != cur {
                                self.settings.video_format = fmts[next].to_string();
                                self.save_settings_disk();
                            }
                        } else {
                            let fmts = ["mp3", "m4a", "flac", "wav", "opus"];
                            let cur = fmts.iter().position(|&f| f == self.settings.audio_format).unwrap_or(0);
                            let next = sliding_segmented(
                                ui,
                                "aud_fmt_seg",
                                &[
                                    (None, "MP3"),
                                    (None, "M4A"),
                                    (None, "FLAC"),
                                    (None, "WAV"),
                                    (None, "OPUS"),
                                ],
                                cur,
                                pal,
                                36.0,
                            );
                            if next != cur {
                                self.settings.audio_format = fmts[next].to_string();
                                self.save_settings_disk();
                            }
                        }
                    });

                    ui.add_space(12.0);

                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr(lang, "quality")).size(12.2).color(pal.text_secondary));
                        if is_video {
                            let q_opts = [
                                ("best", "4K / Maksimum"),
                                ("2160", "2160p (4K UHD)"),
                                ("1440", "1440p (2K QHD)"),
                                ("1080", "1080p (Full HD)"),
                                ("720", "720p (HD)"),
                                ("480", "480p (SD)"),
                                ("360", "360p"),
                            ];
                            let cur_lbl = q_opts
                                .iter()
                                .find(|(v, _)| *v == self.settings.video_quality)
                                .map(|(_, l)| *l)
                                .unwrap_or("1080p (Full HD)");
                            ComboBox::from_id_salt("vid_qual_combo")
                                .width(ui.available_width().max(175.0))
                                .selected_text(cur_lbl)
                                .show_ui(ui, |ui| {
                                    for (val, lbl) in q_opts {
                                        if ui
                                            .selectable_value(&mut self.settings.video_quality, val.to_string(), lbl)
                                            .changed()
                                        {
                                            self.save_settings_disk();
                                        }
                                    }
                                });
                        } else if self.settings.audio_format == "flac" || self.settings.audio_format == "wav" {
                            Frame::none()
                                .fill(pal.bg_control)
                                .rounding(Rounding::same(7.0))
                                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                .inner_margin(Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Lossless (Orijinal)").size(13.0).color(pal.text_secondary));
                                });
                        } else {
                            let q_opts = [
                                ("320", "320 kbps (Ən yüksək)"),
                                ("256", "256 kbps (Yüksək)"),
                                ("192", "192 kbps (Standart)"),
                                ("128", "128 kbps (Yüngül)"),
                            ];
                            let cur_lbl = q_opts
                                .iter()
                                .find(|(v, _)| *v == self.settings.audio_quality)
                                .map(|(_, l)| *l)
                                .unwrap_or("320 kbps (Ən yüksək)");
                            ComboBox::from_id_salt("aud_qual_combo")
                                .width(ui.available_width().max(175.0))
                                .selected_text(cur_lbl)
                                .show_ui(ui, |ui| {
                                    for (val, lbl) in q_opts {
                                        if ui
                                            .selectable_value(&mut self.settings.audio_quality, val.to_string(), lbl)
                                            .changed()
                                        {
                                            self.save_settings_disk();
                                        }
                                    }
                                });
                        }
                    });
                });

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    draw_icon(ui.painter(), ir, IconKind::Scissors, pal.text_secondary, 0.0);
                    ui.label(RichText::new(tr(lang, "trim_title")).size(12.2).color(pal.text_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("00:30 — 02:15")
                                .font(FontId::new(11.5, FontFamily::Monospace))
                                .color(pal.text_muted),
                        );
                    });
                });

                ui.horizontal(|ui| {
                    let half = ((ui.available_width() - 24.0) * 0.5).max(90.0);
                    ui.add_sized(
                        [half, 36.0],
                        TextEdit::singleline(&mut self.trim_start)
                            .font(FontId::new(12.8, FontFamily::Monospace))
                            .hint_text(RichText::new(tr(lang, "trim_start")).color(pal.text_muted))
                            .margin(Margin::symmetric(10.0, 8.0)),
                    );
                    ui.label(RichText::new("—").color(pal.text_secondary));
                    ui.add_sized(
                        [half, 36.0],
                        TextEdit::singleline(&mut self.trim_end)
                            .font(FontId::new(12.8, FontFamily::Monospace))
                            .hint_text(RichText::new(tr(lang, "trim_end")).color(pal.text_muted))
                            .margin(Margin::symmetric(10.0, 8.0)),
                    );
                });

                ui.add_space(12.0);

                ui.label(RichText::new(tr(lang, "extras")).size(12.2).color(pal.text_secondary));
                let tile_w = ((ui.available_width() - 8.0) * 0.5).max(140.0);
                let mut changed = false;
                ui.horizontal(|ui| {
                    changed |= animated_check_tile(
                        ui,
                        "chk_thumb",
                        &mut self.settings.embed_thumbnail,
                        tr(lang, "embed_thumb"),
                        pal,
                        true,
                        tile_w,
                    );
                    changed |= animated_check_tile(
                        ui,
                        "chk_meta",
                        &mut self.settings.embed_metadata,
                        tr(lang, "embed_meta"),
                        pal,
                        true,
                        tile_w,
                    );
                });
                ui.horizontal(|ui| {
                    changed |= animated_check_tile(
                        ui,
                        "chk_subs",
                        &mut self.settings.subtitles,
                        tr(lang, "subtitles"),
                        pal,
                        is_video,
                        tile_w,
                    );
                    changed |= animated_check_tile(
                        ui,
                        "chk_sb",
                        &mut self.settings.sponsorblock,
                        tr(lang, "sponsorblock"),
                        pal,
                        true,
                        tile_w,
                    );
                });
                if changed {
                    self.save_settings_disk();
                }

                ui.add_space(12.0);

                ui.label(RichText::new(tr(lang, "folder")).size(12.2).color(pal.text_secondary));
                ui.horizontal(|ui| {
                    let fw = (ui.available_width() - 122.0).max(120.0);
                    if ui
                        .add_sized(
                            [fw, 36.0],
                            TextEdit::singleline(&mut self.settings.download_dir)
                                .font(FontId::new(12.4, FontFamily::Monospace))
                                .margin(Margin::symmetric(10.0, 8.0)),
                        )
                        .changed()
                    {
                        self.save_settings_disk();
                    }

                    if icon_button(
                        ui,
                        "btn_pick_dir",
                        Some(IconKind::Folder),
                        tr(lang, "browse"),
                        pal,
                        36.0,
                        false,
                    )
                    .clicked()
                    {
                        let start = PathBuf::from(&self.settings.download_dir);
                        let mut dlg = rfd::FileDialog::new();
                        if start.is_dir() {
                            dlg = dlg.set_directory(start);
                        }
                        if let Some(chosen) = dlg.pick_folder() {
                            self.settings.download_dir = chosen.to_string_lossy().into_owned();
                            self.save_settings_disk();
                        }
                    }

                    if icon_button(ui, "btn_open_cur_dir", Some(IconKind::External), "", pal, 36.0, false).clicked() {
                        open_or_reveal_path(&self.settings.download_dir, false);
                    }
                });

                if !self.quick_dirs.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        let qdirs = self.quick_dirs.clone();
                        for (label_key, path) in qdirs {
                            let is_cur = self.settings.download_dir == path;
                            let bg = if is_cur { pal.accent_tint } else { pal.bg_panel_alt };
                            let bd = if is_cur { pal.accent_border } else { pal.border_subtle };
                            let resp = Frame::none()
                                .fill(bg)
                                .rounding(Rounding::same(5.0))
                                .stroke(Stroke::new(1.0_f32, bd))
                                .inner_margin(Margin::symmetric(9.0, 3.5))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(tr(lang, label_key)).size(11.5).color(pal.text_primary))
                                })
                                .response
                                .interact(Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                self.settings.download_dir = path;
                                self.save_settings_disk();
                            }
                        }
                    });
                }

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                    draw_icon(ui.painter(), ir, IconKind::Shield, pal.text_secondary, 0.0);

                    let ck_text = match self.settings.cookie_mode.as_str() {
                        "none" | "" => tr(lang, "cookie_none").to_string(),
                        "file" => tr(lang, "cookie_file").to_string(),
                        b => format!("{}: {}", tr(lang, "cookie_browser"), b.to_uppercase()),
                    };
                    ui.label(RichText::new(ck_text).size(12.2).color(pal.text_secondary));
                    if icon_button(ui, "btn_quick_ck", None, tr(lang, "change"), pal, 28.0, false).clicked() {
                        self.settings_open = true;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let multi_count = if self.is_effective_search() && !self.search_results.is_empty() {
                            self.search_results.iter().filter(|e| e.selected).count()
                        } else if let Some(p) = &self.preview {
                            if p.is_playlist {
                                p.entries.iter().filter(|e| e.selected && !e.unavailable).count()
                            } else {
                                0
                            }
                        } else {
                            0
                        };

                        let cta_label = if multi_count > 0 {
                            format!("{} ({multi_count})", tr(lang, "download_selected"))
                        } else {
                            tr(lang, "download_now").to_string()
                        };

                        if primary_cta_button(ui, "btn_primary_dl", IconKind::Download, &cta_label, pal, true).clicked()
                        {
                            self.trigger_primary_download();
                        }
                    });
                });
            });
    }

    fn render_right_deck(&mut self, ui: &mut Ui, pal: &ThemePalette) {
        let lang = self.settings.language;

        Frame::none()
            .fill(pal.bg_panel)
            .rounding(Rounding::same(13.0))
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .inner_margin(Margin::same(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let q_lbl = format!("{} ({})", tr(lang, "queue"), self.jobs.len());
                    let h_lbl = format!("{} ({})", tr(lang, "history"), self.history.len());
                    let cur_t = if self.deck_tab == DeckTab::Queue { 0 } else { 1 };
                    let next_t = sliding_segmented(
                        ui,
                        "deck_tab_seg",
                        &[(None, q_lbl.as_str()), (None, h_lbl.as_str())],
                        cur_t,
                        pal,
                        34.0,
                    );
                    if next_t != cur_t {
                        self.deck_tab = if next_t == 0 { DeckTab::Queue } else { DeckTab::History };
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(
                            ui,
                            "btn_clear_deck",
                            Some(IconKind::Trash),
                            tr(lang, "clear"),
                            pal,
                            32.0,
                            false,
                        )
                        .clicked()
                        {
                            if self.deck_tab == DeckTab::Queue {
                                self.jobs.retain(|j| {
                                    matches!(
                                        j.status,
                                        JobStatus::Queued
                                            | JobStatus::Fetching
                                            | JobStatus::Downloading
                                            | JobStatus::Processing
                                    )
                                });
                            } else {
                                self.history.clear();
                                self.save_history_disk();
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                let list_max_h = if self.console_open { 410.0 } else { 540.0 };

                if self.deck_tab == DeckTab::Queue {
                    self.render_queue_list(ui, pal, list_max_h);
                } else {
                    self.render_history_list(ui, pal, list_max_h);
                }

                ui.add_space(10.0);
                ui.separator();

                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    draw_icon(ui.painter(), ir, IconKind::Terminal, pal.text_secondary, 0.0);
                    let toggle_resp = ui
                        .add(
                            egui::Label::new(
                                RichText::new(tr(lang, "console"))
                                    .font(FontId::new(12.5, FontFamily::Name("semibold".into())))
                                    .color(pal.text_secondary),
                            )
                            .sense(Sense::click()),
                        );
                    if toggle_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if toggle_resp.clicked() {
                        self.console_open = !self.console_open;
                    }

                    if let Some(last) = self.logs.last() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(&last.time)
                                    .font(FontId::new(11.2, FontFamily::Monospace))
                                    .color(pal.text_muted),
                            );
                        });
                    }
                });

                if self.console_open {
                    ui.add_space(4.0);
                    Frame::none()
                        .fill(pal.bg_panel_alt)
                        .rounding(Rounding::same(8.0))
                        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                        .inner_margin(Margin::same(10.0))
                        .show(ui, |ui| {
                            ScrollArea::vertical()
                                .id_salt("console_scroll")
                                .max_height(125.0)
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    for entry in &self.logs {
                                        let col = match entry.level {
                                            ToastKind::Success => pal.status_ok,
                                            ToastKind::Warn => pal.status_warn,
                                            ToastKind::Error => pal.status_err,
                                            ToastKind::Info => pal.text_secondary,
                                        };
                                        ui.label(
                                            RichText::new(format!("[{}] {}", entry.time, format_log(lang, &entry.kind)))
                                                .font(FontId::new(11.4, FontFamily::Monospace))
                                                .color(col),
                                        );
                                    }
                                });
                        });
                }
            });
    }

    fn render_queue_list(&mut self, ui: &mut Ui, pal: &ThemePalette, max_h: f32) {
        let lang = self.settings.language;

        if self.jobs.is_empty() {
            Frame::none()
                .fill(pal.bg_panel_alt)
                .rounding(Rounding::same(10.0))
                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                .inner_margin(Margin::symmetric(20.0, 44.0))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        draw_icon(ui.painter(), ir, IconKind::Download, pal.text_muted, 0.0);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_queue_title"))
                                .font(FontId::new(14.5, FontFamily::Name("semibold".into())))
                                .color(pal.text_primary),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_queue_desc"))
                                .size(12.2)
                                .color(pal.text_secondary),
                        );
                    });
                });
            return;
        }

        let dt = ui.input(|i| i.unstable_dt).clamp(0.001, 0.1);
        let mut needs_repaint = false;
        for j in &mut self.jobs {
            let diff = j.progress - j.displayed_progress;
            if diff.abs() > 0.05 {
                j.displayed_progress += diff * (1.0 - (-10.0 * dt).exp());
                needs_repaint = true;
            } else {
                j.displayed_progress = j.progress;
            }
        }
        if needs_repaint {
            ui.ctx().request_repaint();
        }

        let snapshot = self.jobs.clone();
        let mut cancel_id = None;
        let mut retry_id = None;

        ScrollArea::vertical()
            .id_salt("queue_scroll")
            .max_height(max_h)
            .show(ui, |ui| {
                for job in &snapshot {
                    let is_active = matches!(
                        job.status,
                        JobStatus::Fetching | JobStatus::Downloading | JobStatus::Processing
                    );
                    let border_col = if is_active { pal.status_active } else { pal.border_subtle };

                    Frame::none()
                        .fill(pal.bg_panel_alt)
                        .rounding(Rounding::same(10.0))
                        .stroke(Stroke::new(1.0_f32, border_col))
                        .inner_margin(Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (tr_rect, _) = ui.allocate_exact_size(Vec2::new(58.0, 36.0), Sense::hover());
                                self.paint_thumbnail(ui, tr_rect, &job.thumbnail, pal, 5.0);

                                ui.vertical(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&job.title)
                                                .font(FontId::new(13.2, FontFamily::Name("semibold".into())))
                                                .color(pal.text_primary),
                                        )
                                        .truncate(),
                                    );

                                    ui.horizontal_wrapped(|ui| {
                                        let (st_txt, st_col) = match job.status {
                                            JobStatus::Queued => (tr(lang, "st_queued"), pal.text_secondary),
                                            JobStatus::Fetching => (tr(lang, "st_fetching"), pal.status_active),
                                            JobStatus::Downloading => (tr(lang, "st_downloading"), pal.status_active),
                                            JobStatus::Processing => (tr(lang, "st_processing"), pal.status_warn),
                                            JobStatus::Completed => (tr(lang, "st_completed"), pal.status_ok),
                                            JobStatus::Cancelled => (tr(lang, "st_cancelled"), pal.status_warn),
                                            JobStatus::Error => (tr(lang, "st_error"), pal.status_err),
                                        };
                                        ui.label(
                                            RichText::new(st_txt)
                                                .font(FontId::new(11.5, FontFamily::Name("semibold".into())))
                                                .color(st_col),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "· {} {}",
                                                job.format.to_uppercase(),
                                                job.quality_label
                                            ))
                                            .font(FontId::new(11.3, FontFamily::Monospace))
                                            .color(pal.text_secondary),
                                        );
                                        if job.item_total > 1 {
                                            ui.label(
                                                RichText::new(format!("[{}/{}]", job.item_index, job.item_total))
                                                    .font(FontId::new(11.3, FontFamily::Monospace))
                                                    .color(pal.text_secondary),
                                            );
                                        }
                                        if is_active {
                                            draw_mini_equalizer(ui, pal.accent);
                                        }
                                    });
                                });
                            });

                            ui.add_space(6.0);
                            liquid_progress_bar(
                                ui,
                                job.displayed_progress,
                                is_active,
                                job.status == JobStatus::Completed,
                                pal,
                            );
                            ui.add_space(4.0);

                            ui.horizontal(|ui| {
                                let mut telem = format!("{:.0}%", job.displayed_progress);
                                if !job.speed.is_empty() {
                                    telem.push_str(&format!(" · {}", job.speed));
                                }
                                if !job.eta.is_empty() {
                                    telem.push_str(&format!(" · ETA {}", job.eta));
                                }
                                ui.label(
                                    RichText::new(telem)
                                        .font(FontId::new(11.4, FontFamily::Monospace))
                                        .color(pal.text_secondary),
                                );

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if is_active || job.status == JobStatus::Queued {
                                        if icon_button(
                                            ui,
                                            &format!("cancel_{}", job.id),
                                            Some(IconKind::Close),
                                            tr(lang, "cancel"),
                                            pal,
                                            26.0,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            cancel_id = Some(job.id.clone());
                                        }
                                    } else if matches!(job.status, JobStatus::Error | JobStatus::Cancelled) {
                                        if icon_button(
                                            ui,
                                            &format!("retry_{}", job.id),
                                            Some(IconKind::Refresh),
                                            tr(lang, "retry"),
                                            pal,
                                            26.0,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            retry_id = Some(job.id.clone());
                                        }
                                    } else if job.status == JobStatus::Completed {
                                        let p = if job.filepath.is_empty() {
                                            &job.download_dir
                                        } else {
                                            &job.filepath
                                        };
                                        if icon_button(
                                            ui,
                                            &format!("qdir_{}", job.id),
                                            Some(IconKind::Folder),
                                            tr(lang, "open_folder"),
                                            pal,
                                            26.0,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            open_or_reveal_path(p, true);
                                        }
                                        if icon_button(
                                            ui,
                                            &format!("qplay_{}", job.id),
                                            Some(IconKind::Play),
                                            tr(lang, "open_file"),
                                            pal,
                                            26.0,
                                            false,
                                        )
                                        .clicked()
                                        {
                                            open_or_reveal_path(p, false);
                                        }
                                    }
                                });
                            });

                            if !job.error.is_empty() {
                                ui.label(RichText::new(&job.error).size(11.5).color(pal.status_err));
                            }
                        });
                }
            });

        if let Some(cid) = cancel_id {
            if let Some(j) = self.jobs.iter_mut().find(|j| j.id == cid) {
                j.cancel_flag.store(true, Ordering::Relaxed);
                if j.status == JobStatus::Queued {
                    j.status = JobStatus::Cancelled;
                }
            }
        }
        if let Some(rid) = retry_id {
            if let Some(j) = self.jobs.iter_mut().find(|j| j.id == rid) {
                j.cancel_flag = Arc::new(AtomicBool::new(false));
                j.status = JobStatus::Queued;
                j.progress = 0.0;
                j.displayed_progress = 0.0;
                j.error.clear();
            }
            self.pump_queue();
        }
    }

    fn render_history_list(&mut self, ui: &mut Ui, pal: &ThemePalette, max_h: f32) {
        let lang = self.settings.language;

        if self.history.is_empty() {
            Frame::none()
                .fill(pal.bg_panel_alt)
                .rounding(Rounding::same(10.0))
                .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                .inner_margin(Margin::symmetric(20.0, 44.0))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        draw_icon(ui.painter(), ir, IconKind::Folder, pal.text_muted, 0.0);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_hist_title"))
                                .font(FontId::new(14.5, FontFamily::Name("semibold".into())))
                                .color(pal.text_primary),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_hist_desc"))
                                .size(12.2)
                                .color(pal.text_secondary),
                        );
                    });
                });
            return;
        }

        let snapshot = self.history.clone();
        let mut remove_id = None;

        ScrollArea::vertical()
            .id_salt("history_scroll")
            .max_height(max_h)
            .show(ui, |ui| {
                for item in &snapshot {
                    Frame::none()
                        .fill(pal.bg_panel_alt)
                        .rounding(Rounding::same(10.0))
                        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                        .inner_margin(Margin::same(11.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (tr_rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 34.0), Sense::hover());
                                self.paint_thumbnail(ui, tr_rect, &item.thumbnail, pal, 5.0);

                                ui.vertical(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&item.title)
                                                .font(FontId::new(13.0, FontFamily::Name("semibold".into())))
                                                .color(pal.text_primary),
                                        )
                                        .truncate(),
                                    );
                                    let size_txt = if item.filesize > 0 {
                                        format!(" · {}", format_bytes(item.filesize))
                                    } else {
                                        String::new()
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {} · {}{}",
                                            item.format.to_uppercase(),
                                            item.quality_label,
                                            platform_display_name(&item.platform),
                                            size_txt
                                        ))
                                        .font(FontId::new(11.3, FontFamily::Monospace))
                                        .color(pal.text_secondary),
                                    );
                                });
                            });

                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&item.finished_at)
                                        .font(FontId::new(11.0, FontFamily::Monospace))
                                        .color(pal.text_muted),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icon_button(
                                        ui,
                                        &format!("hdel_{}", item.id),
                                        Some(IconKind::Trash),
                                        "",
                                        pal,
                                        26.0,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        remove_id = Some(item.id.clone());
                                    }
                                    let p = if item.filepath.is_empty() {
                                        &item.download_dir
                                    } else {
                                        &item.filepath
                                    };
                                    if icon_button(
                                        ui,
                                        &format!("hdir_{}", item.id),
                                        Some(IconKind::Folder),
                                        tr(lang, "open_folder"),
                                        pal,
                                        26.0,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        open_or_reveal_path(p, true);
                                    }
                                    if icon_button(
                                        ui,
                                        &format!("hplay_{}", item.id),
                                        Some(IconKind::Play),
                                        tr(lang, "open_file"),
                                        pal,
                                        26.0,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        open_or_reveal_path(p, false);
                                    }
                                });
                            });
                        });
                }
            });

        if let Some(rid) = remove_id {
            self.history.retain(|h| h.id != rid);
            self.save_history_disk();
        }
    }

    fn render_settings_modal(&mut self, ctx: &Context, pal: &ThemePalette) {
        let open_t = ctx.animate_bool_with_time(Id::new("settings_modal_anim"), self.settings_open, 0.18);
        if open_t <= 0.01 {
            return;
        }

        let screen = ctx.screen_rect();
        egui::Area::new(Id::new("settings_backdrop"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    r,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(6, 8, 13, (165.0 * open_t) as u8),
                );
                if resp.clicked() {
                    self.settings_open = false;
                    self.save_settings_disk();
                }
            });

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings_open = false;
            self.save_settings_disk();
        }

        let modal_w = (screen.width() - 40.0).min(540.0);
        let y_slide = lerp_f32(18.0, 0.0, open_t);
        let anchor_pos = Pos2::new(screen.center().x - modal_w * 0.5, (screen.center().y - 240.0 + y_slide).max(28.0));

        let lang = self.settings.language;

        egui::Area::new(Id::new("settings_dialog_card"))
            .order(Order::Foreground)
            .fixed_pos(anchor_pos)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(pal.bg_panel)
                    .rounding(Rounding::same(14.0))
                    .stroke(Stroke::new(1.0_f32, pal.border_strong))
                    .inner_margin(Margin::same(20.0))
                    .show(ui, |ui| {
                        ui.set_width(modal_w - 40.0);

                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "settings_title"))
                                    .font(FontId::new(16.0, FontFamily::Name("semibold".into())))
                                    .color(pal.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, "close_set_btn", Some(IconKind::Close), "", pal, 30.0, false)
                                    .clicked()
                                {
                                    self.settings_open = false;
                                    self.save_settings_disk();
                                }
                            });
                        });

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);

                        ui.label(RichText::new(tr(lang, "cookie_mode_lbl")).size(12.3).color(pal.text_secondary));
                        let cmodes = [
                            ("none", "Çərəzsiz (Standart)"),
                            ("file", "Fayldan (cookie.txt)"),
                            ("brave", "Brave Browser"),
                            ("firefox", "Mozilla Firefox"),
                            ("chrome", "Google Chrome"),
                            ("chromium", "Chromium"),
                            ("edge", "Microsoft Edge"),
                            ("opera", "Opera"),
                            ("vivaldi", "Vivaldi"),
                            ("safari", "Apple Safari (macOS)"),
                        ];
                        let cur_ck = cmodes
                            .iter()
                            .find(|(k, _)| *k == self.settings.cookie_mode)
                            .map(|(_, l)| *l)
                            .unwrap_or("Çərəzsiz");
                        ComboBox::from_id_salt("cookie_mode_combo")
                            .width(ui.available_width())
                            .selected_text(cur_ck)
                            .show_ui(ui, |ui| {
                                for (k, lbl) in cmodes {
                                    ui.selectable_value(&mut self.settings.cookie_mode, k.to_string(), lbl);
                                }
                            });

                        if self.settings.cookie_mode == "file" {
                            ui.add_space(8.0);
                            ui.label(RichText::new(tr(lang, "cookie_path_lbl")).size(12.2).color(pal.text_secondary));
                            ui.horizontal(|ui| {
                                let w = (ui.available_width() - 90.0).max(120.0);
                                ui.add_sized(
                                    [w, 34.0],
                                    TextEdit::singleline(&mut self.settings.cookie_file)
                                        .font(FontId::new(12.2, FontFamily::Monospace))
                                        .margin(Margin::symmetric(10.0, 7.0)),
                                );
                                if icon_button(
                                    ui,
                                    "pick_ck_btn",
                                    Some(IconKind::Folder),
                                    tr(lang, "browse"),
                                    pal,
                                    34.0,
                                    false,
                                )
                                .clicked()
                                {
                                    if let Some(f) = rfd::FileDialog::new()
                                        .add_filter("Cookies", &["txt"])
                                        .set_directory(app_base_dir())
                                        .pick_file()
                                    {
                                        self.settings.cookie_file = f.to_string_lossy().into_owned();
                                    }
                                }
                            });
                        }

                        ui.add_space(10.0);

                        ui.label(RichText::new(tr(lang, "filename_tpl_lbl")).size(12.3).color(pal.text_secondary));
                        let tpls = [
                            ("title", "Başlıq (Title.mp3)"),
                            ("artist_title", "Kanal / İfaçı - Başlıq"),
                            ("index_title", "01 - Başlıq (Playlist)"),
                        ];
                        let cur_tpl = tpls
                            .iter()
                            .find(|(k, _)| *k == self.settings.filename_template)
                            .map(|(_, l)| *l)
                            .unwrap_or("Başlıq (Title.mp3)");
                        ComboBox::from_id_salt("tpl_combo")
                            .width(ui.available_width())
                            .selected_text(cur_tpl)
                            .show_ui(ui, |ui| {
                                for (k, lbl) in tpls {
                                    ui.selectable_value(&mut self.settings.filename_template, k.to_string(), lbl);
                                }
                            });

                        ui.add_space(8.0);
                        let full_w = ui.available_width();
                        animated_check_tile(
                            ui,
                            "chk_pl_sub",
                            &mut self.settings.playlist_subfolder,
                            tr(lang, "playlist_sub_lbl"),
                            pal,
                            true,
                            full_w,
                        );

                        ui.add_space(8.0);
                        ui.label(RichText::new(tr(lang, "sub_langs_lbl")).size(12.2).color(pal.text_secondary));
                        ui.add_sized(
                            [ui.available_width(), 34.0],
                            TextEdit::singleline(&mut self.settings.subtitle_langs)
                                .font(FontId::new(12.3, FontFamily::Monospace))
                                .margin(Margin::symmetric(10.0, 7.0)),
                        );

                        ui.add_space(8.0);
                        ui.label(RichText::new(tr(lang, "proxy_lbl")).size(12.2).color(pal.text_secondary));
                        ui.add_sized(
                            [ui.available_width(), 34.0],
                            TextEdit::singleline(&mut self.settings.proxy)
                                .font(FontId::new(12.3, FontFamily::Monospace))
                                .hint_text(RichText::new("http://127.0.0.1:8080").color(pal.text_muted))
                                .margin(Margin::symmetric(10.0, 7.0)),
                        );

                        ui.add_space(12.0);

                        ui.horizontal(|ui| {
                            let upd_lbl = if self.updating_engine {
                                tr(lang, "updating")
                            } else {
                                tr(lang, "update_engine")
                            };
                            if icon_button(
                                ui,
                                "btn_upd_engine",
                                Some(IconKind::Refresh),
                                upd_lbl,
                                pal,
                                36.0,
                                self.updating_engine,
                            )
                            .clicked()
                                && !self.updating_engine
                            {
                                self.updating_engine = true;
                                let tx = self.tx.clone();
                                self.rt.spawn(async move {
                                    let res = download_latest_ytdlp().await.map_err(|e| e.to_string());
                                    let _ = tx.send(EngineEvent::EngineUpdated(res));
                                });
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if primary_cta_button(
                                    ui,
                                    "btn_save_set",
                                    IconKind::Check,
                                    tr(lang, "close_save"),
                                    pal,
                                    true,
                                )
                                .clicked()
                                {
                                    self.settings_open = false;
                                    self.save_settings_disk();
                                }
                            });
                        });
                    });
            });
    }

    fn render_floating_toasts(&mut self, ctx: &Context, pal: &ThemePalette) {
        self.toasts.retain(|t| t.created.elapsed().as_secs_f32() < t.duration_secs);
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint();

        let screen = ctx.screen_rect();
        let mut y_cursor = screen.bottom() - 22.0;

        for (i, toast) in self.toasts.iter().rev().take(4).enumerate() {
            let age = toast.created.elapsed().as_secs_f32();
            let enter = (age / 0.18).clamp(0.0, 1.0);
            let exit = ((toast.duration_secs - age) / 0.25).clamp(0.0, 1.0);
            let alpha_f = enter.min(exit);
            let slide_x = lerp_f32(28.0, 0.0, 1.0 - (1.0 - enter).powi(3));

            let accent_col = match toast.kind {
                ToastKind::Success => pal.status_ok,
                ToastKind::Warn => pal.status_warn,
                ToastKind::Error => pal.status_err,
                ToastKind::Info => pal.accent,
            };

            let w = 310.0;
            let h = 42.0;
            y_cursor -= h;
            let pos = Pos2::new(screen.right() - w - 22.0 + slide_x, y_cursor);
            y_cursor -= 8.0;

            egui::Area::new(Id::new(("toast_area", i)))
                .order(Order::Tooltip)
                .interactable(false)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                    let bg = pal.bg_panel.gamma_multiply(alpha_f);
                    let bd = accent_col.gamma_multiply(alpha_f);
                    ui.painter().rect(rect, Rounding::same(9.0), bg, Stroke::new(1.2_f32, bd));
                    ui.painter().circle_filled(
                        Pos2::new(rect.left() + 15.0, rect.center().y),
                        4.0,
                        bd,
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 28.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        &toast.message,
                        FontId::new(12.5, FontFamily::Name("semibold".into())),
                        pal.text_primary.gamma_multiply(alpha_f),
                    );
                });
        }
    }
}

impl eframe::App for ButaDownloaderApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.drain_events(ctx);

        if let Some(t0) = self.pending_search_at {
            if t0.elapsed().as_secs_f32() >= 0.65 {
                self.pending_search_at = None;
                let trimmed = self.input_text.trim();
                if self.is_effective_search()
                    && trimmed.chars().count() >= 2
                    && trimmed != self.last_searched_query
                {
                    self.trigger_inspect_or_search();
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
        }

        let pal = ThemePalette::animated(ctx, self.settings.theme);
        self.configure_visuals(ctx, &pal);

        self.render_topbar(ctx, &pal);

        egui::CentralPanel::default()
            .frame(Frame::none().fill(pal.bg_canvas).inner_margin(Margin::symmetric(22.0, 16.0)))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("main_workbench_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let total_w = ui.available_width();
                        if total_w >= 960.0 {
                            let gap = 18.0;
                            let left_w = ((total_w - gap) * 0.575).floor();
                            let right_w = (total_w - gap - left_w).max(320.0);

                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(left_w, ui.available_height()),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_width(left_w);
                                        self.render_source_panel(ui, &pal);
                                        ui.add_space(14.0);
                                        self.render_studio_panel(ui, &pal);
                                    },
                                );
                                ui.add_space(gap - 8.0);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(right_w, ui.available_height()),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_width(right_w);
                                        self.render_right_deck(ui, &pal);
                                    },
                                );
                            });
                        } else {
                            self.render_source_panel(ui, &pal);
                            ui.add_space(14.0);
                            self.render_studio_panel(ui, &pal);
                            ui.add_space(14.0);
                            self.render_right_deck(ui, &pal);
                        }
                    });
            });

        self.render_settings_modal(ctx, &pal);
        self.render_floating_toasts(ctx, &pal);
    }
}

fn load_settings() -> Settings {
    let path = app_base_dir().join(".settings_indirici.json");
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(mut s) = serde_json::from_str::<Settings>(&raw) {
            if !std::path::Path::new(&s.download_dir).is_dir() {
                s.download_dir = Settings::default().download_dir;
            }
            return s;
        }
    }
    Settings::default()
}

fn load_history() -> Vec<HistoryItem> {
    let path = app_base_dir().join(".history_indirici.json");
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(h) = serde_json::from_str::<Vec<HistoryItem>>(&raw) {
            return h;
        }
    }
    Vec::new()
}

fn format_duration(sec: f64) -> String {
    if !sec.is_finite() || sec <= 0.0 {
        return String::new();
    }
    let total = sec.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn format_compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_bytes(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", b as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", b / 1024)
    }
}
