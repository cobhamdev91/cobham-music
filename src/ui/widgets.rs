//! Pure presentational widgets: props in, actions out, no player or API access.

use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Response, RichText, Sense, Stroke, Ui, UiBuilder,
    vec2,
};
use egui_phosphor::{fill, regular};

use super::theme::{
    ACCENT, ACTIVE, CARD, CARD_RADIUS, DIM, ERROR, HOVER, MUTED, ROW_RADIUS, SURFACE, TEXT,
    border_stroke, icon_fill_family,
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
    ui.add(
        egui::Button::new(icon_text(glyph, size, color, filled))
            .frame(false)
            .min_size(vec2(32.0, 32.0)),
    )
    .on_hover_text(tip)
}

pub fn play_circle_button(ui: &mut Ui, playing: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    let bg = if resp.hovered() { Color32::WHITE } else { TEXT };
    ui.painter().circle_filled(rect.center(), 19.0, bg);
    let glyph = if playing { fill::PAUSE } else { fill::PLAY };
    ui.painter().text(
        rect.center() + vec2(if playing { 0.0 } else { 1.0 }, 0.0),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::new(18.0, icon_fill_family()),
        Color32::BLACK,
    );
    resp.on_hover_text(tip)
}

pub fn pill_button(ui: &mut Ui, label: &str, icon: Option<&str>, primary: bool) -> Response {
    let (fill_col, fg) = if primary {
        (ACCENT, Color32::WHITE)
    } else {
        (SURFACE, TEXT)
    };
    let text = match icon {
        Some(ic) => format!("{ic}  {label}"),
        None => label.to_owned(),
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg).strong().size(13.5))
            .fill(fill_col)
            .stroke(if primary {
                Stroke::NONE
            } else {
                border_stroke()
            })
            .corner_radius(CornerRadius::same(18))
            .min_size(vec2(0.0, 34.0)),
    )
}

pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let (fill_col, fg, stroke) = if selected {
        (TEXT, Color32::BLACK, Stroke::NONE)
    } else {
        (CARD, DIM, border_stroke())
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(fg).size(13.0))
            .fill(fill_col)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(16))
            .min_size(vec2(0.0, 30.0)),
    )
}

pub fn nav_item(ui: &mut Ui, glyph: &str, text: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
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
        FontId::new(18.0, icon_fill_family())
    } else {
        FontId::proportional(18.0)
    };
    ui.painter().text(
        rect.left_center() + vec2(14.0, 0.0),
        egui::Align2::LEFT_CENTER,
        glyph,
        ic_font,
        fg,
    );
    let label = if active {
        RichText::new(text).strong().color(TEXT)
    } else {
        RichText::new(text).color(fg)
    };
    let galley = egui::WidgetText::from(label.size(14.5)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width() - 52.0,
        egui::TextStyle::Body,
    );
    ui.painter().galley(
        rect.left_center() + vec2(44.0, -galley.size().y / 2.0),
        galley,
        fg,
    );
    resp
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(border_stroke())
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(egui::Margin::same(14))
}

/// Square (or round, for artists) artwork with a placeholder while loading.
pub fn thumb(ui: &mut Ui, url: &str, size: f32, round: bool) {
    let radius = if round {
        (size / 2.0).min(255.0) as u8
    } else {
        6
    };
    if url.is_empty() {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(radius), SURFACE);
        return;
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
    );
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
        ui.add(egui::Label::new(RichText::new(props.title).heading().strong()).truncate());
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
        ui.centered_and_justified(|ui| ui.add(egui::Spinner::new().size(30.0)));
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

const ROW_H: f32 = 58.0;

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

/// Single track/item row shared by virtualized lists and Home song shelves.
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
    let inner = rect.shrink2(vec2(10.0, 6.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            // Track index or waveform indicator for currently playing song.
            let slot_w = 22.0;
            if current {
                ui.add_sized(
                    [slot_w, 20.0],
                    egui::Label::new(icon_text(regular::WAVEFORM, 16.0, ACCENT, false))
                        .selectable(false),
                );
            } else {
                ui.add_sized(
                    [slot_w, 20.0],
                    egui::Label::new(
                        RichText::new((index + 1).to_string())
                            .color(MUTED)
                            .size(12.5),
                    )
                    .selectable(false),
                );
            }

            thumb(ui, &it.thumbnail, 44.0, it.kind == Kind::Artist);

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
                    ui.label(icon_text(regular::CARET_RIGHT, 16.0, DIM, false));
                }
                if !it.duration.is_empty() {
                    ui.add_space(8.0);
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
                                .size(14.5)
                                .color(title_color),
                        )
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

/// Square album/playlist/video card used in Home and Explore horizontal carousels.
pub fn media_card(ui: &mut Ui, it: &Item, active: bool) -> Response {
    let card_w = 156.0;
    let card_h = 216.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
    let hovered = resp.hovered();
    let bg = if active {
        ACTIVE
    } else if hovered {
        HOVER
    } else {
        CARD
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(CARD_RADIUS), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(CARD_RADIUS),
        border_stroke(),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(10.0);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            let art_size = inner.width();
            thumb(ui, &it.thumbnail, art_size, it.kind == Kind::Artist);
            ui.add_space(6.0);
            let title_col = if active { ACCENT } else { TEXT };
            ui.add(
                egui::Label::new(
                    RichText::new(&it.title)
                        .strong()
                        .size(13.5)
                        .color(title_col),
                )
                .truncate()
                .selectable(false),
            );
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
