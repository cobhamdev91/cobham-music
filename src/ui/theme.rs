//! Look and feel: colors, fonts, spacing.

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, Visuals};

pub const BG: Color32 = Color32::from_rgb(0x0f, 0x0f, 0x0f);
pub const SIDE: Color32 = Color32::from_rgb(0x17, 0x17, 0x17);
pub const BAR: Color32 = Color32::from_rgb(0x21, 0x21, 0x21);
pub const SURFACE: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(0x16, 0x16, 0x16, 0x16);
pub const ACTIVE: Color32 = Color32::from_rgba_premultiplied(0x26, 0x26, 0x26, 0x26);
pub const TEXT: Color32 = Color32::from_rgb(0xf1, 0xf1, 0xf1);
pub const DIM: Color32 = Color32::from_rgb(0xaa, 0xaa, 0xaa);
pub const ACCENT: Color32 = Color32::from_rgb(0xff, 0x2d, 0x55);
pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x6b, 0x6b);

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx, false);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = BAR;
    v.extreme_bg_color = SURFACE;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT;
    v.hyperlink_color = ACCENT;
    v.slider_trailing_fill = true;
    v.widgets.inactive.weak_bg_fill = SURFACE;
    v.widgets.inactive.bg_fill = Color32::from_gray(0x55);
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(0x3a);
    v.widgets.active.weak_bg_fill = Color32::from_gray(0x44);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
    });
}

/// egui's built-in font lacks some Vietnamese and all CJK glyphs, so use the
/// system's Noto Sans. Noto Sans CJK (~30 MB in memory) is only added once
/// some text actually needs it: see [`ensure_glyphs`].
fn install_fonts(ctx: &egui::Context, with_cjk: bool) {
    const MAIN: &[&str] = &[
        "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
    ];
    const CJK: &[&str] = &[
        "/usr/share/fonts/google-noto-sans-cjk-vf-fonts/NotoSansCJK-VF.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "C:\\Windows\\Fonts\\msyh.ttc",
    ];
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, paths: &[&str], first: bool| {
        let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) else {
            return;
        };
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        let list = fonts.families.entry(FontFamily::Proportional).or_default();
        if first {
            list.insert(0, name.to_owned())
        } else {
            list.push(name.to_owned())
        }
    };
    add("main", MAIN, true);
    if with_cjk {
        add("cjk", CJK, false);
    }
    ctx.set_fonts(fonts);
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF | 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

/// Loads the CJK fallback font the first time `text` contains CJK characters.
pub fn ensure_glyphs<'a>(ctx: &egui::Context, text: impl IntoIterator<Item = &'a str>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOADED: AtomicBool = AtomicBool::new(false);
    if LOADED.load(Ordering::Relaxed) {
        return;
    }
    if text.into_iter().any(|t| t.chars().any(is_cjk)) {
        LOADED.store(true, Ordering::Relaxed);
        install_fonts(ctx, true);
    }
}
