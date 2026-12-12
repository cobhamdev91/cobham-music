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
use crate::api::{ArtistInfo, Item, Kind, sized_thumbnail, ytimg_max};
use crate::i18n::{Locale, Text, tr};
use crate::lyrics::LyricsData;
use crate::translate::LyricsExtras;

/// User interaction emitted by a list view or row.
pub enum RowAction {
    PlayAll,
    DownloadAll,
    /// Row clicked: play a song or open an album/artist/playlist.
    Open(usize),
    OpenArtist(usize),
    PlayNext(usize),
    Enqueue(usize),
    Download(usize),
    #[allow(dead_code)]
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
/// Shows a sliding shimmer while `loading` and a floating timestamp pill on hover/drag.
pub fn top_seek_bar(
    ui: &mut Ui,
    bar_rect: Rect,
    pos: Duration,
    dur: Duration,
    loading: bool,
    drag_state: &mut Option<f32>,
) -> Option<Duration> {
    let dur_s = dur.as_secs_f32();
    let hit = Rect::from_min_max(
        pos2(bar_rect.min.x, bar_rect.min.y - 5.0),
        pos2(bar_rect.max.x, bar_rect.min.y + 9.0),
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

    let hot = resp.hovered() || resp.dragged();
    let h = if hot { 4.5 } else { 2.5 };
    let y0 = bar_rect.min.y;
    let track = Rect::from_min_max(pos2(bar_rect.min.x, y0), pos2(bar_rect.max.x, y0 + h));
    let p = ui.painter();
    p.rect_filled(
        track,
        0.0,
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x1c),
    );

    if loading {
        let t = (ui.ctx().input(|i| i.time) as f32 * 0.85) % 1.4;
        let seg_w = bar_rect.width() * 0.28;
        let x0 = (bar_rect.min.x + (t - 0.28) * bar_rect.width()).max(bar_rect.min.x);
        let x1 = (x0 + seg_w).min(bar_rect.max.x);
        if x1 > x0 {
            p.rect_filled(
                Rect::from_min_max(pos2(x0, y0), pos2(x1, y0 + h)),
                2.0,
                ACCENT,
            );
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        return None;
    }

    let shown = drag_state.unwrap_or_else(|| pos.as_secs_f32());
    let frac = if dur_s > 0.0 {
        (shown / dur_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let fill_x = bar_rect.min.x + bar_rect.width() * frac;
    if frac > 0.0 {
        p.rect_filled(
            Rect::from_min_max(track.min, pos2(fill_x, track.max.y)),
            0.0,
            ACCENT,
        );
    }
    if hot && dur_s > 0.0 {
        p.circle_filled(pos2(fill_x, y0 + h / 2.0), 6.0, Color32::WHITE);
        if let Some(ptr) = ui.ctx().pointer_latest_pos() {
            let hover_x = ptr.x.clamp(bar_rect.min.x + 26.0, bar_rect.max.x - 26.0);
            let hover_secs =
                ((ptr.x - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0) * dur_s;
            let pill = Rect::from_center_size(pos2(hover_x, y0 - 16.0), vec2(48.0, 22.0));
            let fg_painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                ui.id().with("seek_tip"),
            ));
            fg_painter.rect_filled(
                pill,
                CornerRadius::same(6),
                Color32::from_rgb(0x1e, 0x1e, 0x24),
            );
            fg_painter.rect_stroke(
                pill,
                CornerRadius::same(6),
                hairline_stroke(),
                egui::StrokeKind::Inside,
            );
            fg_painter.text(
                pill.center(),
                egui::Align2::CENTER_CENTER,
                fmt_duration(hover_secs),
                FontId::new(11.5, semibold_family()),
                TEXT,
            );
        }
    }
    seek_to
}

/// Three animated vertical equalizer bars representing active playback.
pub fn equalizer_bars(
    painter: &egui::Painter,
    rect: Rect,
    time_secs: f64,
    playing: bool,
    color: Color32,
) {
    let phases = [0.0_f64, 2.1, 4.2];
    let speeds = [6.5_f64, 8.2, 5.4];
    let bar_w = 3.0_f32;
    let gap = 2.5_f32;
    let total_w = bar_w * 3.0 + gap * 2.0;
    let x0 = rect.center().x - total_w / 2.0;
    let bottom = rect.max.y - 3.0;
    let max_h = (rect.height() - 6.0).max(6.0);

    for i in 0..3 {
        let level = if playing {
            0.28 + 0.72 * ((time_secs * speeds[i] + phases[i]).sin() * 0.5 + 0.5) as f32
        } else {
            [0.35_f32, 0.55, 0.40][i]
        };
        let h = (max_h * level).max(3.0);
        let x = x0 + (i as f32) * (bar_w + gap);
        let r = Rect::from_min_max(pos2(x, bottom - h), pos2(x + bar_w, bottom));
        painter.rect_filled(r, CornerRadius::same(1), color);
    }
}

/// Buckets physical pixel size so HiDPI artwork stays sharp without fragmenting the image cache.
fn fetch_px(logical_size: f32, ppp: f32) -> u32 {
    let px = (logical_size * ppp.max(1.0)).ceil() as u32;
    for bucket in [180, 360, 544, 800, 1088] {
        if px <= bucket {
            return bucket;
        }
    }
    1200
}

/// UV rect cropping a centered square from 16:9 or letterboxed 4:3 thumbnails.
fn square_uv(w: f32, h: f32) -> Rect {
    let ratio = if h > 0.0 { w / h } else { 1.0 };
    if ratio > 1.6 {
        let uw = 1.0 / ratio;
        Rect::from_min_max(pos2(0.5 - uw * 0.5, 0.0), pos2(0.5 + uw * 0.5, 1.0))
    } else if ratio > 1.2 {
        // 16:9 video frame inside a 4:3 thumbnail: active content is the middle 75% vertically.
        let uw = 0.75 / ratio;
        Rect::from_min_max(pos2(0.5 - uw * 0.5, 0.125), pos2(0.5 + uw * 0.5, 0.875))
    } else if ratio < 0.85 {
        let uh = ratio;
        Rect::from_min_max(pos2(0.0, 0.5 - uh * 0.5), pos2(1.0, 0.5 + uh * 0.5))
    } else {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
    }
}

/// UV rect for aspect-fill cover fitting into `target_aspect` (width / height).
pub fn fill_uv(img_w: f32, img_h: f32, target_aspect: f32) -> Rect {
    let img_aspect = if img_h > 0.0 {
        img_w / img_h
    } else {
        target_aspect
    };
    if (img_aspect - target_aspect).abs() < 0.02 {
        return Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    }
    if img_aspect > target_aspect {
        let uw = (target_aspect / img_aspect).clamp(0.05, 1.0);
        Rect::from_min_max(pos2(0.5 - uw * 0.5, 0.0), pos2(0.5 + uw * 0.5, 1.0))
    } else {
        let uh = (img_aspect / target_aspect).clamp(0.05, 1.0);
        // Bias slightly toward upper-center for artist portrait banners.
        let top = ((1.0 - uh) * 0.35).clamp(0.0, 1.0 - uh);
        Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + uh))
    }
}

/// Paints a crisp square-cropped remote cover into `rect` with HiDPI pixel sizing.
fn paint_square_artwork(ui: &Ui, rect: Rect, url: &str, radius: u8) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), SURFACE);
    if url.is_empty() {
        return;
    }
    let req_px = fetch_px(rect.width().max(rect.height()), ui.ctx().pixels_per_point());
    let sized = sized_thumbnail(url, req_px, req_px);
    if let Ok(egui::load::TexturePoll::Ready { texture }) =
        egui::Image::new(&sized).load_for_size(ui.ctx(), rect.size())
    {
        let uv = square_uv(texture.size.x, texture.size.y);
        egui::Image::from_texture(texture)
            .uv(uv)
            .corner_radius(CornerRadius::same(radius))
            .paint_at(ui, rect);
    }
    if req_px >= 544
        && let Some(max_url) = ytimg_max(url)
        && let Ok(egui::load::TexturePoll::Ready { texture }) =
            egui::Image::new(&max_url).load_for_size(ui.ctx(), rect.size())
    {
        let uv = square_uv(texture.size.x, texture.size.y);
        egui::Image::from_texture(texture)
            .uv(uv)
            .corner_radius(CornerRadius::same(radius))
            .paint_at(ui, rect);
    }
}

/// Large square album artwork with a soft multi-layer drop shadow.
pub fn cover_with_shadow(ui: &mut Ui, url: &str, size: f32, radius: u8) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let p = ui.painter();
    for (spread, alpha) in [(16.0_f32, 22_u8), (9.0, 38), (4.0, 60)] {
        let sr = rect.expand(spread).translate(vec2(0.0, spread * 0.45));
        p.rect_filled(
            sr,
            CornerRadius::same(radius.saturating_add(4)),
            Color32::from_black_alpha(alpha),
        );
    }
    paint_square_artwork(ui, rect, url, radius);
    rect
}

/// Spotify-style wide artist banner with dark bottom gradient and overlaid name & stats.
pub fn artist_banner_overlay(ui: &mut Ui, art: &ArtistInfo, width: f32, locale: Locale) {
    let height = (width / 2.2).clamp(115.0, 220.0).round();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), SURFACE);
    if !art.banner.is_empty() {
        let ppp = ui.ctx().pixels_per_point().max(1.0);
        let req_w = (width * ppp).round().clamp(720.0, 1440.0) as u32;
        let req_h = (height * ppp).round().clamp(320.0, 640.0) as u32;
        let sized = sized_thumbnail(&art.banner, req_w, req_h);
        if let Ok(egui::load::TexturePoll::Ready { texture }) =
            egui::Image::new(&sized).load_for_size(ui.ctx(), rect.size())
        {
            let uv = fill_uv(texture.size.x, texture.size.y, width / height.max(1.0));
            egui::Image::from_texture(texture)
                .uv(uv)
                .corner_radius(CornerRadius::same(10))
                .paint_at(ui, rect);
        }
    }

    // Bottom gradient scrim so white text stays crisp over any photo.
    let scrim_h = height * 0.58;
    let mut mesh = egui::epaint::Mesh::default();
    let v = |x, y, color| egui::epaint::Vertex {
        pos: pos2(x, y),
        uv: egui::epaint::WHITE_UV,
        color,
    };
    let y_top = rect.max.y - scrim_h;
    mesh.vertices
        .push(v(rect.min.x, y_top, Color32::TRANSPARENT));
    mesh.vertices
        .push(v(rect.max.x, y_top, Color32::TRANSPARENT));
    mesh.vertices
        .push(v(rect.min.x, rect.max.y, Color32::from_black_alpha(215)));
    mesh.vertices
        .push(v(rect.max.x, rect.max.y, Color32::from_black_alpha(215)));
    mesh.indices.extend_from_slice(&[0, 1, 2, 1, 3, 2]);
    ui.painter().add(egui::Shape::mesh(mesh));

    let text_rect = Rect::from_min_max(
        pos2(rect.min.x + 12.0, rect.max.y - 54.0),
        pos2(rect.max.x - 12.0, rect.max.y - 8.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(text_rect)
            .layout(Layout::bottom_up(Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let meta = match (art.monthly_audience.is_empty(), art.subscribers.is_empty()) {
                (false, false) => format!(
                    "{} · {} {}",
                    art.monthly_audience,
                    art.subscribers,
                    tr(locale, Text::SubscribersLabel)
                ),
                (false, true) => art.monthly_audience.clone(),
                (true, false) => {
                    format!("{} {}", art.subscribers, tr(locale, Text::SubscribersLabel))
                }
                (true, true) => String::new(),
            };
            if !meta.is_empty() {
                ui.add(
                    egui::Label::new(
                        RichText::new(meta)
                            .size(12.0)
                            .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xcc)),
                    )
                    .truncate()
                    .selectable(false),
                );
            }
            ui.add(
                egui::Label::new(bold_text(&art.name, 16.0, Color32::WHITE))
                    .truncate()
                    .selectable(false),
            );
        },
    );
}

/// Interactive synced/plain lyrics scroller shared by the right panel and fullscreen player.
/// Renders optional romanization pills and translated lines beneath each lyric line.
/// Clicking a synced line returns its timestamp so the caller can seek to it.
#[allow(clippy::too_many_arguments)]
pub fn synced_lyrics_view(
    ui: &mut Ui,
    id_salt: &str,
    lyrics: &LyricsData,
    extras: Option<&LyricsExtras>,
    show_trans: bool,
    show_roman: bool,
    pos: Duration,
    offset_ms: i32,
    large: bool,
    last_active: &mut Option<usize>,
) -> Option<Duration> {
    let mut seek_to = None;
    let active = lyrics.active_index_with_offset(pos, offset_ms);
    let active_changed = active.is_some() && active != *last_active;
    if active.is_some() {
        *last_active = active;
    }

    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .auto_shrink(false)
        .show(ui, |ui| {
            if large {
                ui.add_space(28.0);
            }
            if lyrics.is_synced() {
                let base_size = if large { 22.0 } else { 15.0 };
                let active_size = if large { 25.5 } else { 16.5 };
                let trans_size = if large { 15.5 } else { 12.5 };
                let roman_size = if large { 13.0 } else { 11.0 };
                let line_gap = if large { 18.0 } else { 10.0 };
                let progress = active
                    .map(|idx| lyrics.active_line_progress_with_offset(idx, pos, offset_ms))
                    .unwrap_or(0.0);

                for (i, line) in lyrics.lines.iter().enumerate() {
                    let is_active = Some(i) == active;
                    let is_past = active.is_some_and(|a| i < a);
                    let col = if is_active {
                        Color32::WHITE
                    } else if is_past {
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x58)
                    } else {
                        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x80)
                    };
                    let rt = if is_active {
                        bold_text(&line.text, active_size, col)
                    } else {
                        semibold_text(&line.text, base_size, col)
                    };
                    let resp = ui.add(
                        egui::Label::new(rt)
                            .wrap()
                            .sense(Sense::click())
                            .selectable(false),
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        seek_to = Some(line.time);
                    }

                    if is_active {
                        let bar_w = resp.rect.width().min(180.0) * progress.max(0.06);
                        let y = resp.rect.max.y + 3.0;
                        ui.painter().rect_filled(
                            Rect::from_min_max(
                                pos2(resp.rect.min.x, y),
                                pos2(resp.rect.min.x + bar_w, y + 2.5),
                            ),
                            1.0,
                            Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xb0),
                        );
                        if active_changed {
                            resp.scroll_to_me(Some(Align::Center));
                        }
                    }

                    let roman_txt = show_roman
                        .then(|| {
                            extras
                                .and_then(|e| e.roman.get(i))
                                .and_then(|o| o.as_deref())
                        })
                        .flatten();
                    if let Some(r) = roman_txt {
                        ui.add_space(if is_active { 6.0 } else { 3.0 });
                        let pill_bg = Color32::from_rgba_unmultiplied(
                            0xff,
                            0xff,
                            0xff,
                            if is_active { 0x1a } else { 0x0e },
                        );
                        let pill_fg = Color32::from_rgba_unmultiplied(
                            0xff,
                            0xff,
                            0xff,
                            if is_active { 0xd0 } else { 0x88 },
                        );
                        egui::Frame::new()
                            .fill(pill_bg)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(semibold_text(r, roman_size, pill_fg))
                                        .wrap()
                                        .selectable(false),
                                );
                            });
                    }

                    let trans_txt = show_trans
                        .then(|| {
                            extras
                                .and_then(|e| e.trans.get(i))
                                .and_then(|o| o.as_deref())
                        })
                        .flatten();
                    if let Some(t) = trans_txt {
                        ui.add_space(if is_active && roman_txt.is_none() {
                            6.0
                        } else {
                            3.0
                        });
                        let t_col = Color32::from_rgba_unmultiplied(
                            0xff,
                            0xff,
                            0xff,
                            if is_active { 0xc8 } else { 0x7a },
                        );
                        ui.add(
                            egui::Label::new(RichText::new(t).size(trans_size).color(t_col))
                                .wrap()
                                .selectable(false),
                        );
                    }
                    ui.add_space(line_gap);
                }
            } else {
                let sz = if large { 20.0 } else { 15.0 };
                let trans_sz = if large { 15.0 } else { 12.5 };
                let roman_sz = if large { 12.5 } else { 11.0 };
                let plain_lines: Vec<&str> = lyrics
                    .plain
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect();
                for (i, line) in plain_lines.iter().enumerate() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(*line)
                                .family(semibold_family())
                                .size(sz)
                                .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xdc)),
                        )
                        .wrap()
                        .selectable(true),
                    );
                    if show_roman
                        && let Some(r) = extras
                            .and_then(|e| e.roman.get(i))
                            .and_then(|o| o.as_deref())
                    {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(semibold_text(
                                r,
                                roman_sz,
                                Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x90),
                            ))
                            .wrap(),
                        );
                    }
                    if show_trans
                        && let Some(t) = extras
                            .and_then(|e| e.trans.get(i))
                            .and_then(|o| o.as_deref())
                    {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(t)
                                    .size(trans_sz)
                                    .color(Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0xa8)),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(if large { 10.0 } else { 6.0 });
                }
            }
            if !lyrics.source.is_empty() {
                ui.add_space(18.0);
                ui.label(RichText::new(&lyrics.source).size(12.0).color(MUTED));
            }
            if large {
                ui.add_space(80.0);
            }
        });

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
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_square_artwork(ui, rect, url, radius);
    rect
}

/// Shared list header + loading/error/empty states + virtualized item list.
pub fn list_page(ui: &mut Ui, props: ListProps<'_>) -> Option<RowAction> {
    let mut action = None;
    let playable = props.items.iter().any(Item::playable);
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(bold_text(props.title, 22.0, TEXT)).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if playable {
                if pill_button(ui, tr(props.locale, Text::PlayAll), Some(fill::PLAY), true)
                    .clicked()
                {
                    action = Some(RowAction::PlayAll);
                }
                ui.add_space(6.0);
                if pill_button(
                    ui,
                    tr(props.locale, Text::DownloadAllBtn),
                    Some(regular::DOWNLOAD_SIMPLE),
                    false,
                )
                .clicked()
                {
                    action = Some(RowAction::DownloadAll);
                }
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
                            regular::DOWNLOAD_SIMPLE,
                            tr(locale, Text::DownloadTip),
                            16.0,
                            DIM,
                            false,
                        )
                        .clicked()
                        {
                            action = Some(RowAction::Download(index));
                        }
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
                        if !it.artist_id.is_empty()
                            && icon_button(
                                ui,
                                regular::USER,
                                tr(locale, Text::GoToArtistTip),
                                15.5,
                                DIM,
                                false,
                            )
                            .clicked()
                        {
                            action = Some(RowAction::OpenArtist(index));
                        }
                    } else {
                        ui.add_space(102.0);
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
