//! Real-time 6-band Equalizer modal with presets, live response curve and vertical faders.

use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2,
    vec2,
};
use egui_phosphor::regular;

use crate::eq::{BAND_COUNT, BAND_LABELS, EqPreset, EqSettings, MAX_DB, MIN_DB};
use crate::i18n::{Locale, Text, tr, tr_eq_preset};
use crate::ui::theme::{
    ACCENT, CARD, DIM, MUTED, SURFACE, TEXT, bold_text, hairline_stroke, semibold_text,
};
use crate::ui::widgets::{chip, icon_button, pill_button};

pub enum EqModalAction {
    Changed,
    Close,
}

pub fn show(ctx: &egui::Context, eq: &mut EqSettings, locale: Locale) -> Option<EqModalAction> {
    let mut action = None;
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("eq_backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let resp = ui.allocate_response(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(150));
            if resp.clicked() {
                action = Some(EqModalAction::Close);
            }
        });

    let modal_w = (screen.width() - 28.0).clamp(320.0, 500.0);
    let modal_h = (screen.height() - 28.0).clamp(360.0, 420.0);
    egui::Window::new("eq_modal")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(modal_w, modal_h))
        .order(egui::Order::Foreground)
        .frame(
            egui::Frame::new()
                .fill(Color32::from_rgb(0x16, 0x16, 0x18))
                .stroke(hairline_stroke())
                .corner_radius(CornerRadius::same(16))
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            // Header
            ui.horizontal(|ui| {
                ui.label(bold_text(tr(locale, Text::EqTitle), 18.0, TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(
                        ui,
                        regular::X,
                        tr(locale, Text::PanelCloseTip),
                        16.5,
                        DIM,
                        false,
                    )
                    .clicked()
                    {
                        action = Some(EqModalAction::Close);
                    }
                    ui.add_space(6.0);
                    if pill_button(ui, tr(locale, Text::EqReset), None, false).clicked() {
                        eq.reset();
                        action = Some(EqModalAction::Changed);
                    }
                    ui.add_space(8.0);
                    if ui
                        .checkbox(
                            &mut eq.enabled,
                            semibold_text(tr(locale, Text::EqEnable), 12.5, TEXT),
                        )
                        .changed()
                    {
                        action = Some(EqModalAction::Changed);
                    }
                });
            });

            ui.add_space(12.0);

            // Preset chips
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for preset in EqPreset::SELECTABLE {
                    let selected = eq.preset == preset;
                    if chip(ui, tr_eq_preset(locale, preset), selected).clicked() {
                        eq.apply_preset(preset);
                        action = Some(EqModalAction::Changed);
                    }
                }
                if eq.preset == EqPreset::Custom {
                    let _ = chip(ui, tr_eq_preset(locale, EqPreset::Custom), true);
                }
            });

            ui.add_space(14.0);

            // Live frequency response curve
            paint_response_graph(ui, eq);

            ui.add_space(14.0);

            // 6 vertical band faders
            let avail_w = ui.available_width();
            let col_w = avail_w / BAND_COUNT as f32;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for i in 0..BAND_COUNT {
                    ui.allocate_ui_with_layout(
                        vec2(col_w, 178.0),
                        Layout::top_down(Align::Center),
                        |ui| {
                            let val = eq.bands[i];
                            let txt = if val > 0.05 {
                                format!("+{val:.1}")
                            } else if val < -0.05 {
                                format!("{val:.1}")
                            } else {
                                "0.0".into()
                            };
                            let val_col = if eq.enabled && val.abs() > 0.05 {
                                TEXT
                            } else {
                                MUTED
                            };
                            ui.label(RichText::new(txt).size(11.0).color(val_col));
                            ui.add_space(4.0);

                            let mut band = eq.bands[i];
                            if vertical_fader(ui, &mut band, eq.enabled) {
                                eq.set_band(i, band);
                                eq.enabled = true;
                                action = Some(EqModalAction::Changed);
                            }

                            ui.add_space(6.0);
                            ui.label(semibold_text(BAND_LABELS[i], 11.5, DIM));
                        },
                    );
                }
            });
        });

    action
}

fn paint_response_graph(ui: &mut Ui, eq: &EqSettings) {
    let w = ui.available_width();
    let h = 84.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(10),
        CARD,
        hairline_stroke(),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(vec2(10.0, 10.0));
    let mid_y = inner.center().y;
    // Grid lines: +12, 0, -12 dB
    for y in [inner.min.y, mid_y, inner.max.y] {
        p.line_segment(
            [pos2(inner.min.x, y), pos2(inner.max.x, y)],
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x12),
            ),
        );
    }
    p.text(
        pos2(inner.min.x + 2.0, inner.min.y + 1.0),
        egui::Align2::LEFT_TOP,
        "+12 dB",
        FontId::proportional(9.5),
        MUTED,
    );
    p.text(
        pos2(inner.min.x + 2.0, inner.max.y - 1.0),
        egui::Align2::LEFT_BOTTOM,
        "-12 dB",
        FontId::proportional(9.5),
        MUTED,
    );

    // Sample curve logarithmically from 30 Hz to 18 kHz
    const STEPS: usize = 72;
    let f_min = 30.0_f32.ln();
    let f_max = 18_000.0_f32.ln();
    let mut pts: Vec<Pos2> = Vec::with_capacity(STEPS + 1);
    for s in 0..=STEPS {
        let t = s as f32 / STEPS as f32;
        let freq = (f_min + t * (f_max - f_min)).exp();
        let db = eq
            .response_db(freq, 44_100.0)
            .clamp(MIN_DB - 2.0, MAX_DB + 2.0);
        let norm = (db / (MAX_DB + 2.0)).clamp(-1.0, 1.0);
        let x = inner.min.x + t * inner.width();
        let y = mid_y - norm * (inner.height() * 0.48);
        pts.push(pos2(x, y));
    }

    let line_col = if eq.enabled {
        ACCENT
    } else {
        Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x40)
    };
    let fill_col = if eq.enabled {
        Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 0x26)
    } else {
        Color32::TRANSPARENT
    };
    if fill_col != Color32::TRANSPARENT {
        for pair in pts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            p.add(egui::Shape::convex_polygon(
                vec![a, b, pos2(b.x, mid_y), pos2(a.x, mid_y)],
                fill_col,
                Stroke::NONE,
            ));
        }
    }
    p.add(egui::Shape::line(pts, Stroke::new(2.0_f32, line_col)));
}

fn vertical_fader(ui: &mut Ui, db: &mut f32, enabled: bool) -> bool {
    let size = vec2(32.0, 132.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let mut changed = false;
    if resp.double_clicked() {
        *db = 0.0;
        changed = true;
    } else if (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let pad = 8.0;
        let frac =
            1.0 - ((pos.y - (rect.min.y + pad)) / (rect.height() - pad * 2.0)).clamp(0.0, 1.0);
        let next = (MIN_DB + frac * (MAX_DB - MIN_DB)) * 2.0;
        let snapped = next.round() / 2.0; // 0.5 dB steps
        if (snapped - *db).abs() > 0.01 {
            *db = snapped;
            changed = true;
        }
    }

    let p = ui.painter();
    let cx = rect.center().x;
    let pad = 8.0;
    let top = rect.min.y + pad;
    let bot = rect.max.y - pad;
    let mid = (top + bot) * 0.5;
    let frac = ((*db - MIN_DB) / (MAX_DB - MIN_DB)).clamp(0.0, 1.0);
    let knob_y = bot - frac * (bot - top);

    // Track groove
    let track = Rect::from_min_max(pos2(cx - 2.0, top), pos2(cx + 2.0, bot));
    p.rect_filled(track, CornerRadius::same(2), SURFACE);
    // Center 0 dB tick
    p.line_segment(
        [pos2(cx - 7.0, mid), pos2(cx + 7.0, mid)],
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x24),
        ),
    );
    // Active bar from center to knob
    let fill_col = if enabled { ACCENT } else { MUTED };
    let bar = Rect::from_min_max(
        pos2(cx - 2.0, knob_y.min(mid)),
        pos2(cx + 2.0, knob_y.max(mid)),
    );
    p.rect_filled(bar, CornerRadius::same(2), fill_col);

    // Knob
    let radius = if resp.hovered() || resp.dragged() {
        7.0
    } else {
        5.5
    };
    p.circle_filled(
        pos2(cx, knob_y),
        radius,
        if enabled { Color32::WHITE } else { DIM },
    );
    changed
}
