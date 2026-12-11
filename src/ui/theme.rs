//! Single source of truth for colors, typography, icons and layout metrics.

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke, Visuals};
use egui_phosphor::Variant;

pub const BG: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0d);
pub const DEFAULT_AMBIENT: Color32 = Color32::from_rgb(0x28, 0x26, 0x2b);
pub const SIDE: Color32 = Color32::from_rgba_premultiplied(0x0a, 0x0a, 0x0d, 0xd8);
pub const BAR: Color32 = Color32::from_rgb(0x0e, 0x0e, 0x11);
pub const CARD: Color32 = Color32::from_rgba_premultiplied(0x0e, 0x0e, 0x0e, 0x0e);
pub const SURFACE: Color32 = Color32::from_rgba_premultiplied(0x15, 0x15, 0x15, 0x15);
pub const MODAL_BG: Color32 = Color32::from_rgb(0x18, 0x18, 0x1c);
pub const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(0x14, 0x14, 0x14, 0x14);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(0x12, 0x12, 0x12, 0x12);
pub const ACTIVE: Color32 = Color32::from_rgba_premultiplied(0x1c, 0x1c, 0x1c, 0x1c);
pub const TEXT: Color32 = Color32::from_rgb(0xf5, 0xf5, 0xf7);
pub const DIM: Color32 = Color32::from_rgb(0xa4, 0xa4, 0xad);
pub const MUTED: Color32 = Color32::from_rgb(0x70, 0x70, 0x7a);
pub const ACCENT: Color32 = Color32::from_rgb(0xff, 0x3b, 0x5c);
pub const ERROR: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const SIDEBAR_WIDTH: f32 = 212.0;
pub const TOP_BAR_HEIGHT: f32 = 54.0;
pub const PLAYER_BAR_HEIGHT: f32 = 72.0;
pub const RIGHT_PANEL_MIN_WIDTH: f32 = 290.0;
pub const RIGHT_PANEL_MAX_WIDTH: f32 = 400.0;
pub const RIGHT_PANEL_AUTO_HIDE_BELOW: f32 = 1080.0;
pub const CARD_RADIUS: u8 = 10;
pub const ROW_RADIUS: u8 = 8;

/// Font family containing Phosphor filled icons.
pub fn icon_fill_family() -> FontFamily {
    FontFamily::Name("icon_fill".into())
}

/// Real SemiBold sans-serif font family (falls back to Regular when unavailable).
pub fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// Real Bold sans-serif font family (falls back to Regular when unavailable).
pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// Styled heading / section title using the true Bold typeface.
pub fn bold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .family(bold_family())
        .size(size)
        .color(color)
}

/// Styled song/card title using the true SemiBold typeface.
pub fn semibold_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .family(semibold_family())
        .size(size)
        .color(color)
}

/// Subtle hairline border used sparingly on panels and modal frames.
pub fn hairline_stroke() -> Stroke {
    Stroke::new(1.0_f32, HAIRLINE)
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx, false);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = MODAL_BG;
    v.extreme_bg_color = Color32::from_rgb(0x16, 0x16, 0x1a);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::NONE;
    v.hyperlink_color = ACCENT;
    v.widgets.noninteractive.bg_stroke = hairline_stroke();
    v.widgets.inactive.weak_bg_fill = SURFACE;
    v.widgets.inactive.bg_fill = Color32::from_rgb(0x3a, 0x3a, 0x42);
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x1e);
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 0x26);
    v.widgets.active.bg_stroke = Stroke::NONE;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
        s.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::new(22.0, bold_family()),
        );
    });
}

/// Loads system Noto Sans weights (Regular, SemiBold, Bold) plus Phosphor icons.
/// Noto Sans CJK (~30 MB) is deferred until CJK characters appear.
fn install_fonts(ctx: &egui::Context, with_cjk: bool) {
    const REGULAR: &[&str] = &[
        "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
    ];
    const SEMIBOLD: &[&str] = &[
        "/usr/share/fonts/google-noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/google-noto/NotoSans-Medium.ttf",
        "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
        "C:\\Windows\\Fonts\\seguisb.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
    ];
    const BOLD: &[&str] = &[
        "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "C:\\Windows\\Fonts\\segoeuib.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
    ];
    const CJK: &[&str] = &[
        "/usr/share/fonts/google-noto-sans-cjk-vf-fonts/NotoSansCJK-VF.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "C:\\Windows\\Fonts\\msyh.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];

    let mut fonts = FontDefinitions::default();
    let has_reg = load_font_data(&mut fonts, "main_regular", REGULAR);
    let has_sb = load_font_data(&mut fonts, "main_semibold", SEMIBOLD);
    let has_bold = load_font_data(&mut fonts, "main_bold", BOLD);
    let has_cjk = with_cjk && load_font_data(&mut fonts, "cjk", CJK);

    egui_phosphor::add_to_fonts(&mut fonts, Variant::Regular);
    fonts
        .font_data
        .insert("phosphor_fill".into(), Arc::new(Variant::Fill.font_data()));

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    if has_reg {
        prop.insert(0, "main_regular".into());
    }
    if has_cjk {
        prop.push("cjk".into());
    }

    let mut sb_chain = Vec::new();
    if has_sb {
        sb_chain.push("main_semibold".into());
    }
    if has_reg {
        sb_chain.push("main_regular".into());
    }
    sb_chain.push("phosphor".into());
    if has_cjk {
        sb_chain.push("cjk".into());
    }
    fonts.families.insert(semibold_family(), sb_chain);

    let mut bold_chain = Vec::new();
    if has_bold {
        bold_chain.push("main_bold".into());
    } else if has_sb {
        bold_chain.push("main_semibold".into());
    }
    if has_reg {
        bold_chain.push("main_regular".into());
    }
    bold_chain.push("phosphor".into());
    if has_cjk {
        bold_chain.push("cjk".into());
    }
    fonts.families.insert(bold_family(), bold_chain);

    let mut fill_chain = vec!["phosphor_fill".into()];
    if has_reg {
        fill_chain.push("main_regular".into());
    }
    fonts.families.insert(icon_fill_family(), fill_chain);

    ctx.set_fonts(fonts);
}

fn load_font_data(fonts: &mut FontDefinitions, name: &str, paths: &[&str]) -> bool {
    let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) else {
        return false;
    };
    fonts
        .font_data
        .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
    true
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
