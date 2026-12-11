//! Cobham Music: a lightweight native YouTube Music client.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod api;
mod audio;
mod config;
mod decode;
mod player;
mod queue;
mod stream;
mod ui;

fn main() -> eframe::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Cobham Music")
            .with_app_id("cobham-music")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Cobham Music",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}
