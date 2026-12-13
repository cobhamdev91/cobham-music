//! Shared 10-band graphic/parametric equalizer and acoustic space catalog.
//!
//! Serves as the single source of truth for band centers, curated genre/studio/AutoEQ
//! curves, acoustic room/hall/karaoke space definitions, and biquad frequency response
//! plotting across iOS FFI and desktop clients.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const BAND_COUNT: usize = 10;
pub const BAND_FREQS: [f32; BAND_COUNT] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];
pub const BAND_LABELS: [&str; BAND_COUNT] = [
    "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];
pub const MIN_DB: f32 = -12.0;
pub const MAX_DB: f32 = 12.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum EqPreset {
    #[default]
    Flat,
    BassBoost,
    DeepBass,
    TrebleBoost,
    Vocal,
    Pop,
    Rock,
    Electronic,
    Acoustic,
    Classical,
    Jazz,
    HipHop,
    RnB,
    LateNight,
    StudioReference,
    KaraokeVocal,
    AirPodsPro,
    HarmanTarget,
    Custom,
}

impl EqPreset {
    pub const SELECTABLE: [Self; 18] = [
        Self::Flat,
        Self::BassBoost,
        Self::DeepBass,
        Self::TrebleBoost,
        Self::Vocal,
        Self::Pop,
        Self::Rock,
        Self::Electronic,
        Self::Acoustic,
        Self::Classical,
        Self::Jazz,
        Self::HipHop,
        Self::RnB,
        Self::LateNight,
        Self::StudioReference,
        Self::KaraokeVocal,
        Self::AirPodsPro,
        Self::HarmanTarget,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::BassBoost => "bass_boost",
            Self::DeepBass => "deep_bass",
            Self::TrebleBoost => "treble_boost",
            Self::Vocal => "vocal",
            Self::Pop => "pop",
            Self::Rock => "rock",
            Self::Electronic => "electronic",
            Self::Acoustic => "acoustic",
            Self::Classical => "classical",
            Self::Jazz => "jazz",
            Self::HipHop => "hip_hop",
            Self::RnB => "rnb",
            Self::LateNight => "late_night",
            Self::StudioReference => "studio_reference",
            Self::KaraokeVocal => "karaoke_vocal",
            Self::AirPodsPro => "airpods_pro",
            Self::HarmanTarget => "harman_target",
            Self::Custom => "custom",
        }
    }

    pub const fn category(self) -> &'static str {
        match self {
            Self::StudioReference | Self::KaraokeVocal => "studio",
            Self::AirPodsPro | Self::HarmanTarget => "headphone",
            _ => "genre",
        }
    }

    pub const fn gains(self) -> [f32; BAND_COUNT] {
        match self {
            Self::Flat | Self::Custom => [0.0; BAND_COUNT],
            Self::BassBoost => [6.5, 5.5, 4.0, 2.0, 0.5, 0.0, 0.0, 0.5, 1.0, 1.5],
            Self::DeepBass => [9.0, 7.5, 4.5, 1.5, -1.0, -0.5, 0.5, 1.5, 2.5, 3.0],
            Self::TrebleBoost => [0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 2.0, 4.0, 5.5, 6.5],
            Self::Vocal => [-2.5, -2.0, -1.0, 0.5, 2.5, 4.0, 4.0, 2.5, 0.5, -1.0],
            Self::Pop => [-1.0, 1.5, 2.5, 3.0, 1.5, 0.0, -0.5, 0.5, 1.5, 1.5],
            Self::Rock => [4.5, 3.5, 2.0, 0.0, -1.5, -1.0, 1.5, 3.0, 4.0, 4.5],
            Self::Electronic => [6.0, 4.5, 1.5, 0.0, -2.0, 0.0, 1.5, 3.0, 4.5, 5.5],
            Self::Acoustic => [3.0, 3.0, 2.0, 1.0, 1.0, 1.5, 2.5, 3.0, 2.5, 2.0],
            Self::Classical => [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, 1.5, 2.5, 3.5],
            Self::Jazz => [3.0, 2.0, 1.5, 2.0, -1.0, -1.0, 0.5, 1.5, 3.0, 3.5],
            Self::HipHop => [6.5, 5.5, 3.0, 1.0, -1.5, -1.0, 1.0, 1.5, 2.5, 3.5],
            Self::RnB => [5.0, 6.0, 3.5, 0.5, -1.5, 0.0, 1.5, 2.0, 3.0, 3.5],
            Self::LateNight => [5.0, 4.0, 2.0, 0.0, 0.0, 0.0, -0.5, 0.5, 2.5, 3.5],
            Self::StudioReference => [1.0, 0.5, 0.0, -0.5, 0.0, 0.5, 1.0, 1.5, 1.0, 0.5],
            Self::KaraokeVocal => [-2.0, -1.5, -0.5, 1.5, 3.5, 4.5, 4.0, 3.0, 1.5, 0.0],
            // AutoEQ-inspired gentle consumer compensation curves.
            Self::AirPodsPro => [2.5, 1.5, -1.0, -1.5, 0.5, 1.0, 2.0, 1.5, 2.5, 3.5],
            Self::HarmanTarget => [4.0, 3.0, 1.0, -1.0, 0.0, 0.5, 2.0, 3.0, 2.0, 1.0],
        }
    }
}

/// Wire description of a selectable 10-band EQ preset.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EqPresetInfo {
    pub id: &'static str,
    pub category: &'static str,
    pub gains: [f32; BAND_COUNT],
}

/// Acoustic space preset combining room/hall reverberation and optional vocal echo.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SpacePresetInfo {
    pub id: &'static str,
    /// Maps directly to Apple `AVAudioUnitReverbPreset` on iOS.
    pub apple_preset: &'static str,
    /// Default reverb wet/dry mix (`0..=100`).
    pub default_reverb_mix: f32,
    /// Default echo/delay wet/dry mix (`0..=100`).
    pub default_echo_mix: f32,
    /// Delay time in seconds for `AVAudioUnitDelay`.
    pub echo_delay_secs: f32,
    /// Delay feedback percentage (`0..=60`).
    pub echo_feedback: f32,
}

pub const SPACE_PRESETS: [SpacePresetInfo; 10] = [
    SpacePresetInfo {
        id: "off",
        apple_preset: "none",
        default_reverb_mix: 0.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.12,
        echo_feedback: 18.0,
    },
    SpacePresetInfo {
        id: "studio",
        apple_preset: "smallRoom",
        default_reverb_mix: 22.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.08,
        echo_feedback: 12.0,
    },
    SpacePresetInfo {
        id: "room",
        apple_preset: "mediumRoom",
        default_reverb_mix: 30.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.09,
        echo_feedback: 14.0,
    },
    SpacePresetInfo {
        id: "lounge",
        apple_preset: "mediumChamber",
        default_reverb_mix: 38.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.11,
        echo_feedback: 16.0,
    },
    SpacePresetInfo {
        id: "plate",
        apple_preset: "plate",
        default_reverb_mix: 34.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.10,
        echo_feedback: 15.0,
    },
    SpacePresetInfo {
        id: "hall",
        apple_preset: "mediumHall",
        default_reverb_mix: 46.0,
        default_echo_mix: 0.0,
        echo_delay_secs: 0.13,
        echo_feedback: 18.0,
    },
    SpacePresetInfo {
        id: "grand_hall",
        apple_preset: "largeHall2",
        default_reverb_mix: 58.0,
        default_echo_mix: 8.0,
        echo_delay_secs: 0.15,
        echo_feedback: 20.0,
    },
    SpacePresetInfo {
        id: "cathedral",
        apple_preset: "cathedral",
        default_reverb_mix: 66.0,
        default_echo_mix: 10.0,
        echo_delay_secs: 0.18,
        echo_feedback: 24.0,
    },
    SpacePresetInfo {
        id: "arena",
        apple_preset: "largeRoom2",
        default_reverb_mix: 54.0,
        default_echo_mix: 20.0,
        echo_delay_secs: 0.11,
        echo_feedback: 22.0,
    },
    SpacePresetInfo {
        id: "karaoke",
        apple_preset: "mediumHall2",
        default_reverb_mix: 44.0,
        default_echo_mix: 26.0,
        echo_delay_secs: 0.145,
        echo_feedback: 28.0,
    },
];

/// Persisted and live equalizer configuration.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct EqSettings {
    pub enabled: bool,
    pub preset: EqPreset,
    pub bands: [f32; BAND_COUNT],
}

impl Default for EqSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: EqPreset::Flat,
            bands: [0.0; BAND_COUNT],
        }
    }
}

impl EqSettings {
    pub fn apply_preset(&mut self, preset: EqPreset) {
        self.preset = preset;
        if preset != EqPreset::Custom {
            self.bands = preset.gains();
        }
        if preset != EqPreset::Flat {
            self.enabled = true;
        }
    }

    pub fn set_band(&mut self, idx: usize, db: f32) {
        if let Some(slot) = self.bands.get_mut(idx) {
            *slot = db.clamp(MIN_DB, MAX_DB);
            self.preset = EqPreset::Custom;
        }
    }

    pub fn reset(&mut self) {
        self.preset = EqPreset::Flat;
        self.bands = [0.0; BAND_COUNT];
    }

    pub fn clamped(mut self) -> Self {
        for b in &mut self.bands {
            *b = b.clamp(MIN_DB, MAX_DB);
        }
        self
    }

    /// Evaluates the combined magnitude response (in dB) at `freq_hz` for plotting.
    pub fn response_db(&self, freq_hz: f32, sample_rate: f32) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        let coeffs = build_coeffs(&self.bands, f64::from(sample_rate));
        let w = 2.0 * PI * f64::from(freq_hz) / f64::from(sample_rate);
        let cw = w.cos();
        let sw = w.sin();
        let c2w = (2.0 * w).cos();
        let s2w = (2.0 * w).sin();
        let mut total_db = 0.0_f64;
        for c in &coeffs {
            let num_re = c.b0 + c.b1 * cw + c.b2 * c2w;
            let num_im = -c.b1 * sw - c.b2 * s2w;
            let den_re = 1.0 + c.a1 * cw + c.a2 * c2w;
            let den_im = -c.a1 * sw - c.a2 * s2w;
            let mag_sq = (num_re * num_re + num_im * num_im)
                / (den_re * den_re + den_im * den_im).max(1e-18);
            total_db += 10.0 * mag_sq.max(1e-18).log10();
        }
        total_db as f32
    }
}

#[derive(Clone, Copy)]
struct Coeffs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Coeffs {
    const IDENTITY: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    fn peaking(freq: f64, sample_rate: f64, q: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.49 {
            return Self::IDENTITY;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn low_shelf(freq: f64, sample_rate: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.49 {
            return Self::IDENTITY;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn high_shelf(freq: f64, sample_rate: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.49 {
            return Self::IDENTITY;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

fn build_coeffs(bands: &[f32; BAND_COUNT], sample_rate: f64) -> [Coeffs; BAND_COUNT] {
    std::array::from_fn(|i| match i {
        0 => Coeffs::low_shelf(f64::from(BAND_FREQS[0]), sample_rate, f64::from(bands[0])),
        idx if idx == BAND_COUNT - 1 => Coeffs::high_shelf(
            f64::from(BAND_FREQS[idx]),
            sample_rate,
            f64::from(bands[idx]),
        ),
        idx => Coeffs::peaking(
            f64::from(BAND_FREQS[idx]),
            sample_rate,
            1.4,
            f64::from(bands[idx]),
        ),
    })
}

/// Complete EQ and acoustic space catalog returned by `cobham_eq_presets`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EqPresetsPayload {
    pub band_freqs: [f32; BAND_COUNT],
    pub band_labels: [&'static str; BAND_COUNT],
    pub min_db: f32,
    pub max_db: f32,
    pub presets: Vec<EqPresetInfo>,
    pub spaces: Vec<SpacePresetInfo>,
}

/// Returns the single source of truth 10-band EQ frequencies, preset curves, and acoustic spaces.
pub fn presets_payload() -> EqPresetsPayload {
    EqPresetsPayload {
        band_freqs: BAND_FREQS,
        band_labels: BAND_LABELS,
        min_db: MIN_DB,
        max_db: MAX_DB,
        presets: EqPreset::SELECTABLE
            .into_iter()
            .map(|p| EqPresetInfo {
                id: p.id(),
                category: p.category(),
                gains: p.gains(),
            })
            .collect(),
        spaces: SPACE_PRESETS.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bass_boost_response_exceeds_mid_and_flat_is_zero() {
        let flat = EqSettings::default();
        assert_eq!(flat.response_db(40.0, 44_100.0), 0.0);

        let mut boost = EqSettings::default();
        boost.apply_preset(EqPreset::BassBoost);
        assert!(boost.response_db(62.5, 44_100.0) > 6.0);
        assert!(boost.response_db(62.5, 44_100.0) > boost.response_db(1000.0, 44_100.0) + 5.0);
    }

    #[test]
    fn presets_payload_lists_10_bands_all_presets_and_acoustic_spaces() {
        let payload = presets_payload();
        assert_eq!(payload.band_freqs, BAND_FREQS);
        assert_eq!(payload.band_freqs.len(), 10);
        assert_eq!(payload.presets.len(), EqPreset::SELECTABLE.len());
        assert_eq!(payload.presets[0].id, "flat");
        assert!(payload.presets.iter().any(|p| p.id == "studio_reference"));
        assert!(payload.presets.iter().any(|p| p.id == "karaoke_vocal"));
        assert!(payload.presets.iter().any(|p| p.id == "airpods_pro"));
        assert_eq!(payload.spaces.len(), SPACE_PRESETS.len());
        assert!(payload.spaces.iter().any(|s| s.id == "studio"));
        assert!(payload.spaces.iter().any(|s| s.id == "hall"));
        assert!(payload.spaces.iter().any(|s| s.id == "cathedral"));
        assert!(payload.spaces.iter().any(|s| s.id == "karaoke"));
    }
}
