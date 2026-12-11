//! Bottom playback transport bar.

use std::time::Duration;

use egui::{Align, Layout, RichText, Sense, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::i18n::{Locale, Text, tr};
use crate::queue::RepeatMode;
use crate::ui::theme::{ACCENT, DIM, ERROR, MUTED, TEXT};
use crate::ui::widgets::{fmt_duration, icon_button, play_circle_button, thumb};

pub struct PlayerBarProps<'a> {
    pub current: Option<&'a Item>,
    pub playing: bool,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub position: Duration,
    pub duration: Duration,
    pub volume: f32,
    pub autoplay: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub liked: bool,
    pub right_panel_open: bool,
    pub seek_drag: &'a mut Option<f32>,
    pub locale: Locale,
}

pub enum PlayerBarAction {
    TogglePause,
    Prev,
    Next,
    Seek(Duration),
    SetVolume(f32),
    SetAutoplay(bool),
    ToggleShuffle,
    CycleRepeat,
    ToggleLike,
    OpenLyrics,
    OpenQueue,
    ToggleRightPanel,
}

pub fn show(ui: &mut Ui, props: PlayerBarProps<'_>) -> Vec<PlayerBarAction> {
    let mut actions = Vec::new();
    let locale = props.locale;
    let full = ui.available_rect_before_wrap();
    let w = full.width();
    let left_w = (w * 0.28).clamp(200.0, 340.0);
    let right_w = (w * 0.28).clamp(210.0, 340.0);
    let mid_w = (w - left_w - right_w).max(200.0);
    let h = full.height();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        // Left: artwork, title, artist, heart
        ui.allocate_ui_with_layout(
            vec2(left_w, h),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let Some(cur) = props.current else {
                    ui.label(RichText::new(tr(locale, Text::NothingPlaying)).color(DIM));
                    return;
                };
                thumb(ui, &cur.thumbnail, 56.0, false);
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.set_max_width((left_w - 110.0).max(60.0));
                    ui.add(
                        egui::Label::new(RichText::new(&cur.title).strong().size(14.5)).truncate(),
                    );
                    let (sub, col) = match (props.error, props.loading) {
                        (Some(e), _) => (e, ERROR),
                        (None, true) => (tr(locale, Text::Loading), DIM),
                        _ => (cur.artists.as_str(), DIM),
                    };
                    ui.add(egui::Label::new(RichText::new(sub).color(col).size(12.5)).truncate());
                });
                let (heart_col, heart_tip) = if props.liked {
                    (ACCENT, tr(locale, Text::UnlikeTip))
                } else {
                    (DIM, tr(locale, Text::LikeTip))
                };
                let heart_glyph = if props.liked {
                    fill::HEART
                } else {
                    regular::HEART
                };
                if icon_button(ui, heart_glyph, heart_tip, 18.0, heart_col, props.liked).clicked() {
                    actions.push(PlayerBarAction::ToggleLike);
                }
            },
        );

        // Center: shuffle / prev / play / next / repeat + seek bar
        ui.allocate_ui_with_layout(vec2(mid_w, h), Layout::top_down(Align::Center), |ui| {
            ui.horizontal(|ui| {
                let bw = 4.0 * 32.0 + 38.0 + 4.0 * 8.0;
                ui.add_space(((ui.available_width() - bw) / 2.0).max(0.0));
                ui.spacing_mut().item_spacing.x = 8.0;

                let shuf_col = if props.shuffle { ACCENT } else { DIM };
                if icon_button(
                    ui,
                    regular::SHUFFLE,
                    tr(locale, Text::ShuffleTip),
                    17.0,
                    shuf_col,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::ToggleShuffle);
                }
                if icon_button(
                    ui,
                    fill::SKIP_BACK,
                    tr(locale, Text::PrevTip),
                    19.0,
                    TEXT,
                    true,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::Prev);
                }
                let play_tip = if props.playing {
                    tr(locale, Text::PauseTip)
                } else {
                    tr(locale, Text::PlayTip)
                };
                if play_circle_button(ui, props.playing, play_tip).clicked() {
                    actions.push(PlayerBarAction::TogglePause);
                }
                if icon_button(
                    ui,
                    fill::SKIP_FORWARD,
                    tr(locale, Text::NextTip),
                    19.0,
                    TEXT,
                    true,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::Next);
                }
                let (rep_glyph, rep_col, rep_tip) = match props.repeat {
                    RepeatMode::Off => (regular::REPEAT, DIM, tr(locale, Text::RepeatTip)),
                    RepeatMode::All => (regular::REPEAT, ACCENT, tr(locale, Text::RepeatTip)),
                    RepeatMode::One => {
                        (regular::REPEAT_ONCE, ACCENT, tr(locale, Text::RepeatOneTip))
                    }
                };
                if icon_button(ui, rep_glyph, rep_tip, 17.0, rep_col, false).clicked() {
                    actions.push(PlayerBarAction::CycleRepeat);
                }
            });

            ui.horizontal(|ui| {
                let dur = props.duration.as_secs_f32();
                let pos = props.position.as_secs_f32();
                let mut v = props.seek_drag.unwrap_or(pos);
                ui.add_sized(
                    [42.0, 16.0],
                    egui::Label::new(RichText::new(fmt_duration(v)).size(11.5).color(MUTED)),
                );
                ui.spacing_mut().slider_width = (ui.available_width() - 50.0).max(40.0);
                let resp = ui.add_enabled(
                    dur > 0.0,
                    egui::Slider::new(&mut v, 0.0..=dur.max(1.0)).show_value(false),
                );
                if resp.dragged() {
                    *props.seek_drag = Some(v);
                } else if resp.drag_stopped() || resp.changed() {
                    *props.seek_drag = None;
                    actions.push(PlayerBarAction::Seek(Duration::from_secs_f32(v)));
                }
                ui.add_sized(
                    [42.0, 16.0],
                    egui::Label::new(RichText::new(fmt_duration(dur)).size(11.5).color(MUTED)),
                );
            });
        });

        // Right: lyrics, queue, autoplay, volume, right panel toggle
        ui.allocate_ui_with_layout(
            vec2(right_w, h),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let panel_col = if props.right_panel_open { ACCENT } else { DIM };
                if icon_button(
                    ui,
                    regular::SIDEBAR,
                    tr(locale, Text::RightPanelTip),
                    18.0,
                    panel_col,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::ToggleRightPanel);
                }

                let mut vol = props.volume;
                ui.spacing_mut().slider_width = 84.0;
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    actions.push(PlayerBarAction::SetVolume(vol));
                }
                let speaker = if vol <= 0.01 {
                    regular::SPEAKER_X
                } else if vol < 0.5 {
                    regular::SPEAKER_LOW
                } else {
                    regular::SPEAKER_HIGH
                };
                ui.label(crate::ui::widgets::icon_text(speaker, 17.0, DIM, false));

                if icon_button(
                    ui,
                    regular::QUEUE,
                    tr(locale, Text::QueueBtnTip),
                    18.0,
                    DIM,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::OpenQueue);
                }
                if icon_button(
                    ui,
                    regular::MICROPHONE_STAGE,
                    tr(locale, Text::LyricsBtnTip),
                    18.0,
                    DIM,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::OpenLyrics);
                }

                let mut auto = props.autoplay;
                if ui
                    .checkbox(
                        &mut auto,
                        RichText::new(tr(locale, Text::Autoplay))
                            .color(DIM)
                            .size(12.5),
                    )
                    .on_hover_text(tr(locale, Text::AutoplayTip))
                    .changed()
                {
                    actions.push(PlayerBarAction::SetAutoplay(auto));
                }
            },
        );
    });

    let _ = ui.interact(full, ui.id().with("bar"), Sense::hover());
    actions
}
