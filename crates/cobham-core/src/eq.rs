//! Real-time 6-band parametric equalizer using RBJ biquad filters.
//!
//! Operates directly on decoded `f32` audio samples via [`EqSource`], with
//! lock-free generation checks so slider adjustments take effect immediately
//! without restarting the playing track.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const BAND_COUNT: usize = 6;
pub const BAND_FREQS: [f32; BAND_COUNT] = [60.0, 230.0, 910.0, 3_600.0, 7_500.0, 14_000.0];
pub const BAND_LABELS: [&str; BAND_COUNT] = ["60", "230", "910", "3.6k", "7.5k", "14k"];
pub const MIN_DB: f32 = -12.0;
pub const MAX_DB: f32 = 12.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum EqPreset {
    #[default]
    Flat,
    BassBoost,
    Vocal,
    Electronic,
    Rock,
    Pop,
    Acoustic,
    LateNight,
    Custom,
}

impl EqPreset {
    pub const SELECTABLE: [Self; 8] = [
        Self::Flat,
        Self::BassBoost,
        Self::Vocal,
        Self::Electronic,
        Self::Rock,
        Self::Pop,
        Self::Acoustic,
        Self::LateNight,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::BassBoost => "bass_boost",
            Self::Vocal => "vocal",
            Self::Electronic => "electronic",
            Self::Rock => "rock",
            Self::Pop => "pop",
            Self::Acoustic => "acoustic",
            Self::LateNight => "late_night",
            Self::Custom => "custom",
        }
    }

    pub const fn gains(self) -> [f32; BAND_COUNT] {
        match self {
            Self::Flat | Self::Custom => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Self::BassBoost => [6.5, 4.0, 0.0, -0.5, 1.0, 1.5],
            Self::Vocal => [-2.0, -1.0, 2.5, 4.5, 2.5, 0.5],
            Self::Electronic => [5.5, 3.0, -1.0, 2.0, 4.0, 4.5],
            Self::Rock => [4.5, 2.0, -1.5, 2.5, 4.0, 3.0],
            Self::Pop => [-1.0, 2.0, 3.5, 2.5, 0.5, -1.0],
            Self::Acoustic => [2.5, 1.5, 1.0, 2.0, 3.0, 2.0],
            Self::LateNight => [3.5, 2.0, 0.5, -1.5, -3.5, -5.0],
        }
    }
}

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
        let alpha = sin_w0 * 0.5 * 2.0_f64.sqrt(); // shelf slope S = 1.0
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
    [
        Coeffs::low_shelf(f64::from(BAND_FREQS[0]), sample_rate, f64::from(bands[0])),
        Coeffs::peaking(
            f64::from(BAND_FREQS[1]),
            sample_rate,
            1.15,
            f64::from(bands[1]),
        ),
        Coeffs::peaking(
            f64::from(BAND_FREQS[2]),
            sample_rate,
            1.15,
            f64::from(bands[2]),
        ),
        Coeffs::peaking(
            f64::from(BAND_FREQS[3]),
            sample_rate,
            1.15,
            f64::from(bands[3]),
        ),
        Coeffs::peaking(
            f64::from(BAND_FREQS[4]),
            sample_rate,
            1.15,
            f64::from(bands[4]),
        ),
        Coeffs::high_shelf(f64::from(BAND_FREQS[5]), sample_rate, f64::from(bands[5])),
    ]
}

/// Wire description of a selectable EQ preset for FFI consumers.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EqPresetInfo {
    pub id: &'static str,
    pub gains: [f32; BAND_COUNT],
}

/// Complete EQ catalog returned by `cobham_eq_presets`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EqPresetsPayload {
    pub band_freqs: [f32; BAND_COUNT],
    pub band_labels: [&'static str; BAND_COUNT],
    pub min_db: f32,
    pub max_db: f32,
    pub presets: Vec<EqPresetInfo>,
}

/// Returns the single source of truth EQ band frequencies and selectable preset curves.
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
                gains: p.gains(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bass_boost_response_exceeds_mid_and_flat_is_zero() {
        let flat = EqSettings::default();
        assert_eq!(flat.response_db(35.0, 44_100.0), 0.0);

        let mut boost = EqSettings::default();
        boost.apply_preset(EqPreset::BassBoost);
        assert!(boost.response_db(35.0, 44_100.0) > 5.0);
        assert!(boost.response_db(35.0, 44_100.0) > boost.response_db(1000.0, 44_100.0) + 4.0);
    }

    #[test]
    fn presets_payload_lists_all_selectable_presets() {
        let payload = presets_payload();
        assert_eq!(payload.band_freqs, BAND_FREQS);
        assert_eq!(payload.presets.len(), EqPreset::SELECTABLE.len());
        assert_eq!(payload.presets[0].id, "flat");
    }
}
