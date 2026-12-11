//! Compact Always-On-Top Mini Player view with cover art, live lyric line and transport.

use std::time::Duration;

use egui::{Align, Color32, Layout, Rect, RichText, Ui, vec2};
use egui_phosphor::{fill, regular};

use crate::api::Item;
use crate::i18n::{Locale, Text, tr};
use crate::lyrics::LyricsData;
use crate::ui::theme::{ACCENT, DIM, MUTED, TEXT, semibold_text};
use crate::ui::widgets::{
    cover_with_shadow, fmt_duration, icon_button, play_circle_button, top_seek_bar,
};

pub struct MiniPlayerProps<'a> {
    pub area_rect: Rect,
    pub current: Option<&'a Item>,
    pub playing: bool,
    pub loading: bool,
    pub liked: bool,
    pub eq_enabled: bool,
    pub position: Duration,
    pub duration: Duration,
    pub lyrics: Option<&'a LyricsData>,
    pub seek_drag: &'a mut Option<f32>,
    pub locale: Locale,
}

pub enum MiniPlayerAction {
    TogglePause,
    Prev,
    Next,
    Seek(Duration),
    ToggleLike,
    OpenEq,
    ExitMini,
}

pub fn show(ui: &mut Ui, props: MiniPlayerProps<'_>) -> Vec<MiniPlayerAction> {
    let mut actions = Vec::new();
    let locale = props.locale;

    let avail = ui.available_rect_before_wrap();
    let large_wm = avail.width() > 540.0 || avail.height() > 240.0;
    if large_wm {
        // Fallback when a tiling/maximized WM ignores InnerSize: render as a centered floating card.
        let card_size = vec2(430.0_f32.min(avail.width() - 24.0), 156.0);
        let card_rect = Rect::from_center_size(avail.center(), card_size);
        ui.allocate_rect(avail, egui::Sense::hover());
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(card_rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(0x12, 0x12, 0x15, 0xd8))
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x1a),
                    ))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        render_body(ui, card_rect, 118.0, props, &mut actions, locale);
                    });
            },
        );
    } else {
        let panel_h = avail.height();
        render_body(ui, props.area_rect, panel_h, props, &mut actions, locale);
    }

    actions
}

fn render_body(
    ui: &mut Ui,
    seek_rect: Rect,
    panel_h: f32,
    props: MiniPlayerProps<'_>,
    actions: &mut Vec<MiniPlayerAction>,
    locale: Locale,
) {
    if let Some(to) = top_seek_bar(
        ui,
        seek_rect,
        props.position,
        props.duration,
        props.loading,
        props.seek_drag,
    ) {
        actions.push(MiniPlayerAction::Seek(to));
    }

    ui.add_space(6.0);
    let art_size = (panel_h - 14.0).clamp(96.0, 116.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;

        if let Some(cur) = props.current {
            cover_with_shadow(ui, &cur.thumbnail, art_size, 10);
        } else {
            ui.allocate_exact_size(vec2(art_size, art_size), egui::Sense::hover());
        }

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            // Top row: track title + restore button
            ui.horizontal(|ui| {
                let title_w = (ui.available_width() - 36.0).max(80.0);
                ui.vertical(|ui| {
                    ui.set_max_width(title_w);
                    if let Some(cur) = props.current {
                        ui.add(
                            egui::Label::new(semibold_text(&cur.title, 15.0, Color32::WHITE))
                                .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&cur.artists)
                                    .size(12.5)
                                    .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xb8)),
                            )
                            .truncate(),
                        );
                    } else {
                        ui.label(
                            RichText::new(tr(locale, Text::NothingPlaying))
                                .size(14.0)
                                .color(MUTED),
                        );
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if icon_button(
                        ui,
                        regular::ARROWS_OUT_SIMPLE,
                        tr(locale, Text::ExitMiniPlayerTip),
                        16.5,
                        Color32::WHITE,
                        false,
                    )
                    .clicked()
                    {
                        actions.push(MiniPlayerAction::ExitMini);
                    }
                });
            });

            // Live synced lyric line OR elapsed / total timestamp
            let live_line = props.lyrics.filter(|l| l.is_synced()).and_then(|l| {
                l.active_index(props.position)
                    .map(|idx| l.lines[idx].text.as_str())
            });
            if let Some(line) = live_line
                && !line.is_empty()
            {
                ui.add(
                    egui::Label::new(
                        RichText::new(line)
                            .size(12.0)
                            .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xdc)),
                    )
                    .truncate(),
                );
            } else if props.duration > Duration::ZERO {
                let shown = props
                    .seek_drag
                    .unwrap_or_else(|| props.position.as_secs_f32());
                ui.label(
                    RichText::new(format!(
                        "{} / {}",
                        fmt_duration(shown),
                        fmt_duration(props.duration.as_secs_f32())
                    ))
                    .size(11.5)
                    .color(MUTED),
                );
            }

            ui.add_space(4.0);

            // Compact transport row
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if icon_button(
                    ui,
                    fill::SKIP_BACK,
                    tr(locale, Text::PrevTip),
                    17.5,
                    TEXT,
                    true,
                )
                .clicked()
                {
                    actions.push(MiniPlayerAction::Prev);
                }
                let play_tip = if props.playing {
                    tr(locale, Text::PauseTip)
                } else {
                    tr(locale, Text::PlayTip)
                };
                if play_circle_button(ui, props.playing, play_tip).clicked() {
                    actions.push(MiniPlayerAction::TogglePause);
                }
                if icon_button(
                    ui,
                    fill::SKIP_FORWARD,
                    tr(locale, Text::NextTip),
                    17.5,
                    TEXT,
                    true,
                )
                .clicked()
                {
                    actions.push(MiniPlayerAction::Next);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let eq_col = if props.eq_enabled { ACCENT } else { DIM };
                    if icon_button(
                        ui,
                        regular::SLIDERS_HORIZONTAL,
                        tr(locale, Text::EqBtnTip),
                        16.5,
                        eq_col,
                        false,
                    )
                    .clicked()
                    {
                        actions.push(MiniPlayerAction::OpenEq);
                    }
                    let (heart_col, heart_tip, heart_glyph) = if props.liked {
                        (ACCENT, tr(locale, Text::UnlikeTip), fill::HEART)
                    } else {
                        (DIM, tr(locale, Text::LikeTip), regular::HEART)
                    };
                    if icon_button(ui, heart_glyph, heart_tip, 16.5, heart_col, props.liked)
                        .clicked()
                    {
                        actions.push(MiniPlayerAction::ToggleLike);
                    }
                });
            });
        });
    });
}
