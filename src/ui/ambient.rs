//! Ambient background gradients tinted from the playing track's album cover.

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Painter, Rect, pos2};

use super::theme::{BG, DEFAULT_AMBIENT};

/// Two-tone palette derived from a track's album cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbientPalette {
    /// Subtle dark wash used behind Home/Search and the player bar.
    pub primary: Color32,
    /// Secondary contrasting hue from the opposite corner of the cover art.
    pub secondary: Color32,
    /// Slightly richer tint used for the immersive stage and Lyrics preview card.
    pub card_tint: Color32,
}

impl Default for AmbientPalette {
    fn default() -> Self {
        Self {
            primary: DEFAULT_AMBIENT,
            secondary: Color32::from_rgb(0x18, 0x1a, 0x24),
            card_tint: Color32::from_rgb(0x2c, 0x28, 0x32),
        }
    }
}

/// Computes a dual-tone palette from encoded cover-art bytes.
pub fn extract_palette_from_bytes(bytes: &[u8]) -> Option<AmbientPalette> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = img.thumbnail(24, 24).to_rgb8();
    let (w, h) = small.dimensions();
    let mut upper = Vec::with_capacity((w * h / 2) as usize);
    let mut lower = Vec::with_capacity((w * h / 2) as usize);
    for (x, y, p) in small.enumerate_pixels() {
        let rgb = (p[0], p[1], p[2]);
        // Split diagonally so two-tone album covers keep both dominant regions.
        if x + y < (w + h) / 2 {
            upper.push(rgb);
        } else {
            lower.push(rgb);
        }
    }
    let primary = pick_color_at_peak(upper.iter().chain(lower.iter()).copied(), 0.26);
    let secondary = pick_color_at_peak(lower.iter().copied(), 0.34);
    let card_tint = pick_color_at_peak(upper.iter().copied(), 0.38);
    Some(AmbientPalette {
        primary,
        secondary,
        card_tint,
    })
}

fn pick_color_at_peak(pixels: impl IntoIterator<Item = (u8, u8, u8)>, target_peak: f64) -> Color32 {
    let mut sum_r = 0.0_f64;
    let mut sum_g = 0.0_f64;
    let mut sum_b = 0.0_f64;
    let mut weight_total = 0.0_f64;

    for (r, g, b) in pixels {
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        let max_c = rf.max(gf).max(bf);
        let min_c = rf.min(gf).min(bf);
        let lum = 0.299 * rf + 0.587 * gf + 0.114 * bf;
        let sat = if max_c > 0.001 {
            (max_c - min_c) / max_c
        } else {
            0.0
        };
        let lum_weight = 1.0 - (2.0 * lum - 1.0).abs().powf(1.5);
        let w = (0.12 + sat * sat * 2.8) * (0.15 + lum_weight);
        sum_r += rf * w;
        sum_g += gf * w;
        sum_b += bf * w;
        weight_total += w;
    }

    if weight_total <= 0.001 {
        return DEFAULT_AMBIENT;
    }

    let mut r = sum_r / weight_total;
    let mut g = sum_g / weight_total;
    let mut b = sum_b / weight_total;

    let peak = r.max(g).max(b).max(0.01);
    let scale = target_peak / peak;
    let hi = (target_peak + 0.06).min(0.46);
    r = (r * scale).clamp(0.05, hi);
    g = (g * scale).clamp(0.05, hi);
    b = (b * scale).clamp(0.06, hi + 0.04);

    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Paints a smooth GPU gradient wash from `tint` at the top into deep `BG`.
pub fn paint_backdrop(painter: &Painter, rect: Rect, tint: Color32) {
    let top_left = blend(tint, BG, 0.18);
    let top_mid = tint;
    let top_right = blend(tint, BG, 0.35);
    let mid_y = rect.min.y + (rect.height() * 0.52).min(420.0);
    let mid_left = blend(tint, BG, 0.78);
    let mid_right = blend(tint, BG, 0.88);
    let mid_x = rect.min.x + rect.width() * 0.38;

    let mut mesh = Mesh::default();
    let v = |x, y, color| Vertex {
        pos: pos2(x, y),
        uv: egui::epaint::WHITE_UV,
        color,
    };

    mesh.vertices.push(v(rect.min.x, rect.min.y, top_left));
    mesh.vertices.push(v(mid_x, rect.min.y, top_mid));
    mesh.vertices.push(v(rect.max.x, rect.min.y, top_right));
    mesh.vertices.push(v(rect.min.x, mid_y, mid_left));
    mesh.vertices.push(v(mid_x, mid_y, blend(tint, BG, 0.72)));
    mesh.vertices.push(v(rect.max.x, mid_y, mid_right));
    mesh.vertices.push(v(rect.min.x, rect.max.y, BG));
    mesh.vertices.push(v(mid_x, rect.max.y, BG));
    mesh.vertices.push(v(rect.max.x, rect.max.y, BG));

    for row in 0..2u32 {
        for col in 0..2u32 {
            let tl = row * 3 + col;
            let tr = tl + 1;
            let bl = tl + 3;
            let br = bl + 1;
            mesh.indices.extend_from_slice(&[tl, tr, bl, tr, br, bl]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a rich full-window dual-tone gradient for the immersive Now Playing stage.
pub fn paint_immersive_backdrop(painter: &Painter, rect: Rect, pal: AmbientPalette) {
    let c_tl = pal.card_tint;
    let c_tr = blend(pal.primary, pal.secondary, 0.65);
    let c_mid = blend(pal.primary, pal.secondary, 0.35);
    let c_bl = blend(pal.secondary, BG, 0.30);
    let c_br = blend(pal.primary, BG, 0.55);
    let mx = rect.center().x;
    let my = rect.center().y;

    let mut mesh = Mesh::default();
    let v = |x, y, color| Vertex {
        pos: pos2(x, y),
        uv: egui::epaint::WHITE_UV,
        color,
    };

    mesh.vertices.push(v(rect.min.x, rect.min.y, c_tl));
    mesh.vertices
        .push(v(mx, rect.min.y, blend(c_tl, c_tr, 0.5)));
    mesh.vertices.push(v(rect.max.x, rect.min.y, c_tr));

    mesh.vertices
        .push(v(rect.min.x, my, blend(c_tl, c_bl, 0.5)));
    mesh.vertices.push(v(mx, my, c_mid));
    mesh.vertices
        .push(v(rect.max.x, my, blend(c_tr, c_br, 0.5)));

    mesh.vertices.push(v(rect.min.x, rect.max.y, c_bl));
    mesh.vertices
        .push(v(mx, rect.max.y, blend(c_bl, c_br, 0.5)));
    mesh.vertices.push(v(rect.max.x, rect.max.y, c_br));

    for row in 0..2u32 {
        for col in 0..2u32 {
            let tl = row * 3 + col;
            let tr = tl + 1;
            let bl = tl + 3;
            let br = bl + 1;
            mesh.indices.extend_from_slice(&[tl, tr, bl, tr, br, bl]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (f32::from(a.r()) * inv + f32::from(b.r()) * t) as u8,
        (f32::from(a.g()) * inv + f32::from(b.g()) * t) as u8,
        (f32::from(a.b()) * inv + f32::from(b.b()) * t) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_tinted_dark_color_from_vibrant_samples() {
        let c = pick_color_at_peak([(220, 40, 80); 16], 0.26);
        assert!(c.r() > c.g());
        assert!(c.r() <= 85, "ambient wash must stay dark: {c:?}");
    }

    #[test]
    fn empty_samples_fall_back_to_default() {
        assert_eq!(
            pick_color_at_peak(std::iter::empty(), 0.26),
            DEFAULT_AMBIENT
        );
    }
}
