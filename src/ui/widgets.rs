//! Small reusable widgets.

use egui::{Align, Color32, CornerRadius, Layout, Response, RichText, Sense, Ui, UiBuilder, vec2};

use super::theme::{ACCENT, ACTIVE, DIM, HOVER, SURFACE, TEXT};
use crate::api::{Item, Kind};

pub enum RowAction {
    PlayAll,
    /// Row clicked: play a song or open an album/artist/playlist.
    Open(usize),
    PlayNext(usize),
    Enqueue(usize),
    Remove(usize),
}

pub fn fmt_duration(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn icon_button(ui: &mut Ui, icon: &str, tip: &str, size: f32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(icon).size(size))
            .frame(false)
            .min_size(vec2(36.0, 36.0)),
    )
    .on_hover_text(tip)
}

pub fn play_button(ui: &mut Ui, icon: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    let fill = if resp.hovered() { Color32::WHITE } else { TEXT };
    ui.painter().circle_filled(rect.center(), 20.0, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(20.0),
        Color32::BLACK,
    );
    resp
}

pub fn pill_button(ui: &mut Ui, text: &str, primary: bool) -> Response {
    let (fill, fg) = if primary {
        (ACCENT, Color32::WHITE)
    } else {
        (SURFACE, TEXT)
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg))
            .fill(fill)
            .corner_radius(CornerRadius::same(16))
            .min_size(vec2(0.0, 32.0)),
    )
}

pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let (fill, fg) = if selected {
        (TEXT, Color32::BLACK)
    } else {
        (SURFACE, TEXT)
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg).size(13.5))
            .fill(fill)
            .corner_radius(CornerRadius::same(8))
            .min_size(vec2(0.0, 30.0)),
    )
}

pub fn nav_item(ui: &mut Ui, icon: &str, text: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let bg = if active {
        ACTIVE
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
    let font = egui::FontId::proportional(15.0);
    ui.painter().text(
        rect.left_center() + vec2(14.0, 0.0),
        egui::Align2::LEFT_CENTER,
        icon,
        font.clone(),
        TEXT,
    );
    let text = if active {
        RichText::new(text).strong()
    } else {
        RichText::new(text)
    };
    let galley = egui::WidgetText::from(text.size(15.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width() - 52.0,
        egui::TextStyle::Body,
    );
    ui.painter().galley(
        rect.left_center() + vec2(46.0, -galley.size().y / 2.0),
        galley,
        TEXT,
    );
    resp
}

/// Square (or round, for artists) artwork with a placeholder while loading.
pub fn thumb(ui: &mut Ui, url: &str, size: f32, round: bool) {
    let radius = if round { (size / 2.0) as u8 } else { 4 };
    if url.is_empty() {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), SURFACE);
        return;
    }
    ui.add(
        egui::Image::new(url)
            .fit_to_exact_size(vec2(size, size))
            .maintain_aspect_ratio(false)
            .corner_radius(CornerRadius::same(radius))
            .show_loading_spinner(false)
            .bg_fill(SURFACE),
    );
}

const ROW_H: f32 = 58.0;

/// A virtualized list of items: only visible rows are laid out.
/// `is_current(index, item)` highlights the playing song.
pub fn item_list(
    ui: &mut Ui,
    items: &[Item],
    is_current: impl Fn(usize, &Item) -> bool,
    queue_mode: bool,
) -> Option<RowAction> {
    let mut action = None;
    egui::ScrollArea::vertical().auto_shrink(false).show_rows(
        ui,
        ROW_H,
        items.len(),
        |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in range {
                if let Some(a) = item_row(ui, i, &items[i], is_current(i, &items[i]), queue_mode) {
                    action = Some(a);
                }
            }
        },
    );
    action
}

fn item_row(
    ui: &mut Ui,
    index: usize,
    it: &Item,
    current: bool,
    queue_mode: bool,
) -> Option<RowAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let bg = if current && queue_mode {
        ACTIVE
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);

    let mut action = resp.clicked().then_some(RowAction::Open(index));
    let inner = rect.shrink2(vec2(8.0, 6.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if queue_mode {
                ui.add_sized(
                    [22.0, 20.0],
                    egui::Label::new(RichText::new((index + 1).to_string()).color(DIM).size(12.5)),
                );
            }
            thumb(ui, &it.thumbnail, 44.0, it.kind == Kind::Artist);

            // Right-side controls are laid out first (right to left) so the text
            // in the middle gets whatever width is left and truncates.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if queue_mode {
                    if small_icon(ui, "✕", "Remove from queue").clicked() {
                        action = Some(RowAction::Remove(index));
                    }
                } else if it.playable() {
                    if small_icon(ui, "➕", "Add to queue").clicked() {
                        action = Some(RowAction::Enqueue(index));
                    }
                    if small_icon(ui, "⤵", "Play next").clicked() {
                        action = Some(RowAction::PlayNext(index));
                    }
                } else {
                    ui.label(RichText::new("›").size(22.0).color(DIM));
                }
                if !it.duration.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(&it.duration).color(DIM).size(13.0));
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(3.0);
                    let title_color = if current { ACCENT } else { TEXT };
                    ui.add(
                        egui::Label::new(
                            RichText::new(&it.title)
                                .strong()
                                .size(15.0)
                                .color(title_color),
                        )
                        .truncate()
                        .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(second_line(it)).color(DIM).size(13.0))
                            .truncate()
                            .selectable(false),
                    );
                });
            });
        },
    );
    action
}

fn second_line(it: &Item) -> String {
    match it.kind {
        Kind::Song | Kind::Video => {
            let mut s = it.artists.clone();
            if !it.album.is_empty() && it.album != it.title {
                s.push_str(" • ");
                s.push_str(&it.album);
            }
            s
        }
        _ => it.subtitle.clone(),
    }
}

fn small_icon(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(icon).size(15.0).color(DIM))
            .frame(false)
            .min_size(vec2(30.0, 30.0)),
    )
    .on_hover_text(tip)
}
