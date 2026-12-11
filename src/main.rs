//! Cobham Music: a lightweight native YouTube Music client.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod api;
mod audio;
mod auth;
mod config;
mod decode;
mod downloads;
mod eq;
mod error;
mod i18n;
mod lyrics;
mod mpris;
mod player;
mod queue;
mod stream;
mod ui;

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
