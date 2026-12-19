//! Desktop seasonal, Vietnamese lunar/solar holiday, and personal birthday atmosphere overlay.
//!
//! Powered by `cobham_core::occasions` so Desktop (`egui`), iOS (`SwiftUI`), and
//! Android (`Jetpack Compose`) share the exact same Vietnamese lunar calendar and
//! occasion definitions. Strictly non-interactive (`Order::Foreground` painter).

use std::f32::consts::{PI, TAU};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cobham_core::occasions::{
    self, ActiveOccasionResult, EffectIntensity, OccasionSpec, ParticleKind, SeasonalMode,
};
use egui::{Color32, Context, Id, LayerId, Order, Pos2, Shape, Stroke, pos2, vec2};

/// Persisted Desktop preferences for the Seasonal & Holiday Atmosphere engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeasonalPrefs {
    pub mode: SeasonalMode,
    pub manual_id: String,
    pub intensity: EffectIntensity,
    /// Optional local-only birthday in `"MM-DD"` format (empty when unset).
    pub birthday_mmdd: String,
}

impl Default for SeasonalPrefs {
    fn default() -> Self {
        Self {
            mode: SeasonalMode::Auto,
            manual_id: "tet".to_owned(),
            intensity: EffectIntensity::Medium,
            birthday_mmdd: String::new(),
        }
    }
}

impl SeasonalPrefs {
    pub fn mode_key(&self) -> &'static str {
        match self.mode {
            SeasonalMode::Auto => "auto",
            SeasonalMode::Manual => "manual",
            SeasonalMode::Off => "off",
        }
    }

    pub fn intensity_key(&self) -> &'static str {
        match self.intensity {
            EffectIntensity::Subtle => "subtle",
            EffectIntensity::Medium => "medium",
            EffectIntensity::Vivid => "vivid",
        }
    }

    pub fn birthday_parts(&self) -> (u8, u8) {
        parse_birthday_mmdd(&self.birthday_mmdd)
    }
}

/// Parses `"MM-DD"` (e.g. `"11-20"`) into `(month, day)` or `(0, 0)` when unset/invalid.
pub fn parse_birthday_mmdd(raw: &str) -> (u8, u8) {
    let Some((m_str, d_str)) = raw.trim().split_once('-') else {
        return (0, 0);
    };
    let Ok(m) = m_str.parse::<u8>() else {
        return (0, 0);
    };
    let Ok(d) = d_str.parse::<u8>() else {
        return (0, 0);
    };
    if (1..=12).contains(&m) && (1..=31).contains(&d) {
        (m, d)
    } else {
        (0, 0)
    }
}

/// Formats `(month, day)` as `"MM-DD"`, or empty string when unset.
pub fn format_birthday_mmdd(month: u8, day: u8) -> String {
    if (1..=12).contains(&month) && (1..=31).contains(&day) {
        format!("{month:02}-{day:02}")
    } else {
        String::new()
    }
}

/// Returns the local calendar `(year, month, day)`.
pub fn local_ymd() -> (i32, u8, u8) {
    #[cfg(unix)]
    {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as libc::time_t)
            .unwrap_or(0);
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let res = unsafe { libc::localtime_r(&secs, &mut tm) };
        if !res.is_null() {
            return (
                tm.tm_year + 1900,
                (tm.tm_mon + 1).clamp(1, 12) as u8,
                tm.tm_mday.clamp(1, 31) as u8,
            );
        }
    }
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let offset_secs = local_tz_offset_secs();
    civil_from_unix_secs(unix_secs + offset_secs)
}

#[cfg_attr(unix, allow(dead_code))]
fn local_tz_offset_secs() -> i64 {
    let tz = localzone::get_local_zone().unwrap_or_default();
    if tz.contains("Ho_Chi_Minh")
        || tz.contains("Saigon")
        || tz.contains("Bangkok")
        || tz.contains("Jakarta")
    {
        7 * 3600
    } else if tz.contains("Tokyo") || tz.contains("Seoul") {
        9 * 3600
    } else if tz.contains("Shanghai") || tz.contains("Taipei") || tz.contains("Singapore") {
        8 * 3600
    } else {
        0
    }
}

/// Howard Hinnant's civil-from-days algorithm converting Unix seconds to Gregorian `(Y, M, D)`.
fn civil_from_unix_secs(secs: i64) -> (i32, u8, u8) {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m as u8, d as u8)
}

/// Resolves the active seasonal/holiday/birthday occasion for today using `cobham-core`.
pub fn resolve(prefs: &SeasonalPrefs) -> ActiveOccasionResult {
    let (y, m, d) = local_ymd();
    let (bm, bd) = prefs.birthday_parts();
    occasions::resolve_active_occasion(y, m, d, prefs.mode, &prefs.manual_id, bm, bd)
}

/// Parses `#RRGGBB` into `egui::Color32` with alpha `a`.
pub fn parse_hex_color(hex: &str, alpha: u8) -> Color32 {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6
        && let Ok(v) = u32::from_str_radix(clean, 16)
    {
        return Color32::from_rgba_unmultiplied(
            ((v >> 16) & 0xFF) as u8,
            ((v >> 8) & 0xFF) as u8,
            (v & 0xFF) as u8,
            alpha,
        );
    }
    Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
}

/// Returns the currently active seasonal/holiday occasion id cached for logo overlays.
pub fn active_occasion_id(ctx: &Context) -> Option<String> {
    ctx.data(|d| d.get_temp::<Option<String>>(Id::unique("seasonal-active-id"))).flatten()
}

/// Paints the non-interactive seasonal/holiday particle overlay on Desktop and
/// caches the active occasion id so app logos can draw matching seasonal badges.
pub fn paint_overlay(ctx: &Context, prefs: &SeasonalPrefs, now: f64, anim_off: bool) {
    let resolved_id = if prefs.mode == SeasonalMode::Off {
        None
    } else {
        resolve(prefs).occasion.map(|o| o.id)
    };
    ctx.data_mut(|d| d.insert_temp(Id::unique("seasonal-active-id"), resolved_id));
    if anim_off || prefs.mode == SeasonalMode::Off {
        return;
    }
    let resolved = resolve(prefs);
    let Some(occ) = resolved.occasion else {
        return;
    };

    let rect = ctx.content_rect();
    let w = rect.width();
    let h = rect.height();
    if w < 10.0 || h < 10.0 {
        return;
    }

    let painter = ctx.layer_painter(LayerId::new(
        Order::Foreground,
        Id::unique("seasonal-atmosphere"),
    ));
    let count = ((prefs.intensity.max_particles() as f32) * occ.default_density)
        .round()
        .max(6.0) as usize;
    let opacity_scale = prefs.intensity.opacity_scale();
    let t = now as f32;

    let golden = 0.5_f32 * (1.0 + 5.0_f32.sqrt());
    for i in 0..count {
        let seed = (i as f32) * golden;
        let h1 = fract((seed * 12.9898).sin() * 43_758.547);
        let h2 = fract(((seed + 1.7) * 78.233).sin() * 19_134.313);
        let h3 = fract(((seed + 3.1) * 39.425).sin() * 28_411.771);
        let h4 = fract(((seed + 5.3) * 91.113).sin() * 15_731.901);

        let hex = occ
            .colors_hex
            .get(i % occ.colors_hex.len().max(1))
            .map(String::as_str)
            .unwrap_or("#FFFFFF");
        let depth = 0.45 + h3 * 0.75;
        let speed = occ.drift_speed.max(0.08) * (0.55 + h2 * 0.85) * 0.065;
        let sway_amp = occ.sway_amplitude * (14.0 + h4 * 22.0);

        draw_particle(
            &painter,
            &occ,
            rect.min,
            w,
            h,
            t,
            i,
            h1,
            h2,
            h3,
            h4,
            depth,
            speed,
            sway_amp,
            hex,
            opacity_scale,
        );
    }

    ctx.request_repaint_after(Duration::from_millis(33));
}

#[allow(clippy::too_many_arguments)]
fn draw_particle(
    painter: &egui::Painter,
    occ: &OccasionSpec,
    origin: Pos2,
    w: f32,
    h: f32,
    t: f32,
    index: usize,
    h1: f32,
    h2: f32,
    h3: f32,
    h4: f32,
    depth: f32,
    speed: f32,
    sway_amp: f32,
    hex: &str,
    opacity_scale: f32,
) {
    let alpha_u8 = |a: f32| -> u8 { (a.clamp(0.0, 0.88) * 255.0) as u8 };

    match occ.particle_kind {
        ParticleKind::Sunbeams => {
            let x = origin.x + h1 * w + (t * 0.25 + h2 * TAU).sin() * 28.0;
            let y = origin.y + h2 * h * 0.65 + (t * 0.20 + h1 * TAU).cos() * 20.0;
            let pulse = 0.45 + 0.55 * (t * (0.7 + h3) + h4 * TAU).sin();
            let r = (22.0 + h3 * 46.0) * depth;
            painter.circle_filled(
                pos2(x, y),
                r,
                parse_hex_color(hex, alpha_u8(0.09 * pulse * opacity_scale)),
            );
            painter.circle_filled(
                pos2(x, y),
                r * 0.48,
                parse_hex_color(hex, alpha_u8(0.15 * pulse * opacity_scale)),
            );
        }
        ParticleKind::Lanterns => {
            let progress = fract(h2 + t * speed * 0.55);
            let y = origin.y + h * (1.06 - progress * 1.14);
            let x = origin.x + fract(h1 + (t * 0.45 + h3 * TAU).sin() * 0.025) * w;
            let r = (7.0 + h3 * 7.0) * depth;
            let flicker = 0.78 + 0.22 * (t * 3.2 + h4 * TAU).sin();
            painter.circle_filled(
                pos2(x, y),
                r * 2.2,
                parse_hex_color(hex, alpha_u8(0.16 * flicker * opacity_scale)),
            );
            painter.rect_filled(
                egui::Rect::from_center_size(pos2(x, y), vec2(r * 1.4, r * 1.85)),
                r * 0.5,
                parse_hex_color(hex, alpha_u8(0.68 * flicker * opacity_scale)),
            );
        }
        ParticleKind::Hearts => {
            let progress = fract(h2 + t * speed * 0.65);
            let y = origin.y + h * (1.05 - progress * 1.12);
            let x = origin.x + h1 * w + (t * (0.9 + h3 * 0.5) + h4 * TAU).sin() * sway_amp;
            let s = (5.0 + h3 * 5.0) * depth;
            let col = parse_hex_color(hex, alpha_u8((0.25 + 0.34 * (progress * PI).sin()) * opacity_scale));
            painter.circle_filled(pos2(x - s * 0.42, y - s * 0.25), s * 0.48, col);
            painter.circle_filled(pos2(x + s * 0.42, y - s * 0.25), s * 0.48, col);
            painter.add(Shape::convex_polygon(
                vec![
                    pos2(x - s * 0.86, y - s * 0.08),
                    pos2(x + s * 0.86, y - s * 0.08),
                    pos2(x, y + s * 0.82),
                ],
                col,
                Stroke::NONE,
            ));
        }
        ParticleKind::Fireflies => {
            let x = origin.x + fract(h1 + (t * (0.28 + h2 * 0.22) + h4 * TAU).sin() * 0.14) * w;
            let y = origin.y + fract(h2 + (t * (0.24 + h3 * 0.20) + h1 * TAU).cos() * 0.12) * h;
            let pulse = 0.25 + 0.75 * (0.5 + 0.5 * (t * (1.8 + h4 * 2.2) + h3 * TAU).sin()).powi(2);
            let r = (4.0 + h3 * 6.0) * depth;
            painter.circle_filled(
                pos2(x, y),
                r * 2.2,
                parse_hex_color(hex, alpha_u8(0.18 * pulse * opacity_scale)),
            );
            painter.circle_filled(
                pos2(x, y),
                r * 0.75,
                parse_hex_color(hex, alpha_u8(0.60 * pulse * opacity_scale)),
            );
        }
        ParticleKind::Fireworks => {
            let cycle = 2.6 + h2 * 1.8;
            let phase = fract((t + h1 * cycle) / cycle);
            let burst_idx = (index % 5) as f32;
            let cx = origin.x + (0.16 + burst_idx * 0.17 + (h4 * 9.0).sin() * 0.05) * w;
            let cy = origin.y + (0.14 + h3 * 0.36) * h;
            let angle = (index as f32) * 2.399_96 + h4 * TAU;
            let spread = phase * (48.0 + h2 * 56.0);
            let px = cx + angle.cos() * spread;
            let py = cy + angle.sin() * spread + phase * phase * 24.0;
            let fade = (1.0 - phase).max(0.0);
            let r = (2.2 + h3 * 2.8) * (0.4 + 0.6 * fade);
            painter.circle_filled(
                pos2(px, py),
                r,
                parse_hex_color(hex, alpha_u8(fade * 0.75 * opacity_scale)),
            );
        }
        ParticleKind::Snowflakes => {
            let progress = fract(h2 + t * speed * 0.75);
            let y = origin.y - 12.0 + progress * (h + 24.0);
            let x = origin.x + fract(h1 + (t * (0.6 + h3 * 0.4) + h4 * TAU).sin() * 0.03) * w;
            let r = (2.0 + h3 * 4.0) * depth;
            painter.circle_filled(
                pos2(x, y),
                r,
                parse_hex_color(hex, alpha_u8((0.28 + h3 * 0.38) * opacity_scale)),
            );
        }
        ParticleKind::Confetti => {
            let progress = fract(h2 + t * speed * 1.15);
            let y = origin.y - 14.0 + progress * (h + 28.0);
            let x = origin.x + h1 * w + (t * (1.8 + h3) + h4 * TAU).sin() * sway_amp;
            let spin = t * (2.2 + h4 * 2.4) + h1 * TAU;
            let rw = (5.0 + h3 * 4.5) * depth;
            let rh = rw * (0.38 + 0.45 * spin.cos().abs());
            let col = parse_hex_color(hex, alpha_u8(0.64 * opacity_scale));
            draw_rotated_quad(painter, pos2(x, y), rw, rh, spin * 0.6, col);
        }
        ParticleKind::PetalsTet => {
            let progress = fract(h2 + t * speed * 0.85);
            let y = origin.y - 18.0 + progress * (h + 36.0);
            let x = origin.x + h1 * w + (t * (0.95 + h3 * 0.5) + h4 * TAU).sin() * sway_amp;
            let rot = t * (0.8 + h4 * 0.9) + h1 * TAU;
            let r = (3.4 + h3 * 3.8) * depth;
            let col = parse_hex_color(hex, alpha_u8((0.42 + 0.28 * depth) * opacity_scale));
            for p in 0..5 {
                let a = rot + (p as f32) * (PI * 2.0 / 5.0);
                painter.circle_filled(
                    pos2(x + a.cos() * r * 0.65, y + a.sin() * r * 0.65),
                    r * 0.46,
                    col,
                );
            }
            painter.circle_filled(
                pos2(x, y),
                r * 0.30,
                parse_hex_color("#FFF3B0", alpha_u8((0.45 + 0.28 * depth) * opacity_scale)),
            );
        }
        ParticleKind::PetalsSakura
        | ParticleKind::PetalsRose
        | ParticleKind::AutumnLeaves
        | ParticleKind::Sunflowers => {
            let progress = fract(h2 + t * speed * 0.85);
            let y = origin.y - 16.0 + progress * (h + 32.0);
            let x = origin.x + h1 * w + (t * (1.0 + h3 * 0.5) + h4 * TAU).sin() * sway_amp;
            let rot = t * (1.1 + h4 * 1.2) + h2 * TAU;
            let pw = (5.0 + h3 * 6.5) * depth;
            let ph = pw * if occ.particle_kind == ParticleKind::AutumnLeaves { 0.62 } else { 0.50 };
            let col = parse_hex_color(hex, alpha_u8((0.36 + 0.30 * depth) * opacity_scale));
            draw_rotated_diamond(painter, pos2(x, y), pw, ph, rot, col);
        }
    }
}

fn draw_rotated_quad(painter: &egui::Painter, center: Pos2, w: f32, h: f32, angle: f32, color: Color32) {
    let (s, c) = angle.sin_cos();
    let hw = w * 0.5;
    let hh = h * 0.5;
    let pt = |dx: f32, dy: f32| pos2(center.x + dx * c - dy * s, center.y + dx * s + dy * c);
    painter.add(Shape::convex_polygon(
        vec![pt(-hw, -hh), pt(hw, -hh), pt(hw, hh), pt(-hw, hh)],
        color,
        Stroke::NONE,
    ));
}

fn draw_rotated_diamond(painter: &egui::Painter, center: Pos2, w: f32, h: f32, angle: f32, color: Color32) {
    let (s, c) = angle.sin_cos();
    let hw = w * 0.55;
    let hh = h * 0.55;
    let pt = |dx: f32, dy: f32| pos2(center.x + dx * c - dy * s, center.y + dx * s + dy * c);
    painter.add(Shape::convex_polygon(
        vec![pt(0.0, -hh), pt(hw, 0.0), pt(0.0, hh), pt(-hw, 0.0)],
        color,
        Stroke::NONE,
    ));
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// Paints crisp vector seasonal accessories onto an app logo drawn in `rect`.
/// Covers all 15 occasions defined in `cobham_core::occasions`.
pub fn paint_logo_overlay(painter: &egui::Painter, rect: egui::Rect, occasion_id: &str) {
    let s = rect.width().min(rect.height());
    if s < 8.0 {
        return;
    }
    let pt = |u: f32, v: f32| pos2(rect.left() + u * rect.width(), rect.top() + v * rect.height());

    match occasion_id {
        "winter" => {
            // Fluffy snow cap resting along the top rim + icy sparkle dots.
            let snow = Color32::from_rgba_unmultiplied(245, 250, 255, 245);
            let shade = Color32::from_rgba_unmultiplied(186, 224, 255, 200);
            painter.add(Shape::convex_polygon(
                vec![pt(0.08, 0.08), pt(0.24, 0.0), pt(0.76, 0.0), pt(0.92, 0.08), pt(0.88, 0.21), pt(0.12, 0.21)],
                shade,
                Stroke::NONE,
            ));
            for (u, v, r) in [
                (0.18, 0.10, 0.10),
                (0.32, 0.07, 0.115),
                (0.49, 0.08, 0.12),
                (0.66, 0.07, 0.11),
                (0.82, 0.10, 0.095),
                (0.24, 0.16, 0.07),
                (0.42, 0.17, 0.075),
                (0.61, 0.15, 0.065),
                (0.76, 0.16, 0.06),
            ] {
                painter.circle_filled(pt(u, v), s * r, snow);
            }
            // Tiny icy sparkle on top-right.
            paint_sparkle(painter, pt(0.84, 0.30), s * 0.075, Color32::from_rgba_unmultiplied(165, 230, 255, 240));
        }
        "christmas" => {
            // Tilted Santa hat perched on the top-right corner.
            let red = Color32::from_rgb(220, 38, 52);
            let red_dark = Color32::from_rgb(172, 24, 38);
            let fur = Color32::from_rgb(250, 250, 252);
            let shadow = Color32::from_black_alpha(65);
            // Subtle shadow under brim.
            painter.circle_filled(pt(0.76, 0.19), s * 0.21, shadow);
            // Hat cone (red triangle + bent tail).
            painter.add(Shape::convex_polygon(
                vec![pt(0.45, 0.18), pt(0.92, 0.16), pt(0.82, -0.14)],
                red,
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                vec![pt(0.74, -0.12), pt(1.03, 0.03), pt(0.88, 0.08)],
                red_dark,
                Stroke::NONE,
            ));
            // Fluffy white brim pills.
            for (u, v, r) in [(0.48, 0.18, 0.075), (0.59, 0.17, 0.082), (0.71, 0.165, 0.082), (0.83, 0.17, 0.08), (0.93, 0.185, 0.072)] {
                painter.circle_filled(pt(u, v), s * r, fur);
            }
            // Pom-pom at bent tip.
            painter.circle_filled(pt(1.02, 0.03), s * 0.085, fur);
        }
        "tet" => {
            // Golden hoa mai + pink hoa đào blossoms on top-right.
            paint_blossom(painter, pt(0.82, 0.12), s * 0.13, Color32::from_rgb(255, 208, 46), Color32::from_rgb(217, 119, 6));
            paint_blossom(painter, pt(0.64, 0.08), s * 0.095, Color32::from_rgb(255, 138, 174), Color32::from_rgb(255, 218, 92));
        }
        "spring" => {
            // Pair of soft pink sakura blossoms.
            paint_blossom(painter, pt(0.82, 0.12), s * 0.125, Color32::from_rgb(255, 182, 208), Color32::from_rgb(251, 113, 133));
            paint_blossom(painter, pt(0.64, 0.10), s * 0.09, Color32::from_rgb(255, 214, 228), Color32::from_rgb(244, 114, 182));
        }
        "summer" => {
            // Warm glowing sun at top-right with crisp rays.
            let c = pt(0.86, 0.12);
            let sun = Color32::from_rgb(255, 204, 51);
            let core = Color32::from_rgb(255, 232, 128);
            painter.circle_filled(c, s * 0.16, Color32::from_rgba_unmultiplied(255, 196, 46, 95));
            for i in 0..8 {
                let a = (i as f32) * TAU / 8.0;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment([c + dir * (s * 0.135), c + dir * (s * 0.215)], Stroke::new((s * 0.032).max(1.2), sun));
            }
            painter.circle_filled(c, s * 0.11, sun);
            painter.circle_filled(c, s * 0.068, core);
        }
        "autumn" => {
            // Warm crimson & amber maple leaf on top-right.
            let leaf = Color32::from_rgb(234, 88, 12);
            let tip = Color32::from_rgb(251, 191, 36);
            let c = pt(0.83, 0.14);
            painter.circle_filled(c, s * 0.11, Color32::from_rgba_unmultiplied(234, 88, 12, 80));
            let pts = vec![
                pt(0.83, -0.02),
                pt(0.88, 0.09),
                pt(0.99, 0.07),
                pt(0.91, 0.16),
                pt(0.96, 0.24),
                pt(0.85, 0.21),
                pt(0.83, 0.28),
                pt(0.81, 0.21),
                pt(0.70, 0.24),
                pt(0.75, 0.16),
                pt(0.67, 0.07),
                pt(0.78, 0.09),
            ];
            painter.add(Shape::convex_polygon(pts, leaf, Stroke::NONE));
            painter.circle_filled(pt(0.83, 0.13), s * 0.045, tip);
        }
        "mid_autumn" => {
            // Glowing golden crescent moon + tiny star.
            let c = pt(0.84, 0.13);
            painter.circle_filled(c, s * 0.18, Color32::from_rgba_unmultiplied(253, 224, 71, 60));
            painter.circle_filled(c, s * 0.125, Color32::from_rgb(253, 224, 71));
            painter.circle_filled(pt(0.89, 0.095), s * 0.105, Color32::from_rgb(18, 22, 42));
            paint_sparkle(painter, pt(0.66, 0.11), s * 0.065, Color32::from_rgb(254, 240, 138));
        }
        "halloween" => {
            // Tilted purple witch hat with bright amber band.
            let hat = Color32::from_rgb(88, 28, 135);
            let band = Color32::from_rgb(249, 115, 22);
            let brim = Color32::from_rgb(66, 20, 104);
            painter.add(Shape::convex_polygon(vec![pt(0.46, 0.17), pt(0.98, 0.19), pt(0.76, -0.18)], hat, Stroke::NONE));
            painter.line_segment([pt(0.40, 0.18), pt(1.03, 0.20)], Stroke::new((s * 0.08).max(2.2), brim));
            painter.line_segment([pt(0.55, 0.13), pt(0.90, 0.145)], Stroke::new((s * 0.045).max(1.5), band));
            painter.rect_filled(egui::Rect::from_center_size(pt(0.72, 0.14), vec2(s * 0.06, s * 0.05)), 1.0, Color32::from_rgb(253, 224, 71));
        }
        "valentine" => {
            // Glowing rose-pink heart at top-right.
            let c = pt(0.83, 0.14);
            let r = s * 0.082;
            let heart = Color32::from_rgb(244, 63, 94);
            painter.circle_filled(c, s * 0.15, Color32::from_rgba_unmultiplied(244, 63, 94, 70));
            painter.circle_filled(pos2(c.x - r * 0.65, c.y - r * 0.35), r, heart);
            painter.circle_filled(pos2(c.x + r * 0.65, c.y - r * 0.35), r, heart);
            painter.add(Shape::convex_polygon(
                vec![pos2(c.x - r * 1.55, c.y - r * 0.05), pos2(c.x + r * 1.55, c.y - r * 0.05), pos2(c.x, c.y + r * 1.75)],
                heart,
                Stroke::NONE,
            ));
        }
        "womens_day" => {
            // Pink rose bud with tiny green leaf.
            painter.circle_filled(pt(0.74, 0.18), s * 0.06, Color32::from_rgb(34, 197, 94));
            paint_blossom(painter, pt(0.83, 0.12), s * 0.125, Color32::from_rgb(244, 114, 182), Color32::from_rgb(190, 24, 93));
        }
        "teachers_day" => {
            // Warm golden sunflower blossom.
            paint_blossom(painter, pt(0.83, 0.13), s * 0.135, Color32::from_rgb(250, 204, 21), Color32::from_rgb(120, 53, 15));
        }
        "birthday" => {
            // Festive tilted party hat + tiny confetti dots.
            let hat = Color32::from_rgb(236, 72, 153);
            let stripe = Color32::from_rgb(250, 204, 21);
            painter.add(Shape::convex_polygon(vec![pt(0.56, 0.19), pt(0.95, 0.14), pt(0.72, -0.17)], hat, Stroke::NONE));
            painter.line_segment([pt(0.62, 0.09), pt(0.89, 0.05)], Stroke::new((s * 0.04).max(1.2), stripe));
            painter.circle_filled(pt(0.72, -0.17), s * 0.065, stripe);
            painter.circle_filled(pt(0.14, 0.16), s * 0.04, Color32::from_rgb(56, 189, 248));
            painter.circle_filled(pt(0.92, 0.34), s * 0.036, stripe);
        }
        "new_year" => {
            paint_sparkle(painter, pt(0.82, 0.12), s * 0.15, Color32::from_rgb(253, 224, 71));
            paint_sparkle(painter, pt(0.64, 0.08), s * 0.08, Color32::from_rgb(251, 146, 60));
        }
        "hung_kings" => {
            let c = pt(0.83, 0.13);
            painter.circle_filled(c, s * 0.16, Color32::from_rgba_unmultiplied(245, 158, 11, 75));
            paint_sparkle(painter, c, s * 0.12, Color32::from_rgb(252, 211, 77));
        }
        "national_day" => {
            let c = pt(0.83, 0.13);
            painter.circle_filled(c, s * 0.14, Color32::from_rgb(218, 37, 29));
            paint_star5(painter, c, s * 0.095, s * 0.04, Color32::from_rgb(255, 222, 0));
        }
        _ => {}
    }
}

fn paint_blossom(painter: &egui::Painter, center: Pos2, radius: f32, petal: Color32, core: Color32) {
    for i in 0..5 {
        let a = (i as f32) * TAU / 5.0 - PI * 0.5;
        let p = center + vec2(a.cos(), a.sin()) * (radius * 0.58);
        painter.circle_filled(p, radius * 0.48, petal);
    }
    painter.circle_filled(center, radius * 0.34, core);
}

fn paint_sparkle(painter: &egui::Painter, center: Pos2, r: f32, color: Color32) {
    let w = (r * 0.24).max(1.0);
    painter.line_segment([pos2(center.x - r, center.y), pos2(center.x + r, center.y)], Stroke::new(w, color));
    painter.line_segment([pos2(center.x, center.y - r), pos2(center.x, center.y + r)], Stroke::new(w, color));
    painter.circle_filled(center, r * 0.28, Color32::WHITE);
}

fn paint_star5(painter: &egui::Painter, center: Pos2, outer: f32, inner: f32, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { outer } else { inner };
        let a = (i as f32) * PI / 5.0 - PI * 0.5;
        pts.push(center + vec2(a.cos(), a.sin()) * r);
    }
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Software-rasterizes a clean seasonal badge onto an `RgbaImage` for the OS
/// window, taskbar, and system tray icons (run only when occasion/icon changes).
pub fn apply_logo_overlay_rgba(img: &mut image::RgbaImage, occasion_id: &str) {
    let (w, h) = img.dimensions();
    if w < 12 || h < 12 {
        return;
    }

    match occasion_id {
        "winter" => {
            for (u, v, r) in [
                (0.18, 0.12, 0.105),
                (0.32, 0.08, 0.12),
                (0.49, 0.09, 0.125),
                (0.66, 0.08, 0.115),
                (0.82, 0.12, 0.10),
                (0.26, 0.18, 0.068),
                (0.45, 0.19, 0.072),
                (0.64, 0.17, 0.062),
            ] {
                raster_disc(img, u, v, r, [245, 250, 255, 248]);
            }
        }
        "christmas" => {
            raster_tri(img, (0.44, 0.21), (0.94, 0.19), (0.80, 0.0), [220, 38, 52, 255]);
            for (u, v, r) in [(0.48, 0.20, 0.078), (0.60, 0.19, 0.084), (0.72, 0.185, 0.084), (0.84, 0.19, 0.08), (0.93, 0.205, 0.072)] {
                raster_disc(img, u, v, r, [250, 250, 252, 255]);
            }
            raster_disc(img, 0.92, 0.08, 0.085, [250, 250, 252, 255]);
        }
        "tet" => {
            for i in 0..5 {
                let a = (i as f32) * TAU / 5.0 - PI * 0.5;
                raster_disc(img, 0.81 + a.cos() * 0.072, 0.16 + a.sin() * 0.072, 0.06, [255, 208, 46, 255]);
            }
            raster_disc(img, 0.81, 0.16, 0.044, [217, 119, 6, 255]);
        }
        "spring" | "womens_day" => {
            let color = if occasion_id == "spring" { [255, 182, 208, 255] } else { [244, 114, 182, 255] };
            for i in 0..5 {
                let a = (i as f32) * TAU / 5.0 - PI * 0.5;
                raster_disc(img, 0.81 + a.cos() * 0.068, 0.16 + a.sin() * 0.068, 0.056, color);
            }
            raster_disc(img, 0.81, 0.16, 0.04, [244, 63, 94, 255]);
        }
        "summer" | "teachers_day" => {
            raster_disc(img, 0.82, 0.16, 0.125, [255, 204, 51, 255]);
            let core = if occasion_id == "teachers_day" { [120, 53, 15, 255] } else { [255, 236, 140, 255] };
            raster_disc(img, 0.82, 0.16, 0.07, core);
        }
        "autumn" => {
            raster_disc(img, 0.82, 0.16, 0.115, [234, 88, 12, 255]);
            raster_disc(img, 0.82, 0.16, 0.05, [251, 191, 36, 255]);
        }
        "mid_autumn" | "new_year" | "hung_kings" => {
            raster_disc(img, 0.82, 0.16, 0.12, [253, 224, 71, 255]);
            if occasion_id == "mid_autumn" {
                raster_disc(img, 0.87, 0.125, 0.098, [18, 22, 42, 255]);
            }
        }
        "halloween" => {
            raster_tri(img, (0.46, 0.21), (0.96, 0.22), (0.74, 0.0), [88, 28, 135, 255]);
            for u in [0.46, 0.56, 0.66, 0.76, 0.86, 0.94] {
                raster_disc(img, u, 0.22, 0.05, [66, 20, 104, 255]);
            }
            raster_disc(img, 0.73, 0.16, 0.05, [249, 115, 22, 255]);
        }
        "valentine" => {
            raster_disc(img, 0.77, 0.13, 0.076, [244, 63, 94, 255]);
            raster_disc(img, 0.86, 0.13, 0.076, [244, 63, 94, 255]);
            raster_tri(img, (0.70, 0.155), (0.93, 0.155), (0.815, 0.295), [244, 63, 94, 255]);
        }
        "birthday" => {
            raster_tri(img, (0.55, 0.23), (0.94, 0.18), (0.72, 0.01), [236, 72, 153, 255]);
            raster_disc(img, 0.72, 0.05, 0.06, [250, 204, 21, 255]);
        }
        "national_day" => {
            raster_disc(img, 0.82, 0.16, 0.125, [218, 37, 29, 255]);
            raster_disc(img, 0.82, 0.16, 0.062, [255, 222, 0, 255]);
        }
        _ => {}
    }
}

fn raster_disc(img: &mut image::RgbaImage, cx_u: f32, cy_v: f32, r_u: f32, rgba: [u8; 4]) {
    let (wf, hf) = (img.width() as f32, img.height() as f32);
    let s = wf.min(hf);
    let cx = cx_u * wf;
    let cy = cy_v * hf;
    let r = (r_u * s).max(0.8);
    let x0 = (cx - r - 1.0).floor().max(0.0) as u32;
    let y0 = (cy - r - 1.0).floor().max(0.0) as u32;
    let x1 = (cx + r + 1.0).ceil().min(wf - 1.0) as u32;
    let y1 = (cy + r + 1.0).ceil().min(hf - 1.0) as u32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let cov = (r + 0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(img.get_pixel_mut(x, y), rgba, cov);
            }
        }
    }
}

fn raster_tri(img: &mut image::RgbaImage, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), rgba: [u8; 4]) {
    let (wf, hf) = (img.width() as f32, img.height() as f32);
    let (ax, ay) = (p0.0 * wf, p0.1 * hf);
    let (bx, by) = (p1.0 * wf, p1.1 * hf);
    let (cx, cy) = (p2.0 * wf, p2.1 * hf);
    let x0 = ax.min(bx).min(cx).floor().max(0.0) as u32;
    let y0 = ay.min(by).min(cy).floor().max(0.0) as u32;
    let x1 = ax.max(bx).max(cx).ceil().min(wf - 1.0) as u32;
    let y1 = ay.max(by).max(cy).ceil().min(hf - 1.0) as u32;
    let edge = |px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32| (px - x1) * (y2 - y1) - (py - y1) * (x2 - x1);
    let area = edge(cx, cy, ax, ay, bx, by);
    if area.abs() < 1e-4 {
        return;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if edge(px, py, ax, ay, bx, by) * sign >= 0.0
                && edge(px, py, bx, by, cx, cy) * sign >= 0.0
                && edge(px, py, cx, cy, ax, ay) * sign >= 0.0
            {
                blend_pixel(img.get_pixel_mut(x, y), rgba, 1.0);
            }
        }
    }
}

fn blend_pixel(dst: &mut image::Rgba<u8>, src: [u8; 4], coverage: f32) {
    let sa = (src[3] as f32 / 255.0) * coverage;
    let da = dst[3] as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa <= 1e-6 {
        return;
    }
    for c in 0..3 {
        let s = src[c] as f32;
        let d = dst[c] as f32;
        dst[c] = ((s * sa + d * da * (1.0 - sa)) / oa).round().clamp(0.0, 255.0) as u8;
    }
    dst[3] = (oa * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_birthday_mmdd() {
        assert_eq!(parse_birthday_mmdd("11-20"), (11, 20));
        assert_eq!(parse_birthday_mmdd("01-05"), (1, 5));
        assert_eq!(parse_birthday_mmdd(""), (0, 0));
        assert_eq!(parse_birthday_mmdd("13-40"), (0, 0));
        assert_eq!(format_birthday_mmdd(2, 9), "02-09");
        assert_eq!(format_birthday_mmdd(0, 0), "");
    }

    #[test]
    fn converts_unix_timestamps_to_gregorian_dates() {
        // 2025-01-29 00:00:00 UTC = 1738108800
        assert_eq!(civil_from_unix_secs(1_738_108_800), (2025, 1, 29));
        // 1970-01-01 00:00:00 UTC = 0
        assert_eq!(civil_from_unix_secs(0), (1970, 1, 1));
    }

    #[test]
    fn parses_hex_colors_cleanly() {
        let opaque = parse_hex_color("#FF4261", 255);
        assert_eq!((opaque.r(), opaque.g(), opaque.b(), opaque.a()), (0xFF, 0x42, 0x61, 255));
        let translucent = parse_hex_color("#FF4261", 200);
        assert_eq!(translucent.a(), 200);
    }

    #[test]
    fn seasonal_logo_overlay_paints_known_occasions_and_skips_unknown() {
        for occ in [
            "winter", "christmas", "tet", "spring", "summer", "autumn",
            "mid_autumn", "halloween", "valentine", "womens_day",
            "teachers_day", "birthday", "new_year", "hung_kings", "national_day",
        ] {
            let mut img = image::RgbaImage::from_pixel(64, 64, image::Rgba([20, 20, 28, 255]));
            let before = img.clone();
            apply_logo_overlay_rgba(&mut img, occ);
            assert_ne!(img.as_raw(), before.as_raw(), "expected overlay pixels for {occ}");
        }
        let mut img = image::RgbaImage::from_pixel(64, 64, image::Rgba([20, 20, 28, 255]));
        let before = img.clone();
        apply_logo_overlay_rgba(&mut img, "unknown_occasion");
        assert_eq!(img.as_raw(), before.as_raw());
    }
}
