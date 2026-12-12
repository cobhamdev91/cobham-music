//! Cobham Music: a lightweight native YouTube Music client.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod auth;
mod config;
mod mpris;
mod player;
mod ui;

pub use cobham_music::{
    api, decode, downloads, eq, error, i18n, innertube_stream, lyrics, queue, session, stream,
    translate,
};

fn main() -> eframe::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let cfg = config::Config::load();
    let locale = cfg.language.resolve();
    let title = i18n::tr(locale, i18n::Text::AppTitle);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_app_id("cobham-music")
            .with_inner_size([1240.0, 760.0])
            .with_min_inner_size([340.0, 148.0]),
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc, cfg)))),
    )
}
