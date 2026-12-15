//! Shared cross-platform theme presets, accent palettes, and Now Playing visual styles.
//!
//! Acts as the single source of truth for Mobile (iOS SwiftUI, Android Compose) and
//! companion Desktop styling metadata so every platform exposes identical preset IDs,
//! hex palettes, light/dark modes, glass parameters, and 4-locale localized labels.

use serde::{Deserialize, Serialize};

/// Localized text bundle across Cobham Music's 4 supported locales.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedText {
    pub en: String,
    pub vi: String,
    pub zh_hans: String,
    pub zh_hant: String,
}

impl LocalizedText {
    pub fn new(en: &str, vi: &str, zh_hans: &str, zh_hant: &str) -> Self {
        Self {
            en: en.to_owned(),
            vi: vi.to_owned(),
            zh_hans: zh_hans.to_owned(),
            zh_hant: zh_hant.to_owned(),
        }
    }

    /// Resolves the best string for a BCP-47 locale tag (`en`, `vi`, `zh-Hans`, `zh-Hant`).
    pub fn for_lang(&self, lang: &str) -> &str {
        let lower = lang.trim().to_ascii_lowercase();
        if lower == "vi" || lower.starts_with("vi-") {
            &self.vi
        } else if lower == "zh-tw" || lower == "zh-hant" || lower == "zh-hk" {
            &self.zh_hant
        } else if lower == "zh-cn" || lower == "zh-hans" || lower == "zh" {
            &self.zh_hans
        } else {
            &self.en
        }
    }
}

/// Visual presentation mode for the Now Playing cover & lyrics stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowPlayingStyle {
    /// Interactive 3-card cover swipe carousel (default).
    #[default]
    Carousel,
    /// Rotating vinyl disc cover with center spindle & groove rings.
    Vinyl,
    /// Edge-to-edge fullbleed artwork backdrop behind a soft readability scrim.
    Fullbleed,
    /// Compact artwork header emphasizing synced/glowing karaoke lyrics.
    LyricsFocus,
}

/// Curated visual theme preset spanning signature dark, frosted glass, artistic, OLED, and light modes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThemePresetSpec {
    pub id: String,
    pub category: String,
    pub is_light: bool,
    pub use_dynamic_cover_accent: bool,
    pub bg_hex: String,
    pub surface_hex: String,
    pub surface_elevated_hex: String,
    pub accent_hex: String,
    pub gradient_start_hex: String,
    pub gradient_end_hex: String,
    pub now_playing_style: NowPlayingStyle,
    pub glass_alpha: f32,
    pub lyric_glow: bool,
    pub card_radius: f32,
    pub name: LocalizedText,
    pub blurb: LocalizedText,
}

/// Named accent color option (including `dynamic_cover`, sampled live from album art).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccentPresetSpec {
    pub id: String,
    pub hex: String,
    pub is_dynamic: bool,
    pub name: LocalizedText,
}

/// Complete theme & accent catalog serialized across FFI/JNI/BoltFFI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThemeCatalogPayload {
    pub default_preset_id: String,
    pub presets: Vec<ThemePresetSpec>,
    pub accents: Vec<AccentPresetSpec>,
}

pub const DEFAULT_THEME_PRESET_ID: &str = "cobham_music";

/// Returns the authoritative cross-platform catalog of 14 theme presets and 8 accent presets.
pub fn theme_catalog() -> ThemeCatalogPayload {
    ThemeCatalogPayload {
        default_preset_id: DEFAULT_THEME_PRESET_ID.to_owned(),
        presets: vec![
            ThemePresetSpec {
                id: "cobham_music".into(),
                category: "signature".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#0E0E11".into(),
                surface_hex: "#1C1C21".into(),
                surface_elevated_hex: "#25252C".into(),
                accent_hex: "#FF4261".into(),
                gradient_start_hex: "#2E1A26".into(),
                gradient_end_hex: "#0E0E11".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.20,
                lyric_glow: false,
                card_radius: 14.0,
                name: LocalizedText::new(
                    "Cobham Music",
                    "Cobham Music",
                    "Cobham Music",
                    "Cobham Music",
                ),
                blurb: LocalizedText::new(
                    "Signature dark obsidian with ambient album-art tint.",
                    "Nền đen Obsidian đặc trưng kèm ánh màu động theo bìa nhạc.",
                    "经典黑曜石深色与专辑封面氛围光。",
                    "經典黑曜石深色與專輯封面氛圍光。",
                ),
            },
            ThemePresetSpec {
                id: "apple_music".into(),
                category: "glass".into(),
                is_light: false,
                use_dynamic_cover_accent: true,
                bg_hex: "#111015".into(),
                surface_hex: "#1E1C24".into(),
                surface_elevated_hex: "#2A2732".into(),
                accent_hex: "#FA2D48".into(),
                gradient_start_hex: "#3A1C2E".into(),
                gradient_end_hex: "#111015".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.42,
                lyric_glow: true,
                card_radius: 18.0,
                name: LocalizedText::new(
                    "Apple Music Glass",
                    "Apple Music Kính mờ",
                    "Apple Music 磨砂",
                    "Apple Music 磨砂",
                ),
                blurb: LocalizedText::new(
                    "Frosted translucent surfaces, glowing lyrics, and dynamic cover accent.",
                    "Bề mặt kính mờ sang trọng, lời phát sáng và màu nhấn theo bìa nhạc.",
                    "磨砂玻璃质感、发光歌词与封面动态主题色。",
                    "磨砂玻璃質感、發光歌詞與封面動態主題色。",
                ),
            },
            ThemePresetSpec {
                id: "glassy_blur".into(),
                category: "glass".into(),
                is_light: false,
                use_dynamic_cover_accent: true,
                bg_hex: "#0B0F1A".into(),
                surface_hex: "#162033".into(),
                surface_elevated_hex: "#1F2C45".into(),
                accent_hex: "#38B6FF".into(),
                gradient_start_hex: "#183354".into(),
                gradient_end_hex: "#0B0F1A".into(),
                now_playing_style: NowPlayingStyle::Fullbleed,
                glass_alpha: 0.55,
                lyric_glow: true,
                card_radius: 20.0,
                name: LocalizedText::new(
                    "Liquid Glass",
                    "Kính Lỏng (Liquid Glass)",
                    "液态玻璃",
                    "液態玻璃",
                ),
                blurb: LocalizedText::new(
                    "Deep frosted glass panes over fullbleed blurred cover art.",
                    "Lớp kính trong suốt mềm mại trên nền bìa đĩa tràn viền.",
                    "通透液态玻璃卡片叠加全屏模糊封面。",
                    "通透液態玻璃卡片疊加全螢幕模糊封面。",
                ),
            },
            ThemePresetSpec {
                id: "spinning_vinyl".into(),
                category: "artistic".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#120F0E".into(),
                surface_hex: "#211B19".into(),
                surface_elevated_hex: "#2D2522".into(),
                accent_hex: "#F59E0B".into(),
                gradient_start_hex: "#3B2818".into(),
                gradient_end_hex: "#120F0E".into(),
                now_playing_style: NowPlayingStyle::Vinyl,
                glass_alpha: 0.24,
                lyric_glow: false,
                card_radius: 16.0,
                name: LocalizedText::new("Spinning Vinyl", "Đĩa Than Xoay", "黑胶旋转", "黑膠旋轉"),
                blurb: LocalizedText::new(
                    "Warm analog lounge with a rotating vinyl record in Now Playing.",
                    "Không gian analog ấm áp với đĩa than tròn xoay theo nhạc.",
                    "温暖复古黑胶唱盘随播放缓缓旋转。",
                    "溫暖復古黑膠唱盤隨播放緩緩旋轉。",
                ),
            },
            ThemePresetSpec {
                id: "cover_fullbleed".into(),
                category: "artistic".into(),
                is_light: false,
                use_dynamic_cover_accent: true,
                bg_hex: "#0C0B0F".into(),
                surface_hex: "#1B1921".into(),
                surface_elevated_hex: "#26232F".into(),
                accent_hex: "#EC4899".into(),
                gradient_start_hex: "#3D1B36".into(),
                gradient_end_hex: "#0C0B0F".into(),
                now_playing_style: NowPlayingStyle::Fullbleed,
                glass_alpha: 0.32,
                lyric_glow: false,
                card_radius: 16.0,
                name: LocalizedText::new(
                    "Fullbleed Cover",
                    "Bìa Nhạc Tràn Viền",
                    "全屏封面",
                    "全螢幕封面",
                ),
                blurb: LocalizedText::new(
                    "Immersive edge-to-edge cover art backdrop behind a cinematic scrim.",
                    "Ảnh bìa tràn toàn màn hình cùng lớp tối chuyển sắc đậm chất điện ảnh.",
                    "沉浸式全屏封面背景搭配电影感渐变遮罩。",
                    "沉浸式全螢幕封面背景搭配電影感漸層遮罩。",
                ),
            },
            ThemePresetSpec {
                id: "lyric_glow".into(),
                category: "artistic".into(),
                is_light: false,
                use_dynamic_cover_accent: true,
                bg_hex: "#0A0917".into(),
                surface_hex: "#16142B".into(),
                surface_elevated_hex: "#211E3D".into(),
                accent_hex: "#A870FF".into(),
                gradient_start_hex: "#2A1B52".into(),
                gradient_end_hex: "#0A0917".into(),
                now_playing_style: NowPlayingStyle::LyricsFocus,
                glass_alpha: 0.35,
                lyric_glow: true,
                card_radius: 16.0,
                name: LocalizedText::new(
                    "Lyric Glow",
                    "Lời Nhạc Phát Sáng",
                    "炫彩歌词",
                    "炫彩歌詞",
                ),
                blurb: LocalizedText::new(
                    "Luminous karaoke lyric focus on a deep twilight stage.",
                    "Tập trung lời bài hát karaoke phát sáng nổi bật trên nền tím đêm.",
                    "深邃暮色舞台，突出发光卡拉OK逐行歌词。",
                    "深邃暮色舞台，突出發光卡拉OK逐行歌詞。",
                ),
            },
            ThemePresetSpec {
                id: "material_you".into(),
                category: "glass".into(),
                is_light: false,
                use_dynamic_cover_accent: true,
                bg_hex: "#101318".into(),
                surface_hex: "#1B2028".into(),
                surface_elevated_hex: "#242B36".into(),
                accent_hex: "#60A5FA".into(),
                gradient_start_hex: "#1E304A".into(),
                gradient_end_hex: "#101318".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.25,
                lyric_glow: false,
                card_radius: 22.0,
                name: LocalizedText::new(
                    "Material You",
                    "Material You Động",
                    "Material You 动态",
                    "Material You 動態",
                ),
                blurb: LocalizedText::new(
                    "Rounded expressive surfaces that harmonize with the playing track.",
                    "Bề mặt bo tròn hiện đại tự hòa sắc theo bài hát đang phát.",
                    "圆润灵动卡片，自动贴合当前曲目色调。",
                    "圓潤靈動卡片，自動貼合當前曲目色調。",
                ),
            },
            ThemePresetSpec {
                id: "spotify_bold".into(),
                category: "signature".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#121212".into(),
                surface_hex: "#1E1E1E".into(),
                surface_elevated_hex: "#2A2A2A".into(),
                accent_hex: "#1ED760".into(),
                gradient_start_hex: "#163824".into(),
                gradient_end_hex: "#121212".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.12,
                lyric_glow: false,
                card_radius: 12.0,
                name: LocalizedText::new(
                    "Emerald Bold",
                    "Xanh Ngọc Cá Tính",
                    "翡翠律动",
                    "翡翠律動",
                ),
                blurb: LocalizedText::new(
                    "Crisp charcoal matte surfaces paired with vibrant emerald accents.",
                    "Nền than lì sắc nét kết hợp màu nhấn xanh ngọc rực rỡ.",
                    "利落炭黑质感搭配鲜明翡翠绿强调色。",
                    "俐落炭黑質感搭配鮮明翡翠綠強調色。",
                ),
            },
            ThemePresetSpec {
                id: "midnight_neon".into(),
                category: "signature".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#080D1B".into(),
                surface_hex: "#111A30".into(),
                surface_elevated_hex: "#192645".into(),
                accent_hex: "#38BDF8".into(),
                gradient_start_hex: "#13294B".into(),
                gradient_end_hex: "#080D1B".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.30,
                lyric_glow: true,
                card_radius: 16.0,
                name: LocalizedText::new("Midnight Neon", "Đêm Xanh Neon", "午夜霓虹", "午夜霓虹"),
                blurb: LocalizedText::new(
                    "Deep midnight sapphire with crisp cyan neon highlights.",
                    "Sắc xanh sapphire sâu thẳm điểm xuyết ánh neon lam rực sáng.",
                    "深邃午夜蓝搭配清透青色霓虹高光。",
                    "深邃午夜藍搭配清透青色霓虹高光。",
                ),
            },
            ThemePresetSpec {
                id: "minimal_oled".into(),
                category: "minimal".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#000000".into(),
                surface_hex: "#111113".into(),
                surface_elevated_hex: "#1B1B1F".into(),
                accent_hex: "#FF4261".into(),
                gradient_start_hex: "#141418".into(),
                gradient_end_hex: "#000000".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.08,
                lyric_glow: false,
                card_radius: 12.0,
                name: LocalizedText::new("Pure OLED", "Đen Thuần OLED", "纯黑 OLED", "純黑 OLED"),
                blurb: LocalizedText::new(
                    "True pitch-black canvas designed for maximum contrast and battery life.",
                    "Nền đen tuyệt đối siêu tiết kiệm pin và độ tương phản tối đa.",
                    "纯粹全黑背景，极致省电与高对比度。",
                    "純粹全黑背景，極致省電與高對比度。",
                ),
            },
            ThemePresetSpec {
                id: "sakura_velvet".into(),
                category: "artistic".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#160D14".into(),
                surface_hex: "#251722".into(),
                surface_elevated_hex: "#33202F".into(),
                accent_hex: "#FF7EB6".into(),
                gradient_start_hex: "#451E37".into(),
                gradient_end_hex: "#160D14".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.30,
                lyric_glow: true,
                card_radius: 18.0,
                name: LocalizedText::new("Sakura Velvet", "Nhung Hoa Đào", "樱花丝绒", "櫻花絲絨"),
                blurb: LocalizedText::new(
                    "Velvety plum-rose backdrop with gentle sakura blossom highlights.",
                    "Nền mận tối êm dịu kết hợp sắc hồng hoa anh đào tinh tế.",
                    "丝绒梅子深底配柔和樱花粉点缀。",
                    "絲絨梅子深底配柔和櫻花粉點綴。",
                ),
            },
            ThemePresetSpec {
                id: "golden_amber".into(),
                category: "artistic".into(),
                is_light: false,
                use_dynamic_cover_accent: false,
                bg_hex: "#14100B".into(),
                surface_hex: "#221B13".into(),
                surface_elevated_hex: "#2E251A".into(),
                accent_hex: "#FBBF24".into(),
                gradient_start_hex: "#422E14".into(),
                gradient_end_hex: "#14100B".into(),
                now_playing_style: NowPlayingStyle::Vinyl,
                glass_alpha: 0.22,
                lyric_glow: false,
                card_radius: 14.0,
                name: LocalizedText::new(
                    "Studio Amber",
                    "Phòng Thu Hổ Phách",
                    "琥珀录音室",
                    "琥珀錄音室",
                ),
                blurb: LocalizedText::new(
                    "Warm hi-fi tube-amp glow with rich amber gold accents.",
                    "Ánh đèn phòng thu ấm áp cùng tông vàng hổ phách cổ điển.",
                    "温暖胆机质感与典雅琥珀金配色。",
                    "溫暖真空管質感與典雅琥珀金配色。",
                ),
            },
            ThemePresetSpec {
                id: "daylight_clean".into(),
                category: "light".into(),
                is_light: true,
                use_dynamic_cover_accent: false,
                bg_hex: "#F7F6FA".into(),
                surface_hex: "#FFFFFF".into(),
                surface_elevated_hex: "#EFEDF5".into(),
                accent_hex: "#E11D48".into(),
                gradient_start_hex: "#FDE4EC".into(),
                gradient_end_hex: "#F7F6FA".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.40,
                lyric_glow: false,
                card_radius: 16.0,
                name: LocalizedText::new(
                    "Daylight Clean",
                    "Ánh Sáng Ban Ngày",
                    "晴朗浅色",
                    "晴朗淺色",
                ),
                blurb: LocalizedText::new(
                    "Crisp bright surfaces with clean contrast for daytime listening.",
                    "Giao diện sáng trong trẻo, dễ đọc ngoài trời ban ngày.",
                    "清爽通透浅色模式，日间阅读更舒适。",
                    "清爽通透淺色模式，日間閱讀更舒適。",
                ),
            },
            ThemePresetSpec {
                id: "paper_pastel".into(),
                category: "light".into(),
                is_light: true,
                use_dynamic_cover_accent: true,
                bg_hex: "#FAF6F0".into(),
                surface_hex: "#FFFDF9".into(),
                surface_elevated_hex: "#F2EAE0".into(),
                accent_hex: "#D97706".into(),
                gradient_start_hex: "#F8E8D4".into(),
                gradient_end_hex: "#FAF6F0".into(),
                now_playing_style: NowPlayingStyle::Carousel,
                glass_alpha: 0.34,
                lyric_glow: false,
                card_radius: 18.0,
                name: LocalizedText::new("Warm Paper", "Giấy Kem Dịu Mắt", "暖纸柔光", "暖紙柔光"),
                blurb: LocalizedText::new(
                    "Soft eye-friendly cream light theme with dynamic artwork tint.",
                    "Nền giấy kem dịu mắt ban ngày, tự phối màu nhấn theo bìa nhạc.",
                    "护眼暖白米纸浅色，随封面自动调色。",
                    "護眼暖白米紙淺色，隨封面自動調色。",
                ),
            },
        ],
        accents: vec![
            AccentPresetSpec {
                id: "dynamic_cover".into(),
                hex: "#FF4261".into(),
                is_dynamic: true,
                name: LocalizedText::new("Dynamic Cover", "Theo bìa nhạc", "跟随封面", "跟隨封面"),
            },
            AccentPresetSpec {
                id: "crimson".into(),
                hex: "#FF4261".into(),
                is_dynamic: false,
                name: LocalizedText::new("Crimson", "Đỏ Hồng", "绯红", "緋紅"),
            },
            AccentPresetSpec {
                id: "ocean".into(),
                hex: "#339EFF".into(),
                is_dynamic: false,
                name: LocalizedText::new("Ocean", "Xanh Đại Dương", "海蓝", "海藍"),
            },
            AccentPresetSpec {
                id: "emerald".into(),
                hex: "#29CC85".into(),
                is_dynamic: false,
                name: LocalizedText::new("Emerald", "Xanh Ngọc", "翡翠", "翡翠"),
            },
            AccentPresetSpec {
                id: "amber".into(),
                hex: "#FFA82E".into(),
                is_dynamic: false,
                name: LocalizedText::new("Amber", "Vàng Hổ Phách", "琥珀", "琥珀"),
            },
            AccentPresetSpec {
                id: "violet".into(),
                hex: "#A870FF".into(),
                is_dynamic: false,
                name: LocalizedText::new("Violet", "Tím Oải Hương", "紫罗兰", "紫羅蘭"),
            },
            AccentPresetSpec {
                id: "sakura".into(),
                hex: "#FF7EB6".into(),
                is_dynamic: false,
                name: LocalizedText::new("Sakura", "Hồng Đào", "樱粉", "櫻粉"),
            },
            AccentPresetSpec {
                id: "gold".into(),
                hex: "#FACC15".into(),
                is_dynamic: false,
                name: LocalizedText::new("Festival Gold", "Vàng Mai Tết", "节庆金", "節慶金"),
            },
        ],
    }
}

/// Finds a theme preset by `id`, falling back to `cobham_music`.
pub fn preset_by_id(id: &str) -> ThemePresetSpec {
    let catalog = theme_catalog();
    catalog
        .presets
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .unwrap_or_else(|| catalog.presets[0].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_unique_valid_presets_including_light_vinyl_and_glass() {
        let cat = theme_catalog();
        assert_eq!(cat.presets.len(), 14);
        assert_eq!(cat.accents.len(), 8);

        let mut ids = HashSet::new();
        for p in &cat.presets {
            assert!(ids.insert(p.id.clone()), "duplicate preset {}", p.id);
            for hex in [
                &p.bg_hex,
                &p.surface_hex,
                &p.surface_elevated_hex,
                &p.accent_hex,
                &p.gradient_start_hex,
                &p.gradient_end_hex,
            ] {
                assert_eq!(hex.len(), 7, "bad hex {hex} in {}", p.id);
                assert!(hex.starts_with('#'));
                assert!(u32::from_str_radix(&hex[1..], 16).is_ok());
            }
            assert!(!p.name.en.is_empty() && !p.name.vi.is_empty());
            assert!(!p.blurb.en.is_empty() && !p.blurb.vi.is_empty());
        }

        assert!(cat.presets.iter().any(|p| p.is_light));
        assert!(
            cat.presets
                .iter()
                .any(|p| p.now_playing_style == NowPlayingStyle::Vinyl)
        );
        assert!(
            cat.presets
                .iter()
                .any(|p| p.now_playing_style == NowPlayingStyle::Fullbleed)
        );
        assert!(cat.accents.iter().any(|a| a.is_dynamic));
    }

    #[test]
    fn localized_text_selects_all_four_locales() {
        let t = LocalizedText::new("EN", "VI", "SC", "TC");
        assert_eq!(t.for_lang("vi-VN"), "VI");
        assert_eq!(t.for_lang("zh-Hans"), "SC");
        assert_eq!(t.for_lang("zh-TW"), "TC");
        assert_eq!(t.for_lang("en-US"), "EN");
    }
}
