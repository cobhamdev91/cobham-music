//! Ambient background gradient tinted from the playing track's album cover.

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Painter, Rect, pos2};

use super::theme::{BG, DEFAULT_AMBIENT};

/// Computes a muted, dark backdrop tint from encoded cover-art bytes.
pub fn extract_tint_from_bytes(bytes: &[u8]) -> Option<Color32> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = img.thumbnail(24, 24).to_rgb8();
    Some(pick_ambient_color(
        small.pixels().map(|p| (p[0], p[1], p[2])),
    ))
}

/// Selects a tasteful darkened color from an iterator of RGB samples.
pub fn pick_ambient_color(pixels: impl IntoIterator<Item = (u8, u8, u8)>) -> Color32 {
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
        // Favor moderately bright, colorful pixels; down-weight near-black/near-white.
        let lum_weight = 1.0 - (2.0 * lum - 1.0).abs().powf(1.5);
        let w = (0.12 + sat * sat * 2.5) * (0.15 + lum_weight);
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

    // Normalize brightness into a calm dark-mode wash (~24% peak brightness).
    let peak = r.max(g).max(b).max(0.01);
    let scale = 0.26 / peak;
    r = (r * scale).clamp(0.05, 0.30);
    g = (g * scale).clamp(0.05, 0.30);
    b = (b * scale).clamp(0.06, 0.34);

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

    // Row 0: top
    mesh.vertices.push(v(rect.min.x, rect.min.y, top_left)); // 0
    mesh.vertices.push(v(mid_x, rect.min.y, top_mid)); // 1
    mesh.vertices.push(v(rect.max.x, rect.min.y, top_right)); // 2
    // Row 1: mid fade
    mesh.vertices.push(v(rect.min.x, mid_y, mid_left)); // 3
    mesh.vertices.push(v(mid_x, mid_y, blend(tint, BG, 0.72))); // 4
    mesh.vertices.push(v(rect.max.x, mid_y, mid_right)); // 5
    // Row 2: bottom pure BG
    mesh.vertices.push(v(rect.min.x, rect.max.y, BG)); // 6
    mesh.vertices.push(v(mid_x, rect.max.y, BG)); // 7
    mesh.vertices.push(v(rect.max.x, rect.max.y, BG)); // 8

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
        let c = pick_ambient_color([(220, 40, 80); 16]);
        assert!(c.r() > c.g());
        assert!(c.r() <= 80, "ambient wash must stay dark: {c:?}");
    }

    #[test]
    fn empty_samples_fall_back_to_default() {
        assert_eq!(pick_ambient_color(std::iter::empty()), DEFAULT_AMBIENT);
    }
}
