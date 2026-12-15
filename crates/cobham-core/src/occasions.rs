//! Seasonal & Holiday Atmosphere Engine with zero-dependency Vietnamese Lunar
//! Calendar (Hồ Ngọc Đức astronomical algorithm, UTC+7).
//!
//! Shared as the single source of truth across Desktop (`egui`), iOS (`SwiftUI`),
//! and Android (`Jetpack Compose`) so all platforms detect Tết Nguyên Đán, Trung Thu,
//! Giỗ Tổ Hùng Vương, Vietnamese Teachers' Day (20/11), Women's Day (8/3 & 20/10),
//! National Holidays, Christmas, Valentine, Halloween, New Year, 4 Seasons, and
//! the user's local Birthday with identical particle & palette metadata.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::themes::LocalizedText;

/// Vietnamese local timezone offset (+7 hours) used for canonical Âm lịch calculations.
pub const VN_TIMEZONE_HOURS: f64 = 7.0;

/// Lunar calendar date computed for UTC+7 (Vietnam).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LunarDate {
    pub day: u8,
    pub month: u8,
    pub year: i32,
    pub is_leap: bool,
}

/// Visual category of an occasion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OccasionKind {
    Birthday,
    Holiday,
    Season,
}

/// Particle renderer shape family drawn natively by Desktop `egui`, iOS `Canvas`, and Android `Canvas`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleKind {
    /// Golden mai + pink peach blossoms for Tết Nguyên Đán.
    PetalsTet,
    /// Soft pink cherry blossoms for Spring.
    PetalsSakura,
    /// Gentle rose petals for 8/3 & 20/10.
    PetalsRose,
    /// Shimmering warm sunbeams & coastal bokeh for Summer.
    Sunbeams,
    /// Swirling golden & crimson autumn leaves.
    AutumnLeaves,
    /// Multi-depth soft snowflakes for Winter & Christmas.
    Snowflakes,
    /// Soft floating translucent hearts for Valentine's Day.
    Hearts,
    /// Glowing warm lanterns & starlight for Mid-Autumn & Hùng Kings.
    Lanterns,
    /// Celebratory multicolored confetti for Birthday & New Year.
    Confetti,
    /// Soft starlight bursts for National Holidays & New Year.
    Fireworks,
    /// Warm golden sunflower petals for Vietnamese Teachers' Day (20/11).
    Sunflowers,
    /// Drifting amber-violet fireflies for Halloween.
    Fireflies,
}

/// User preference controlling how seasonal & holiday effects activate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeasonalMode {
    /// Automatically detects user birthday, VN lunar/solar holidays, or current season.
    #[default]
    Auto,
    /// Pins a user-selected season or holiday year-round (also used for live preview).
    Manual,
    /// Completely disables all seasonal overlays and banners.
    Off,
}

impl SeasonalMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "manual" => Self::Manual,
            "off" | "none" | "disabled" => Self::Off,
            _ => Self::Auto,
        }
    }
}

/// Visual intensity scaling particle density & opacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectIntensity {
    Subtle,
    #[default]
    Medium,
    Vivid,
}

impl EffectIntensity {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "subtle" | "low" => Self::Subtle,
            "vivid" | "high" => Self::Vivid,
            _ => Self::Medium,
        }
    }

    /// Suggested particle count cap scaled for 60-120fps low-power rendering.
    pub const fn max_particles(self) -> u32 {
        match self {
            Self::Subtle => 16,
            Self::Medium => 28,
            Self::Vivid => 42,
        }
    }

    pub const fn opacity_scale(self) -> f32 {
        match self {
            Self::Subtle => 0.65,
            Self::Medium => 1.0,
            Self::Vivid => 1.25,
        }
    }
}

/// Complete visual & localized specification for an active season or holiday.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OccasionSpec {
    pub id: String,
    pub kind: OccasionKind,
    pub particle_kind: ParticleKind,
    pub emoji: String,
    pub colors_hex: Vec<String>,
    pub accent_tint_hex: String,
    pub banner_bg_hex: String,
    pub default_density: f32,
    pub drift_speed: f32,
    pub sway_amplitude: f32,
    pub show_greeting_banner: bool,
    pub name: LocalizedText,
    pub greeting: LocalizedText,
}

/// Resolved response combining the active occasion (if any) and computed Vietnamese Lunar date.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveOccasionResult {
    pub occasion: Option<OccasionSpec>,
    pub lunar: LunarDate,
}

// ---------------------------------------------------------------------------
// Vietnamese Lunar Calendar (Hồ Ngọc Đức Astronomical Algorithm, UTC+7)
// Reference: Ho Ngoc Duc's public-domain Vietnamese lunar calendar formulas.
// ---------------------------------------------------------------------------

fn jd_from_date(dd: i32, mm: i32, yy: i32) -> i32 {
    let a = (14 - mm) / 12;
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let mut jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2_299_161 {
        jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083;
    }
    jd
}

fn new_moon_julian_day(k: i32) -> f64 {
    let kf = f64::from(k);
    let t = kf / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let mut jd1 = 2_415_020.759_33 + 29.530_588_68 * kf + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.000_33 * ((166.56 + 132.87 * t - 0.009_173 * t2) * dr).sin();
    let m = 359.224_2 + 29.105_356_08 * kf - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.025_3 + 385.816_918_06 * kf + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.296_4 + 390.670_506_46 * kf - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let mut c1 = (0.173_4 - 0.000_393 * t) * (m * dr).sin() + 0.002_1 * (2.0 * dr * m).sin();
    c1 = c1 - 0.406_8 * (mpr * dr).sin() + 0.016_1 * (dr * 2.0 * mpr).sin();
    c1 -= 0.000_4 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.010_4 * (dr * 2.0 * f).sin() - 0.005_1 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.007_4 * (dr * (m - mpr)).sin() + 0.000_4 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.000_4 * (dr * (2.0 * f - m)).sin() - 0.000_6 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.001_0 * (dr * (2.0 * f - mpr)).sin() + 0.000_5 * (dr * (2.0 * mpr + m)).sin();
    let delta_t = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };
    jd1 + c1 - delta_t
}

fn get_new_moon_day(k: i32, tz: f64) -> i32 {
    (new_moon_julian_day(k) + 0.5 + tz / 24.0).floor() as i32
}

fn sun_longitude_sector(day_number: i32, tz: f64) -> i32 {
    let jdn = f64::from(day_number) - 0.5 - tz / 24.0;
    let t = (jdn - 2_451_545.0) / 36_525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.529_10 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let mut dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (dr * m).sin();
    dl += (0.019_993 - 0.000_101 * t) * (dr * 2.0 * m).sin() + 0.000_290 * (dr * 3.0 * m).sin();
    let mut l = (l0 + dl) * dr;
    l -= PI * 2.0 * (l / (PI * 2.0)).floor();
    (l / PI * 6.0).floor() as i32
}

fn get_lunar_month11(yy: i32, tz: f64) -> i32 {
    let off = jd_from_date(31, 12, yy) - 2_415_021;
    let k = (f64::from(off) / 29.530_588_853).floor() as i32;
    let mut nm = get_new_moon_day(k, tz);
    let sun_long = sun_longitude_sector(nm, tz);
    if sun_long >= 9 {
        nm = get_new_moon_day(k - 1, tz);
    }
    nm
}

fn get_leap_month_offset(a11: i32, tz: f64) -> i32 {
    let k = ((f64::from(a11) - 2_415_021.076_998_695) / 29.530_588_853 + 0.5).floor() as i32;
    let mut i = 1;
    let mut arc = sun_longitude_sector(get_new_moon_day(k + i, tz), tz);
    loop {
        let last = arc;
        i += 1;
        arc = sun_longitude_sector(get_new_moon_day(k + i, tz), tz);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

/// Converts a Gregorian solar date `(year, month, day)` to the official Vietnamese
/// Lunar date (`UTC+7`).
pub fn solar_to_lunar_vn(year: i32, month: u8, day: u8) -> LunarDate {
    let dd = i32::from(day.clamp(1, 31));
    let mm = i32::from(month.clamp(1, 12));
    let tz = VN_TIMEZONE_HOURS;

    let day_number = jd_from_date(dd, mm, year);
    let k = ((f64::from(day_number) - 2_415_021.076_998_695) / 29.530_588_853).floor() as i32;
    let mut month_start = get_new_moon_day(k + 1, tz);
    if month_start > day_number {
        month_start = get_new_moon_day(k, tz);
    }

    let mut a11 = get_lunar_month11(year, tz);
    let mut b11 = a11;
    let lunar_year;
    if a11 >= month_start {
        lunar_year = year;
        a11 = get_lunar_month11(year - 1, tz);
    } else {
        lunar_year = year + 1;
        b11 = get_lunar_month11(year + 1, tz);
    }

    let lunar_day = (day_number - month_start + 1) as u8;
    let diff = ((f64::from(month_start - a11)) / 29.0).floor() as i32;
    let mut lunar_leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_month_diff = get_leap_month_offset(a11, tz);
        if diff >= leap_month_diff {
            lunar_month = diff + 10;
            if diff == leap_month_diff {
                lunar_leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    let final_year = if lunar_month >= 11 && diff < 4 {
        lunar_year - 1
    } else {
        lunar_year
    };

    LunarDate {
        day: lunar_day,
        month: lunar_month as u8,
        year: final_year,
        is_leap: lunar_leap,
    }
}

// ---------------------------------------------------------------------------
// Authoritative Occasion Catalog (Seasons + Holidays + User Birthday)
// ---------------------------------------------------------------------------

/// Returns the complete list of 15 built-in seasonal & holiday atmospheres.
pub fn occasion_catalog() -> Vec<OccasionSpec> {
    vec![
        // --- Personal ---
        OccasionSpec {
            id: "birthday".into(),
            kind: OccasionKind::Birthday,
            particle_kind: ParticleKind::Confetti,
            emoji: "🎂".into(),
            colors_hex: vec![
                "#FF4D8D".into(),
                "#FFD166".into(),
                "#06D6A0".into(),
                "#4CC9F0".into(),
            ],
            accent_tint_hex: "#FF4D8D".into(),
            banner_bg_hex: "#38182C".into(),
            default_density: 0.90,
            drift_speed: 1.05,
            sway_amplitude: 1.4,
            show_greeting_banner: true,
            name: LocalizedText::new("Birthday", "Sinh nhật", "生日快乐", "生日快樂"),
            greeting: LocalizedText::new(
                "Happy Birthday! Wishing you a day filled with your favorite music.",
                "Chúc mừng sinh nhật! Chúc bạn một ngày thật rực rỡ cùng những giai điệu yêu thích.",
                "生日快乐！愿你度过充满美妙音乐的闪耀一天。",
                "生日快樂！願你度過充滿美妙音樂的閃耀一天。",
            ),
        },
        // --- Vietnamese Lunar Holidays ---
        OccasionSpec {
            id: "tet".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::PetalsTet,
            emoji: "🧧".into(),
            colors_hex: vec![
                "#FACC15".into(),
                "#FDE047".into(),
                "#FF7AA2".into(),
                "#EF4444".into(),
            ],
            accent_tint_hex: "#E11D48".into(),
            banner_bg_hex: "#3D1216".into(),
            default_density: 0.82,
            drift_speed: 0.72,
            sway_amplitude: 1.6,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "Lunar New Year (Tết)",
                "Tết Nguyên Đán",
                "农历新年",
                "農曆新年",
            ),
            greeting: LocalizedText::new(
                "Happy Lunar New Year! Wishing you peace, luck, and joyful melodies.",
                "Chúc Mừng Năm Mới! An khang thịnh vượng, vạn sự như ý.",
                "新春快乐！祝您万事如意，岁岁欢歌。",
                "新春快樂！祝您萬事如意，歲歲歡歌。",
            ),
        },
        OccasionSpec {
            id: "mid_autumn".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Lanterns,
            emoji: "🏮".into(),
            colors_hex: vec![
                "#FBBF24".into(),
                "#F59E0B".into(),
                "#FB7185".into(),
                "#FEF08A".into(),
            ],
            accent_tint_hex: "#F59E0B".into(),
            banner_bg_hex: "#2F1D0E".into(),
            default_density: 0.62,
            drift_speed: 0.48,
            sway_amplitude: 1.1,
            show_greeting_banner: true,
            name: LocalizedText::new("Mid-Autumn Festival", "Tết Trung Thu", "中秋节", "中秋節"),
            greeting: LocalizedText::new(
                "Happy Mid-Autumn Festival! Enjoy warm lantern lights and moonlight tunes.",
                "Chúc Tết Trung Thu đoàn viên ấm áp dưới ánh trăng rằm!",
                "中秋快乐！愿月圆人圆，佳曲相伴。",
                "中秋快樂！願月圓人圓，佳曲相伴。",
            ),
        },
        OccasionSpec {
            id: "hung_kings".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Lanterns,
            emoji: "🪷".into(),
            colors_hex: vec!["#FBBF24".into(), "#F472B6".into(), "#FDE68A".into()],
            accent_tint_hex: "#D97706".into(),
            banner_bg_hex: "#2E1C10".into(),
            default_density: 0.50,
            drift_speed: 0.45,
            sway_amplitude: 0.9,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "Hùng Kings' Festival",
                "Giỗ Tổ Hùng Vương (10/3 ÂL)",
                "雄王祭祖节",
                "雄王祭祖節",
            ),
            greeting: LocalizedText::new(
                "Commemorating Hùng Kings' Festival (10th day of 3rd Lunar Month).",
                "Hướng về cội nguồn — Giỗ Tổ Hùng Vương mùng 10 tháng 3 Âm lịch.",
                "缅怀先祖，雄王祭祖节安康。",
                "緬懷先祖，雄王祭祖節安康。",
            ),
        },
        // --- Vietnamese & International Solar Holidays ---
        OccasionSpec {
            id: "new_year".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Fireworks,
            emoji: "🎆".into(),
            colors_hex: vec![
                "#FDE047".into(),
                "#38BDF8".into(),
                "#F472B6".into(),
                "#FFFFFF".into(),
            ],
            accent_tint_hex: "#FACC15".into(),
            banner_bg_hex: "#1C1B36".into(),
            default_density: 0.80,
            drift_speed: 0.95,
            sway_amplitude: 1.0,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "New Year's Day",
                "Năm mới Dương lịch",
                "元旦新年",
                "元旦新年",
            ),
            greeting: LocalizedText::new(
                "Happy New Year! Here is to another year of great music.",
                "Chúc mừng năm mới! Chúc bạn một năm tràn đầy cảm hứng âm nhạc.",
                "新年快乐！愿新的一年好歌不断。",
                "新年快樂！願新的一年好歌不斷。",
            ),
        },
        OccasionSpec {
            id: "valentine".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Hearts,
            emoji: "💖".into(),
            colors_hex: vec!["#FB7185".into(), "#F43F5E".into(), "#F9A8D4".into()],
            accent_tint_hex: "#F43F5E".into(),
            banner_bg_hex: "#381423".into(),
            default_density: 0.65,
            drift_speed: 0.55,
            sway_amplitude: 1.3,
            show_greeting_banner: true,
            name: LocalizedText::new("Valentine's Day", "Lễ Tình Nhân (14/2)", "情人节", "情人節"),
            greeting: LocalizedText::new(
                "Happy Valentine's Day! Set the mood with your favorite love songs.",
                "Chúc Lễ Tình Nhân 14/2 ngọt ngào bên những bản tình ca yêu thích.",
                "情人节快乐！愿动人情歌陪伴甜蜜时光。",
                "情人節快樂！願動人情歌陪伴甜蜜時光。",
            ),
        },
        OccasionSpec {
            id: "womens_day".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::PetalsRose,
            emoji: "🌹".into(),
            colors_hex: vec![
                "#FB7185".into(),
                "#F472B6".into(),
                "#FDA4AF".into(),
                "#FECDD3".into(),
            ],
            accent_tint_hex: "#EC4899".into(),
            banner_bg_hex: "#361628".into(),
            default_density: 0.72,
            drift_speed: 0.62,
            sway_amplitude: 1.5,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "Women's Day (8/3 & 20/10)",
                "Ngày Phụ Nữ (8/3 & 20/10)",
                "妇女节",
                "婦女節",
            ),
            greeting: LocalizedText::new(
                "Happy Women's Day! Wishing you radiance, joy, and sweet melodies.",
                "Chúc mừng Ngày Phụ Nữ! Chúc một nửa thế giới luôn rạng rỡ và hạnh phúc.",
                "节日快乐！愿温柔与欢歌常伴左右。",
                "節日快樂！願溫柔與歡歌常伴左右。",
            ),
        },
        OccasionSpec {
            id: "national_day".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Fireworks,
            emoji: "⭐".into(),
            colors_hex: vec!["#FACC15".into(), "#EF4444".into(), "#FDE047".into()],
            accent_tint_hex: "#EF4444".into(),
            banner_bg_hex: "#3B1214".into(),
            default_density: 0.72,
            drift_speed: 0.85,
            sway_amplitude: 0.9,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "National Holiday (30/4 & 2/9)",
                "Ngày Lễ Lớn (30/4 & 2/9)",
                "国庆纪念日",
                "國慶紀念日",
            ),
            greeting: LocalizedText::new(
                "Happy Holiday! Enjoy relaxing music on your well-deserved break.",
                "Chúc kỳ nghỉ lễ vui vẻ, bình an bên gia đình và âm nhạc!",
                "祝您假期愉快，音乐相伴！",
                "祝您假期愉快，音樂相伴！",
            ),
        },
        OccasionSpec {
            id: "halloween".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Fireflies,
            emoji: "🎃".into(),
            colors_hex: vec!["#FB923C".into(), "#A855F7".into(), "#FACC15".into()],
            accent_tint_hex: "#F97316".into(),
            banner_bg_hex: "#261433".into(),
            default_density: 0.68,
            drift_speed: 0.58,
            sway_amplitude: 1.4,
            show_greeting_banner: true,
            name: LocalizedText::new("Halloween (31/10)", "Halloween (31/10)", "万圣节", "萬聖節"),
            greeting: LocalizedText::new(
                "Happy Halloween! Drift into an atmospheric night playlist.",
                "Halloween vui vẻ! Bật ngay một playlist ma mị cho đêm 31/10.",
                "万圣节快乐！来点神秘氛围歌单吧。",
                "萬聖節快樂！來點神秘氛圍歌單吧。",
            ),
        },
        OccasionSpec {
            id: "teachers_day".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Sunflowers,
            emoji: "🌻".into(),
            colors_hex: vec![
                "#FACC15".into(),
                "#F59E0B".into(),
                "#FDE68A".into(),
                "#FB923C".into(),
            ],
            accent_tint_hex: "#F59E0B".into(),
            banner_bg_hex: "#30220E".into(),
            default_density: 0.72,
            drift_speed: 0.60,
            sway_amplitude: 1.45,
            show_greeting_banner: true,
            name: LocalizedText::new(
                "Teachers' Day (20/11)",
                "Ngày Nhà Giáo Việt Nam (20/11)",
                "越南教师节 (11/20)",
                "越南教師節 (11/20)",
            ),
            greeting: LocalizedText::new(
                "Happy Vietnamese Teachers' Day (20/11)! Gratitude to every inspiring mentor.",
                "Chúc mừng Ngày Nhà Giáo Việt Nam 20/11! Kính chúc quý Thầy Cô luôn mạnh khỏe và hạnh phúc.",
                "祝各位老师教师节快乐，桃李满天下！",
                "祝各位老師教師節快樂，桃李滿天下！",
            ),
        },
        OccasionSpec {
            id: "christmas".into(),
            kind: OccasionKind::Holiday,
            particle_kind: ParticleKind::Snowflakes,
            emoji: "🎄".into(),
            colors_hex: vec![
                "#FFFFFF".into(),
                "#BAE6FD".into(),
                "#FCA5A5".into(),
                "#FDE047".into(),
            ],
            accent_tint_hex: "#EF4444".into(),
            banner_bg_hex: "#162A24".into(),
            default_density: 0.85,
            drift_speed: 0.68,
            sway_amplitude: 1.35,
            show_greeting_banner: true,
            name: LocalizedText::new("Christmas", "Giáng Sinh", "圣诞节", "聖誕節"),
            greeting: LocalizedText::new(
                "Merry Christmas! Stay warm with cozy winter & holiday classics.",
                "Giáng Sinh an lành! Thưởng thức những bản nhạc mùa đông thật ấm áp.",
                "圣诞快乐！愿冬日旋律温暖相伴。",
                "聖誕快樂！願冬日旋律溫暖相伴。",
            ),
        },
        // --- Four Seasons ---
        OccasionSpec {
            id: "spring".into(),
            kind: OccasionKind::Season,
            particle_kind: ParticleKind::PetalsSakura,
            emoji: "🌸".into(),
            colors_hex: vec!["#F9A8D4".into(), "#FBCFE8".into(), "#FDA4AF".into()],
            accent_tint_hex: "#F472B6".into(),
            banner_bg_hex: "#2D1825".into(),
            default_density: 0.62,
            drift_speed: 0.58,
            sway_amplitude: 1.5,
            show_greeting_banner: false,
            name: LocalizedText::new("Spring", "Mùa Xuân", "春季", "春季"),
            greeting: LocalizedText::new(
                "Spring breeze & drifting sakura blossoms.",
                "Gió xuân dịu nhẹ cùng cánh hoa đào rơi.",
                "春风轻拂，樱花飘落。",
                "春風輕拂，櫻花飄落。",
            ),
        },
        OccasionSpec {
            id: "summer".into(),
            kind: OccasionKind::Season,
            particle_kind: ParticleKind::Sunbeams,
            emoji: "☀️".into(),
            colors_hex: vec!["#FDE047".into(), "#38BDF8".into(), "#7DD3FC".into()],
            accent_tint_hex: "#0EA5E9".into(),
            banner_bg_hex: "#0E2538".into(),
            default_density: 0.52,
            drift_speed: 0.42,
            sway_amplitude: 0.8,
            show_greeting_banner: false,
            name: LocalizedText::new("Summer", "Mùa Hạ", "夏季", "夏季"),
            greeting: LocalizedText::new(
                "Sunlit coastal shimmer & warm summer vibes.",
                "Ánh nắng vàng rực rỡ và làn gió biển mùa hạ.",
                "夏日阳光与清凉海风。",
                "夏日陽光與清涼海風。",
            ),
        },
        OccasionSpec {
            id: "autumn".into(),
            kind: OccasionKind::Season,
            particle_kind: ParticleKind::AutumnLeaves,
            emoji: "🍁".into(),
            colors_hex: vec![
                "#F97316".into(),
                "#F59E0B".into(),
                "#DC2626".into(),
                "#FBBF24".into(),
            ],
            accent_tint_hex: "#EA580C".into(),
            banner_bg_hex: "#2E1A10".into(),
            default_density: 0.64,
            drift_speed: 0.66,
            sway_amplitude: 1.75,
            show_greeting_banner: false,
            name: LocalizedText::new("Autumn", "Mùa Thu", "秋季", "秋季"),
            greeting: LocalizedText::new(
                "Golden amber foliage drifting in the autumn wind.",
                "Lá thu vàng rơi nhẹ trong làn gió hổ phách ấm áp.",
                "秋风渐起，枫叶金黄飘落。",
                "秋風漸起，楓葉金黃飄落。",
            ),
        },
        OccasionSpec {
            id: "winter".into(),
            kind: OccasionKind::Season,
            particle_kind: ParticleKind::Snowflakes,
            emoji: "❄️".into(),
            colors_hex: vec!["#FFFFFF".into(), "#E0F2FE".into(), "#BAE6FD".into()],
            accent_tint_hex: "#38BDF8".into(),
            banner_bg_hex: "#101E2E".into(),
            default_density: 0.72,
            drift_speed: 0.62,
            sway_amplitude: 1.25,
            show_greeting_banner: false,
            name: LocalizedText::new("Winter", "Mùa Đông", "冬季", "冬季"),
            greeting: LocalizedText::new(
                "Soft drifting snowfall for cozy winter listening.",
                "Tuyết đông rơi êm dịu cho những bản nhạc ấm lòng.",
                "冬日轻雪缓缓飘落。",
                "冬日輕雪緩緩飄落。",
            ),
        },
    ]
}

/// Finds an occasion by its canonical `id`.
pub fn occasion_by_id(id: &str) -> Option<OccasionSpec> {
    occasion_catalog().into_iter().find(|o| o.id == id)
}

/// Deterministic occasion resolver shared identically across Desktop, iOS, and Android.
///
/// Priority in `SeasonalMode::Auto`:
/// 1. User Birthday (`birthday_month` / `birthday_day` > 0 and matching solar date)
/// 2. Vietnamese Lunar holidays (Tết 26/12–7/1 ÂL, Giỗ Tổ 10/3 ÂL, Trung Thu 13–15/8 ÂL)
/// 3. Vietnamese & International Solar holidays (New Year, Valentine, 8/3 & 20/10, 30/4–1/5 & 2/9,
///    Halloween 30–31/10, Teachers' Day 19–20/11, Christmas 20–26/12)
/// 4. Meteorological Four Seasons fallback (Spring Feb–Apr, Summer May–Jul, Autumn Aug–Oct, Winter Nov–Jan)
pub fn resolve_active_occasion(
    year: i32,
    month: u8,
    day: u8,
    mode: SeasonalMode,
    manual_id: &str,
    birthday_month: u8,
    birthday_day: u8,
) -> ActiveOccasionResult {
    let lunar = solar_to_lunar_vn(year, month, day);
    let occasion = match mode {
        SeasonalMode::Off => None,
        SeasonalMode::Manual => {
            let trimmed = manual_id.trim();
            if trimmed.is_empty() || trimmed == "none" || trimmed == "off" {
                None
            } else {
                occasion_by_id(trimmed)
            }
        }
        SeasonalMode::Auto => {
            let id = detect_auto_occasion_id(month, day, lunar, birthday_month, birthday_day);
            occasion_by_id(id)
        }
    };
    ActiveOccasionResult { occasion, lunar }
}

fn detect_auto_occasion_id(
    month: u8,
    day: u8,
    lunar: LunarDate,
    birthday_month: u8,
    birthday_day: u8,
) -> &'static str {
    // 1. User Birthday takes top priority on the user's special day.
    if (1..=12).contains(&birthday_month)
        && (1..=31).contains(&birthday_day)
        && month == birthday_month
        && day == birthday_day
    {
        return "birthday";
    }

    // 2. Vietnamese Lunar Holidays (non-leap months).
    if !lunar.is_leap {
        if (lunar.month == 12 && lunar.day >= 26) || (lunar.month == 1 && lunar.day <= 7) {
            return "tet";
        }
        if lunar.month == 3 && lunar.day == 10 {
            return "hung_kings";
        }
        if lunar.month == 8 && (13..=15).contains(&lunar.day) {
            return "mid_autumn";
        }
    }

    // 3. Vietnamese & International Solar Holidays.
    match (month, day) {
        (12, 31) | (1, 1..=2) => "new_year",
        (2, 14) => "valentine",
        (3, 8) | (10, 20) => "womens_day",
        (4, 30) | (5, 1) | (9, 2) => "national_day",
        (10, 30..=31) => "halloween",
        (11, 19..=20) => "teachers_day",
        (12, 20..=26) => "christmas",
        // 4. Four Seasons fallback.
        (2..=4, _) => "spring",
        (5..=7, _) => "summer",
        (8..=10, _) => "autumn",
        _ => "winter",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_lunar_calendar_matches_official_tet_and_mid_autumn_dates() {
        // Tết Giáp Thìn: 2024-02-10 == 1/1/2024 ÂL
        let tet_2024 = solar_to_lunar_vn(2024, 2, 10);
        assert_eq!(
            (
                tet_2024.day,
                tet_2024.month,
                tet_2024.year,
                tet_2024.is_leap
            ),
            (1, 1, 2024, false)
        );

        // Tết Ất Tỵ: 2025-01-29 == 1/1/2025 ÂL
        let tet_2025 = solar_to_lunar_vn(2025, 1, 29);
        assert_eq!(
            (
                tet_2025.day,
                tet_2025.month,
                tet_2025.year,
                tet_2025.is_leap
            ),
            (1, 1, 2025, false)
        );

        // Tết Bính Ngọ: 2026-02-17 == 1/1/2026 ÂL
        let tet_2026 = solar_to_lunar_vn(2026, 2, 17);
        assert_eq!(
            (
                tet_2026.day,
                tet_2026.month,
                tet_2026.year,
                tet_2026.is_leap
            ),
            (1, 1, 2026, false)
        );

        // Trung Thu 2026: 2026-09-25 == 15/8/2026 ÂL
        let trung_thu_2026 = solar_to_lunar_vn(2026, 9, 25);
        assert_eq!(
            (
                trung_thu_2026.day,
                trung_thu_2026.month,
                trung_thu_2026.year
            ),
            (15, 8, 2026)
        );

        // Tết Đinh Mùi: 2027-02-06 == 1/1/2027 ÂL
        let tet_2027 = solar_to_lunar_vn(2027, 2, 6);
        assert_eq!((tet_2027.day, tet_2027.month, tet_2027.year), (1, 1, 2027));
    }

    #[test]
    fn resolves_birthday_holidays_and_seasons_with_exact_priority() {
        // Birthday beats Tết even if birthday falls on Mùng 1 Tết!
        let bday = resolve_active_occasion(2026, 2, 17, SeasonalMode::Auto, "", 2, 17);
        assert_eq!(bday.occasion.unwrap().id, "birthday");

        // Tết Nguyên Đán
        let tet = resolve_active_occasion(2026, 2, 17, SeasonalMode::Auto, "", 0, 0);
        assert_eq!(tet.occasion.unwrap().id, "tet");

        // Vietnamese Teachers' Day 20/11
        let teachers = resolve_active_occasion(2026, 11, 20, SeasonalMode::Auto, "", 0, 0);
        assert_eq!(teachers.occasion.unwrap().id, "teachers_day");

        // Vietnamese Women's Day 20/10 & 8/3
        assert_eq!(
            resolve_active_occasion(2026, 10, 20, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "womens_day"
        );
        assert_eq!(
            resolve_active_occasion(2026, 3, 8, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "womens_day"
        );

        // Christmas
        assert_eq!(
            resolve_active_occasion(2026, 12, 24, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "christmas"
        );

        // Regular four seasons fallback
        assert_eq!(
            resolve_active_occasion(2026, 3, 15, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "spring"
        );
        assert_eq!(
            resolve_active_occasion(2026, 6, 15, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "summer"
        );
        assert_eq!(
            resolve_active_occasion(2026, 9, 10, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "autumn"
        );
        assert_eq!(
            resolve_active_occasion(2026, 12, 15, SeasonalMode::Auto, "", 0, 0)
                .occasion
                .unwrap()
                .id,
            "winter"
        );

        // Manual override & Off
        assert_eq!(
            resolve_active_occasion(2026, 6, 15, SeasonalMode::Manual, "tet", 0, 0)
                .occasion
                .unwrap()
                .id,
            "tet"
        );
        assert!(
            resolve_active_occasion(2026, 2, 17, SeasonalMode::Off, "tet", 2, 17)
                .occasion
                .is_none()
        );
    }

    #[test]
    fn all_occasions_have_valid_hex_palettes_and_translations() {
        let all = occasion_catalog();
        assert_eq!(all.len(), 15);
        for o in &all {
            assert!(!o.colors_hex.is_empty());
            for h in o
                .colors_hex
                .iter()
                .chain([&o.accent_tint_hex, &o.banner_bg_hex])
            {
                assert_eq!(h.len(), 7, "bad hex {h} in {}", o.id);
                assert!(h.starts_with('#'));
                assert!(u32::from_str_radix(&h[1..], 16).is_ok());
            }
            assert!(!o.name.en.is_empty() && !o.name.vi.is_empty());
            assert!(!o.greeting.en.is_empty() && !o.greeting.vi.is_empty());
        }
    }
}
