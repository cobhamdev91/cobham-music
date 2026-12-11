//! Pure presentational widgets: props in, actions out, no player or API access.

use std::time::Duration;

use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Rect, Response, RichText, Sense, Stroke, Ui,
    UiBuilder, pos2, vec2,
};
use egui_phosphor::{fill, regular};

use super::theme::{
    ACCENT, ACTIVE, CARD, CARD_RADIUS, DIM, ERROR, HOVER, MUTED, ROW_RADIUS, SURFACE, TEXT,
    bold_text, hairline_stroke, icon_fill_family, semibold_family, semibold_text,
};
use crate::api::{Item, Kind, sized_thumbnail};
use crate::i18n::{Locale, Text, tr};

/// User interaction emitted by a list view or row.
pub enum RowAction {
    PlayAll,
    /// Row clicked: play a song or open an album/artist/playlist.
    Open(usize),
    PlayNext(usize),
    Enqueue(usize),
    Remove(usize),
}

/// Props needed to render a reusable list page.
pub struct ListProps<'a> {
    pub title: &'a str,
    pub items: &'a [Item],
    pub loading: bool,
    pub error: Option<&'a str>,
    pub current_video_id: Option<&'a str>,
    pub locale: Locale,
}

pub fn fmt_duration(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn icon_text(glyph: &str, size: f32, color: Color32, filled: bool) -> RichText {
    let rt = RichText::new(glyph).size(size).color(color);
    if filled {
        rt.family(icon_fill_family())
    } else {
        rt
    }
}

pub fn icon_button(
    ui: &mut Ui,
    glyph: &str,
    tip: &str,
    size: f32,
    color: Color32,
    filled: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    if resp.hovered() {
        ui.painter().circle_filled(
            rect.center(),
            15.0,
            Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x12),
        );
    }
    let col = if resp.hovered() && color == DIM {
        TEXT
    } else {
        color
    };
    let font = if filled {
        FontId::new(size, icon_fill_family())
    } else {
        FontId::proportional(size)
    };
    ui.painter()
        .text(rect.center(), egui::Align2::CENTER_CENTER, glyph, font, col);
    resp.on_hover_text(tip)
}

pub fn play_circle_button(ui: &mut Ui, playing: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let radius = if resp.hovered() { 19.5 } else { 18.5 };
    ui.painter()
        .circle_filled(rect.center(), radius, Color32::WHITE);
    let glyph = if playing { fill::PAUSE } else { fill::PLAY };
    ui.painter().text(
        rect.center() + vec2(if playing { 0.0 } else { 1.0 }, 0.0),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::new(17.0, icon_fill_family()),
        Color32::BLACK,
    );
    resp.on_hover_text(tip)
}

pub fn pill_button(ui: &mut Ui, label: &str, icon: Option<&str>, primary: bool) -> Response {
    let (fill_col, fg) = if primary {
        (Color32::WHITE, Color32::BLACK)
    } else {
        (SURFACE, TEXT)
    };
    let text = match icon {
        Some(ic) => format!("{ic}  {label}"),
        None => label.to_owned(),
    };
    ui.add(
        egui::Button::new(semibold_text(text, 13.0, fg))
            .fill(fill_col)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(16))
            .min_size(vec2(0.0, 32.0)),
    )
}

/// Translucent glass filter chip (matches YouTube Music / ytm-rs mood pills).
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let (fill_col, fg) = if selected {
        (Color32::WHITE, Color32::BLACK)
    } else {
        (
            Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x14),
            TEXT,
        )
    };
    ui.add(
        egui::Button::new(semibold_text(text, 12.5, fg))
            .fill(fill_col)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(8))
            .min_size(vec2(0.0, 30.0)),
    )
}

/// Custom razor-thin slider for volume (no boxy border).
pub fn slim_slider(ui: &mut Ui, value: &mut f32, width: f32, fill_color: Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 20.0), Sense::click_and_drag());
    let mut changed = false;
    if (resp.dragged() || resp.clicked())
        && let Some(ptr) = resp.interact_pointer_pos()
    {
        let next = ((ptr.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        if (next - *value).abs() > 0.002 {
            *value = next;
            changed = true;
        }
    }
    let active = resp.hovered() || resp.dragged();
    let track_h = if active { 4.0 } else { 3.0 };
    let cy = rect.center().y;
    let track = Rect::from_min_max(
        pos2(rect.min.x, cy - track_h / 2.0),
        pos2(rect.max.x, cy + track_h / 2.0),
    );
    let filled_x = rect.min.x + rect.width() * value.clamp(0.0, 1.0);
    let filled = Rect::from_min_max(track.min, pos2(filled_x, track.max.y));

    let p = ui.painter();
    p.rect_filled(
        track,
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x26),
    );
    p.rect_filled(filled, CornerRadius::same(2), fill_color);
    let dot_r = if active { 5.5 } else { 4.0 };
    p.circle_filled(pos2(filled_x, cy), dot_r, Color32::WHITE);
    changed
}

/// Full-width razor-thin seek bar painted along the top edge of the player bar.
pub fn top_seek_bar(
    ui: &mut Ui,
    bar_rect: Rect,
    pos: Duration,
    dur: Duration,
    drag_state: &mut Option<f32>,
) -> Option<Duration> {
    let dur_s = dur.as_secs_f32();
    let hit = Rect::from_min_max(
        pos2(bar_rect.min.x, bar_rect.min.y - 4.0),
        pos2(bar_rect.max.x, bar_rect.min.y + 8.0),
    );
    let sense = if dur_s > 0.0 {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(hit, ui.id().with("top_seek"), sense);
    let mut seek_to = None;

    if dur_s > 0.0 {
        if resp.dragged()
            && let Some(ptr) = resp.interact_pointer_pos()
        {
            let frac = ((ptr.x - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
            *drag_state = Some(frac * dur_s);
        } else if resp.drag_stopped() {
            if let Some(secs) = drag_state.take() {
                seek_to = Some(Duration::from_secs_f32(secs));
            }
        } else if resp.clicked()
            && let Some(ptr) = resp.interact_pointer_pos()
        {
            let frac = ((ptr.x - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
            *drag_state = None;
            seek_to = Some(Duration::from_secs_f32(frac * dur_s));
        }
    }

    let shown = drag_state.unwrap_or_else(|| pos.as_secs_f32());
    let frac = if dur_s > 0.0 {
        (shown / dur_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let hot = resp.hovered() || resp.dragged();
    let h = if hot { 4.5 } else { 2.5 };
    let y0 = bar_rect.min.y;
    let track = Rect::from_min_max(pos2(bar_rect.min.x, y0), pos2(bar_rect.max.x, y0 + h));
    let fill_x = bar_rect.min.x + bar_rect.width() * frac;
    let filled = Rect::from_min_max(track.min, pos2(fill_x, track.max.y));

    let p = ui.painter();
    p.rect_filled(
        track,
        0.0,
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x1c),
    );
    if frac > 0.0 {
        p.rect_filled(filled, 0.0, ACCENT);
    }
    if hot && dur_s > 0.0 {
        p.circle_filled(pos2(fill_x, y0 + h / 2.0), 6.0, Color32::WHITE);
    }
    seek_to
}

pub fn nav_item(ui: &mut Ui, glyph: &str, text: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let bg = if active {
        ACTIVE
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(ROW_RADIUS), bg);
    let fg = if active { TEXT } else { DIM };
    let ic_font = if active {
        FontId::new(17.5, icon_fill_family())
    } else {
        FontId::proportional(17.5)
    };
    ui.painter().text(
        rect.left_center() + vec2(14.0, 0.0),
        egui::Align2::LEFT_CENTER,
        glyph,
        ic_font,
        fg,
    );
    let label = if active {
        semibold_text(text, 14.0, TEXT)
    } else {
        RichText::new(text).size(14.0).color(fg)
    };
    let galley = egui::WidgetText::from(label).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width() - 50.0,
        egui::TextStyle::Body,
    );
    ui.painter().galley(
        rect.left_center() + vec2(42.0, -galley.size().y / 2.0),
        galley,
        fg,
    );
    resp
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(hairline_stroke())
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(egui::Margin::same(14))
}

/// Square (or round, for artists) artwork with a placeholder while loading.
pub fn thumb(ui: &mut Ui, url: &str, size: f32, round: bool) -> Rect {
    let radius = if round {
        (size / 2.0).min(255.0) as u8
    } else if size >= 120.0 {
        8
    } else {
        5
    };
    if url.is_empty() {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), SURFACE);
        return rect;
    }
    let req_px = if size >= 120.0 { 544 } else { 180 };
    let sized = sized_thumbnail(url, req_px, req_px);
    ui.add(
        egui::Image::new(sized)
            .fit_to_exact_size(vec2(size, size))
            .maintain_aspect_ratio(false)
            .corner_radius(CornerRadius::same(radius))
            .show_loading_spinner(false)
            .bg_fill(SURFACE),
    )
    .rect
}

/// Wide banner artwork used inside the "About the artist" card (2.4:1 aspect).
pub fn banner_image(ui: &mut Ui, url: &str, width: f32) {
    let height = (width / 2.4).round();
    if url.is_empty() {
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), SURFACE);
        return;
    }
    let sized = sized_thumbnail(url, 600, 250);
    ui.add(
        egui::Image::new(sized)
            .fit_to_exact_size(vec2(width, height))
            .maintain_aspect_ratio(false)
            .corner_radius(CornerRadius::same(8))
            .show_loading_spinner(false)
            .bg_fill(SURFACE),
    );
}

/// Shared list header + loading/error/empty states + virtualized item list.
pub fn list_page(ui: &mut Ui, props: ListProps<'_>) -> Option<RowAction> {
    let mut action = None;
    let playable = props.items.iter().any(Item::playable);
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(bold_text(props.title, 22.0, TEXT)).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if playable
                && pill_button(ui, tr(props.locale, Text::PlayAll), Some(fill::PLAY), true)
                    .clicked()
            {
                action = Some(RowAction::PlayAll);
            }
        });
    });
    ui.add_space(10.0);
    if props.loading {
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(28.0)));
        return None;
    }
    if let Some(e) = props.error {
        ui.colored_label(ERROR, e);
        return None;
    }
    if props.items.is_empty() {
        ui.label(RichText::new(tr(props.locale, Text::NothingHere)).color(DIM));
        return None;
    }
    let cur = props.current_video_id;
    item_list(
        ui,
        props.items,
        |_, it| it.playable() && Some(it.video_id.as_str()) == cur,
        false,
        props.locale,
    )
    .or(action)
}

const ROW_H: f32 = 56.0;

/// Virtualized list of items: only visible rows are laid out.
pub fn item_list(
    ui: &mut Ui,
    items: &[Item],
    is_current: impl Fn(usize, &Item) -> bool,
    queue_mode: bool,
    locale: Locale,
) -> Option<RowAction> {
    let mut action = None;
    egui::ScrollArea::vertical().auto_shrink(false).show_rows(
        ui,
        ROW_H,
        items.len(),
        |ui, range| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for i in range {
                if let Some(a) = item_row(
                    ui,
                    i,
                    &items[i],
                    is_current(i, &items[i]),
                    queue_mode,
                    locale,
                ) {
                    action = Some(a);
                }
            }
        },
    );
    action
}

/// Compact cell for the multi-column Quick Picks grid on Home / Explore.
pub fn quick_pick_cell(
    ui: &mut Ui,
    index: usize,
    width: f32,
    it: &Item,
    current: bool,
    locale: Locale,
) -> Option<RowAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 54.0), Sense::click());
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    let bg = if current {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(ROW_RADIUS), bg);

    let mut action = resp.clicked().then_some(RowAction::Open(index));
    let inner = rect.shrink2(vec2(6.0, 4.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let art_rect = thumb(ui, &it.thumbnail, 44.0, false);
            if current || hovered {
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(5),
                    Color32::from_black_alpha(135),
                );
                let (glyph, col, filled) = if current {
                    (regular::WAVEFORM, ACCENT, false)
                } else {
                    (fill::PLAY, Color32::WHITE, true)
                };
                let font = if filled {
                    FontId::new(16.0, icon_fill_family())
                } else {
                    FontId::proportional(17.0)
                };
                ui.painter().text(
                    art_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    font,
                    col,
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if hovered && it.playable() {
                    if icon_button(
                        ui,
                        regular::PLUS,
                        tr(locale, Text::EnqueueTip),
                        15.0,
                        DIM,
                        false,
                    )
                    .clicked()
                    {
                        action = Some(RowAction::Enqueue(index));
                    }
                    if icon_button(
                        ui,
                        regular::LIST_PLUS,
                        tr(locale, Text::PlayNextTip),
                        15.0,
                        DIM,
                        false,
                    )
                    .clicked()
                    {
                        action = Some(RowAction::PlayNext(index));
                    }
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(4.0);
                    let title_col = if current { ACCENT } else { TEXT };
                    ui.add(
                        egui::Label::new(semibold_text(&it.title, 13.5, title_col))
                            .truncate()
                            .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(second_line(it)).color(DIM).size(12.0))
                            .truncate()
                            .selectable(false),
                    );
                });
            });
        },
    );
    action
}

/// Single track/item row shared by Search, Library, Album/Playlist and Queue lists.
pub fn item_row(
    ui: &mut Ui,
    index: usize,
    it: &Item,
    current: bool,
    queue_mode: bool,
    locale: Locale,
) -> Option<RowAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
    let bg = if current {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(ROW_RADIUS), bg);

    let mut action = resp.clicked().then_some(RowAction::Open(index));
    let inner = rect.shrink2(vec2(10.0, 5.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let art_rect = thumb(ui, &it.thumbnail, 44.0, it.kind == Kind::Artist);
            if it.playable() && (current || hovered) {
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(5),
                    Color32::from_black_alpha(135),
                );
                let (glyph, col, filled) = if current {
                    (regular::WAVEFORM, ACCENT, false)
                } else {
                    (fill::PLAY, Color32::WHITE, true)
                };
                let font = if filled {
                    FontId::new(16.0, icon_fill_family())
                } else {
                    FontId::proportional(17.0)
                };
                ui.painter().text(
                    art_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    font,
                    col,
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if queue_mode {
                    if hovered
                        && icon_button(
                            ui,
                            regular::X,
                            tr(locale, Text::RemoveTip),
                            15.0,
                            DIM,
                            false,
                        )
                        .clicked()
                    {
                        action = Some(RowAction::Remove(index));
                    }
                } else if it.playable() {
                    if hovered {
                        if icon_button(
                            ui,
                            regular::PLUS,
                            tr(locale, Text::EnqueueTip),
                            16.0,
                            DIM,
                            false,
                        )
                        .clicked()
                        {
                            action = Some(RowAction::Enqueue(index));
                        }
                        if icon_button(
                            ui,
                            regular::LIST_PLUS,
                            tr(locale, Text::PlayNextTip),
                            16.0,
                            DIM,
                            false,
                        )
                        .clicked()
                        {
                            action = Some(RowAction::PlayNext(index));
                        }
                    } else {
                        ui.add_space(68.0);
                    }
                } else {
                    ui.label(icon_text(regular::CARET_RIGHT, 16.0, MUTED, false));
                }
                if !it.duration.is_empty() {
                    ui.add_space(8.0);
                    ui.label(RichText::new(&it.duration).color(DIM).size(12.5));
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(4.0);
                    let title_color = if current { ACCENT } else { TEXT };
                    ui.add(
                        egui::Label::new(semibold_text(&it.title, 14.0, title_color))
                            .truncate()
                            .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(second_line(it)).color(DIM).size(12.5))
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

/// Borderless album/playlist/artist card used in Home and Explore carousels.
pub fn media_card(ui: &mut Ui, it: &Item, active: bool) -> Response {
    let art_size = 156.0;
    let card_h = art_size + 52.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(art_size, card_h), Sense::click());
    let hovered = resp.hovered();

    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            let art_rect = thumb(ui, &it.thumbnail, art_size, it.kind == Kind::Artist);
            if hovered {
                let rad = if it.kind == Kind::Artist {
                    (art_size / 2.0) as u8
                } else {
                    8
                };
                ui.painter().rect_filled(
                    art_rect,
                    CornerRadius::same(rad),
                    Color32::from_black_alpha(70),
                );
                let badge = art_rect.max - vec2(26.0, 26.0);
                ui.painter()
                    .circle_filled(badge, 18.0, Color32::from_black_alpha(200));
                ui.painter().text(
                    badge + vec2(1.0, 0.0),
                    egui::Align2::CENTER_CENTER,
                    fill::PLAY,
                    FontId::new(15.0, icon_fill_family()),
                    Color32::WHITE,
                );
            }

            ui.add_space(7.0);
            let title_col = if active { ACCENT } else { TEXT };
            let title_galley = egui::WidgetText::from(
                RichText::new(&it.title)
                    .family(semibold_family())
                    .size(13.5)
                    .color(title_col),
            )
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                art_size,
                egui::TextStyle::Body,
            );
            let t_pos = ui.cursor().min;
            ui.painter().galley(t_pos, title_galley.clone(), title_col);
            ui.advance_cursor_after_rect(Rect::from_min_size(t_pos, title_galley.size()));

            let sub = if !it.subtitle.is_empty() {
                it.subtitle.as_str()
            } else {
                it.artists.as_str()
            };
            ui.add(
                egui::Label::new(RichText::new(sub).color(DIM).size(12.0))
                    .truncate()
                    .selectable(false),
            );
        },
    );
    resp
}
