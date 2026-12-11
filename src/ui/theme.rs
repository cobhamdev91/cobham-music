//! Single source of truth for Minimal theme colors, fonts, icons and spacing.

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use egui_phosphor::Variant;

pub const BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
pub const SIDE: Color32 = Color32::from_rgb(0x0c, 0x0c, 0x0e);
pub const BAR: Color32 = Color32::from_rgb(0x14, 0x14, 0x17);
pub const CARD: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1e);
pub const SURFACE: Color32 = Color32::from_rgb(0x24, 0x24, 0x29);
pub const BORDER: Color32 = Color32::from_rgb(0x28, 0x28, 0x2e);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(0x14, 0x14, 0x16, 0x14);
pub const ACTIVE: Color32 = Color32::from_rgba_premultiplied(0x22, 0x22, 0x26, 0x22);
pub const TEXT: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf5);
pub const DIM: Color32 = Color32::from_rgb(0xa1, 0xa1, 0xaa);
pub const MUTED: Color32 = Color32::from_rgb(0x71, 0x71, 0x7a);
pub const ACCENT: Color32 = Color32::from_rgb(0xff, 0x5a, 0x5f);
pub const ERROR: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const SIDEBAR_WIDTH: f32 = 216.0;
pub const PLAYER_BAR_HEIGHT: f32 = 88.0;
pub const RIGHT_PANEL_MIN_WIDTH: f32 = 290.0;
pub const RIGHT_PANEL_MAX_WIDTH: f32 = 420.0;
pub const RIGHT_PANEL_AUTO_HIDE_BELOW: f32 = 1080.0;
pub const CARD_RADIUS: u8 = 12;
pub const ROW_RADIUS: u8 = 8;

/// Font family containing Phosphor filled icons.
pub fn icon_fill_family() -> FontFamily {
    FontFamily::Name("icon_fill".into())
}

/// Hairline border stroke shared by cards, panels and inputs.
pub fn border_stroke() -> Stroke {
    Stroke::new(1.0_f32, BORDER)
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx, false);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT;
    v.hyperlink_color = ACCENT;
    v.slider_trailing_fill = true;
    v.widgets.noninteractive.bg_stroke = border_stroke();
    v.widgets.inactive.weak_bg_fill = SURFACE;
    v.widgets.inactive.bg_fill = Color32::from_rgb(0x3f, 0x3f, 0x46);
    v.widgets.inactive.bg_stroke = border_stroke();
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x32, 0x32, 0x38);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x3a, 0x3a, 0x42);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        s.text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(23.0));
    });
}

/// Loads system Noto Sans (for Vietnamese glyphs) and Phosphor icon fonts.
/// Noto Sans CJK (~30 MB) is deferred until CJK characters appear.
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
    add_system_font(&mut fonts, "main", MAIN, true);
    if with_cjk {
        add_system_font(&mut fonts, "cjk", CJK, false);
    }
    egui_phosphor::add_to_fonts(&mut fonts, Variant::Regular);
    fonts
        .font_data
        .insert("phosphor_fill".into(), Arc::new(Variant::Fill.font_data()));
    fonts.families.insert(
        icon_fill_family(),
        vec!["phosphor_fill".into(), "main".into()],
    );
    ctx.set_fonts(fonts);
}

fn add_system_font(fonts: &mut FontDefinitions, name: &str, paths: &[&str], first: bool) {
    let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) else {
        return;
    };
    fonts
        .font_data
        .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
    let list = fonts.families.entry(FontFamily::Proportional).or_default();
    if first {
        list.insert(0, name.to_owned());
    } else {
        list.push(name.to_owned());
    }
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
