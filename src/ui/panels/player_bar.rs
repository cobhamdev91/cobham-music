//! Sleek single-row playback bar with a full-width top progress strip.

use std::time::Duration;

use egui::{Align, Layout, Rect, RichText, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::i18n::{Locale, Text, tr};
use crate::queue::RepeatMode;
use crate::ui::theme::{ACCENT, DIM, ERROR, MUTED, TEXT, semibold_text};
use crate::ui::widgets::{
    fmt_duration, icon_button, icon_text, play_circle_button, slim_slider, thumb, top_seek_bar,
};

pub struct PlayerBarProps<'a> {
    pub bar_rect: Rect,
    pub current: Option<&'a Item>,
    pub playing: bool,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub position: Duration,
    pub duration: Duration,
    pub volume: f32,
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

    // Razor-thin progress bar across the full top edge of the player bar.
    if let Some(to) = top_seek_bar(
        ui,
        props.bar_rect,
        props.position,
        props.duration,
        props.seek_drag,
    ) {
        actions.push(PlayerBarAction::Seek(to));
    }

    let full = ui.available_rect_before_wrap();
    let w = full.width();
    let mid_w = 224.0_f32.min(w * 0.34);
    let side_w = ((w - mid_w) / 2.0).max(160.0);
    let (left_w, right_w) = (side_w, side_w);
    let h = full.height();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        // Left: 46px cover + title/artist + heart
        ui.allocate_ui_with_layout(
            vec2(left_w, h),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let Some(cur) = props.current else {
                    ui.label(
                        RichText::new(tr(locale, Text::NothingPlaying))
                            .color(MUTED)
                            .size(13.0),
                    );
                    return;
                };
                thumb(ui, &cur.thumbnail, 46.0, false);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.set_max_width((left_w - 104.0).max(60.0));
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(semibold_text(&cur.title, 13.5, TEXT)).truncate());
                    let (sub, col) = match (props.error, props.loading) {
                        (Some(e), _) => (e, ERROR),
                        (None, true) => (tr(locale, Text::Loading), DIM),
                        _ => (cur.artists.as_str(), DIM),
                    };
                    ui.add(egui::Label::new(RichText::new(sub).color(col).size(12.0)).truncate());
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
                if icon_button(ui, heart_glyph, heart_tip, 17.5, heart_col, props.liked).clicked() {
                    actions.push(PlayerBarAction::ToggleLike);
                }
            },
        );

        // Center: Shuffle / Prev / white Play-Pause / Next / Repeat
        ui.allocate_ui_with_layout(vec2(mid_w, h), Layout::left_to_right(Align::Center), |ui| {
            let bw = 4.0 * 32.0 + 38.0 + 4.0 * 8.0;
            ui.add_space(((mid_w - bw) / 2.0).max(0.0));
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
                18.5,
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
                18.5,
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
                RepeatMode::One => (regular::REPEAT_ONCE, ACCENT, tr(locale, Text::RepeatOneTip)),
            };
            if icon_button(ui, rep_glyph, rep_tip, 17.0, rep_col, false).clicked() {
                actions.push(PlayerBarAction::CycleRepeat);
            }
        });

        // Right: time, slim volume slider, lyrics, queue, Now Playing panel toggle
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
                    17.5,
                    panel_col,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::ToggleRightPanel);
                }
                if icon_button(
                    ui,
                    regular::QUEUE,
                    tr(locale, Text::QueueBtnTip),
                    17.5,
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
                    17.5,
                    DIM,
                    false,
                )
                .clicked()
                {
                    actions.push(PlayerBarAction::OpenLyrics);
                }

                let mut vol = props.volume;
                if slim_slider(ui, &mut vol, 82.0, egui::Color32::WHITE) {
                    actions.push(PlayerBarAction::SetVolume(vol));
                }
                let speaker = if vol <= 0.01 {
                    regular::SPEAKER_X
                } else if vol < 0.5 {
                    regular::SPEAKER_LOW
                } else {
                    regular::SPEAKER_HIGH
                };
                ui.label(icon_text(speaker, 16.5, DIM, false));

                if props.duration > Duration::ZERO {
                    ui.add_space(6.0);
                    let shown_pos = props
                        .seek_drag
                        .unwrap_or_else(|| props.position.as_secs_f32());
                    let time_txt = format!(
                        "{} / {}",
                        fmt_duration(shown_pos),
                        fmt_duration(props.duration.as_secs_f32())
                    );
                    ui.label(RichText::new(time_txt).size(11.5).color(MUTED));
                }
            },
        );
    });

    actions
}
