#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod engine;
mod i18n;
mod models;
mod widgets;

use app::ButaDownloaderApp;
use egui::{FontData, FontDefinitions, FontFamily, IconData, ViewportBuilder};
use std::sync::Arc;

const FONT_SANS_REG: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
const FONT_SANS_SEMI: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
const FONT_MONO_REG: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon_128.png");

fn build_app_icon() -> IconData {
    let img = image::load_from_memory(APP_ICON_PNG)
        .expect("icon decode")
        .to_rgba8();
    let (width, height) = img.dimensions();
    IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts
        .font_data
        .insert("ibm_regular".to_owned(), FontData::from_static(FONT_SANS_REG));
    fonts
        .font_data
        .insert("ibm_semibold".to_owned(), FontData::from_static(FONT_SANS_SEMI));
    fonts
        .font_data
        .insert("jb_mono".to_owned(), FontData::from_static(FONT_MONO_REG));

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "ibm_regular".to_owned());

    fonts
        .families
        .entry(FontFamily::Name("semibold".into()))
        .or_default()
        .insert(0, "ibm_semibold".to_owned());
    fonts
        .families
        .entry(FontFamily::Name("semibold".into()))
        .or_default()
        .push("ibm_regular".to_owned());

    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "jb_mono".to_owned());

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .enable_all()
        .build()
        .expect("Tokio runtime başladıla bilmədi");

    let handle = rt.handle().clone();

    let viewport = ViewportBuilder::default()
        .with_title("Buta Downloader")
        .with_inner_size([1280.0, 830.0])
        .with_min_inner_size([860.0, 600.0])
        .with_icon(Arc::new(build_app_icon()));

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Buta Downloader",
        native_options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(ButaDownloaderApp::new(cc, handle)))
        }),
    )
}
