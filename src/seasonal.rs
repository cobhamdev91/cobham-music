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

/// Paints the non-interactive seasonal/holiday particle overlay on Desktop.
pub fn paint_overlay(ctx: &Context, prefs: &SeasonalPrefs, now: f64, anim_off: bool) {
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
}
