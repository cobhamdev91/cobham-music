//! Sleek single-row playback bar with full-width top seek strip, mute toggle and expand control.

use std::time::Duration;

use egui::{Align, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Ui, pos2, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::i18n::{Locale, Text, tr};
use crate::queue::RepeatMode;
use crate::ui::theme::{ACCENT, DIM, ERROR, MUTED, TEXT, semibold_text};
use crate::ui::widgets::{
    fmt_duration, icon_button, play_circle_button, slim_slider, thumb, top_seek_bar,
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
    pub eq_enabled: bool,
    pub right_panel_open: bool,
    pub expanded_open: bool,
    pub seek_drag: &'a mut Option<f32>,
    pub locale: Locale,
}

pub enum PlayerBarAction {
    TogglePause,
    RetryStream,
    Prev,
    Next,
    Seek(Duration),
    SetVolume(f32),
    ToggleMute,
    ToggleShuffle,
    CycleRepeat,
    ToggleLike,
    OpenArtist(String, String),
    OpenEq,
    OpenLyrics,
    OpenQueue,
    ToggleRightPanel,
    ToggleMiniPlayer,
    ToggleExpanded,
}

pub fn show(ui: &mut Ui, props: PlayerBarProps<'_>) -> Vec<PlayerBarAction> {
    let mut actions = Vec::new();
    let locale = props.locale;

    // Full-width razor-thin progress strip along the very top edge.
    if let Some(to) = top_seek_bar(
        ui,
        props.bar_rect,
        props.position,
        props.duration,
        props.loading,
        props.seek_drag,
    ) {
        actions.push(PlayerBarAction::Seek(to));
    }

    let full = ui.available_rect_before_wrap();
    ui.allocate_rect(full, Sense::hover());
    let w = full.width().max(320.0);
    let mid_w = 216.0_f32.min(w * 0.34);
    let left_w = ((w - mid_w) * 0.44).max(120.0);
    let right_w = (w - left_w - mid_w).max(120.0);
    let h = full.height();

    let left_rect = Rect::from_min_size(full.min, vec2(left_w, h));
    let mid_rect = Rect::from_min_size(pos2(full.min.x + left_w, full.min.y), vec2(mid_w, h));
    let right_rect = Rect::from_min_size(
        pos2(full.min.x + left_w + mid_w, full.min.y),
        vec2(right_w, h),
    );

    // Left: clickable 46px cover (shows ^ badge on hover) + title/artist + heart
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(left_rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.x = 12.0;
            let Some(cur) = props.current else {
                ui.label(
                    RichText::new(tr(locale, Text::NothingPlaying))
                        .color(MUTED)
                        .size(13.0),
                );
                return;
            };
            let art_rect = thumb(ui, &cur.thumbnail, 46.0, false);
            let art_resp = ui
                .interact(art_rect, ui.id().with("bar_cover"), Sense::click())
                .on_hover_text(if props.expanded_open {
                    tr(locale, Text::CollapsePlayerTip)
                } else {
                    tr(locale, Text::ExpandPlayerTip)
                });
            if art_resp.hovered() {
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(5),
                    Color32::from_black_alpha(140),
                );
                let glyph = if props.expanded_open {
                    regular::CARET_DOWN
                } else {
                    regular::CARET_UP
                };
                ui.painter().text(
                    art_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    FontId::proportional(18.0),
                    Color32::WHITE,
                );
            }
            if art_resp.clicked() {
                actions.push(PlayerBarAction::ToggleExpanded);
            }

            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.set_max_width((left_w - 108.0).max(60.0));
                ui.spacing_mut().item_spacing.y = 1.0;
                let title_resp = ui.add(
                    egui::Label::new(semibold_text(&cur.title, 13.5, TEXT))
                        .truncate()
                        .sense(Sense::click()),
                );
                if title_resp.clicked() {
                    actions.push(PlayerBarAction::ToggleExpanded);
                }
                match (props.error, props.loading) {
                    (Some(e), _) => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.set_max_width((left_w - 110.0).max(60.0));
                            ui.add(
                                egui::Label::new(RichText::new(e).color(ERROR).size(11.5))
                                    .truncate(),
                            );
                            if icon_button(
                                ui,
                                regular::ARROW_CLOCKWISE,
                                tr(locale, Text::RetryBtn),
                                13.0,
                                ERROR,
                                false,
                            )
                            .clicked()
                            {
                                actions.push(PlayerBarAction::RetryStream);
                            }
                        });
                    }
                    (None, true) => {
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(locale, Text::Loading))
                                    .color(DIM)
                                    .size(12.0),
                            )
                            .truncate(),
                        );
                    }
                    _ => {
                        let artist_resp = ui.add(
                            egui::Label::new(RichText::new(&cur.artists).color(DIM).size(12.0))
                                .truncate()
                                .sense(if cur.artist_id.is_empty() {
                                    Sense::hover()
                                } else {
                                    Sense::click()
                                }),
                        );
                        if !cur.artist_id.is_empty() {
                            if artist_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if artist_resp.clicked() {
                                actions.push(PlayerBarAction::OpenArtist(
                                    cur.artist_id.clone(),
                                    cur.artists.clone(),
                                ));
                            }
                        }
                    }
                }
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

    // Center: Shuffle / Prev / white Play-Pause / Next / Repeat with active dots
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(mid_rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            let bw = 4.0 * 32.0 + 38.0 + 4.0 * 8.0;
            ui.add_space(((mid_w - bw) / 2.0).max(0.0));
            ui.spacing_mut().item_spacing.x = 8.0;

            let shuf_col = if props.shuffle { ACCENT } else { DIM };
            let shuf_resp = icon_button(
                ui,
                regular::SHUFFLE,
                tr(locale, Text::ShuffleTip),
                17.0,
                shuf_col,
                false,
            );
            if props.shuffle {
                active_dot(ui, shuf_resp.rect);
            }
            if shuf_resp.clicked() {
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
            let rep_resp = icon_button(ui, rep_glyph, rep_tip, 17.0, rep_col, false);
            if props.repeat != RepeatMode::Off {
                active_dot(ui, rep_resp.rect);
            }
            if rep_resp.clicked() {
                actions.push(PlayerBarAction::CycleRepeat);
            }
        },
    );

    // Right: time, mute + slim volume, lyrics, queue, eq, mini, side panel, expand chevron
    // Gracefully collapses lower-priority items on narrow windows to prevent overlap.
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            ui.set_clip_rect(right_rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.x = 4.0;

            if props.current.is_some() {
                let (exp_glyph, exp_tip, exp_col) = if props.expanded_open {
                    (
                        regular::CARET_DOWN,
                        tr(locale, Text::CollapsePlayerTip),
                        ACCENT,
                    )
                } else {
                    (regular::CARET_UP, tr(locale, Text::ExpandPlayerTip), DIM)
                };
                if icon_button(ui, exp_glyph, exp_tip, 18.0, exp_col, false).clicked() {
                    actions.push(PlayerBarAction::ToggleExpanded);
                }
            }

            if !props.expanded_open {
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
            }
            if right_w >= 210.0
                && icon_button(
                    ui,
                    regular::PICTURE_IN_PICTURE,
                    tr(locale, Text::MiniPlayerTip),
                    17.5,
                    DIM,
                    false,
                )
                .clicked()
            {
                actions.push(PlayerBarAction::ToggleMiniPlayer);
            }
            let eq_col = if props.eq_enabled { ACCENT } else { DIM };
            let eq_resp = icon_button(
                ui,
                regular::SLIDERS_HORIZONTAL,
                tr(locale, Text::EqBtnTip),
                17.5,
                eq_col,
                false,
            );
            if props.eq_enabled {
                active_dot(ui, eq_resp.rect);
            }
            if eq_resp.clicked() {
                actions.push(PlayerBarAction::OpenEq);
            }
            if right_w >= 260.0
                && icon_button(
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
            if right_w >= 295.0
                && icon_button(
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
            if right_w >= 340.0 {
                let slider_w = if right_w >= 430.0 { 82.0 } else { 56.0 };
                if slim_slider(ui, &mut vol, slider_w, Color32::WHITE) {
                    actions.push(PlayerBarAction::SetVolume(vol));
                }
            }
            let (speaker, mute_tip) = if vol <= 0.01 {
                (regular::SPEAKER_X, tr(locale, Text::UnmuteTip))
            } else if vol < 0.5 {
                (regular::SPEAKER_LOW, tr(locale, Text::MuteTip))
            } else {
                (regular::SPEAKER_HIGH, tr(locale, Text::MuteTip))
            };
            if icon_button(ui, speaker, mute_tip, 16.5, DIM, false).clicked() {
                actions.push(PlayerBarAction::ToggleMute);
            }

            if props.duration > Duration::ZERO && right_w >= 425.0 {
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

    actions
}

fn active_dot(ui: &Ui, btn_rect: Rect) {
    ui.painter()
        .circle_filled(pos2(btn_rect.center().x, btn_rect.max.y - 1.5), 2.0, ACCENT);
}
