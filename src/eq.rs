//! Real-time 6-band parametric equalizer using RBJ biquad filters.
//!
//! Operates directly on decoded `f32` audio samples via [`EqSource`], with
//! lock-free generation checks so slider adjustments take effect immediately
//! without restarting the playing track.

use std::f64::consts::PI;
#[cfg(feature = "desktop")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "desktop")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "desktop")]
use std::time::Duration;

#[cfg(feature = "desktop")]
use rodio::Source;
#[cfg(feature = "desktop")]
use rodio::source::SeekError;
use serde::{Deserialize, Serialize};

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

/// Shared handle used to push live EQ updates from the UI to the audio thread.
#[cfg(feature = "desktop")]
#[derive(Clone)]
pub struct EqHandle {
    shared: Arc<EqShared>,
}

#[cfg(feature = "desktop")]
struct EqShared {
    generation: AtomicU64,
    settings: Mutex<EqSettings>,
}

#[cfg(feature = "desktop")]
impl EqHandle {
    pub fn new(settings: EqSettings) -> Self {
        Self {
            shared: Arc::new(EqShared {
                generation: AtomicU64::new(1),
                settings: Mutex::new(settings.clamped()),
            }),
        }
    }

    pub fn update(&self, settings: EqSettings) {
        *self.shared.settings.lock().unwrap() = settings.clamped();
        self.shared.generation.fetch_add(1, Ordering::Release);
    }

    fn generation(&self) -> u64 {
        self.shared.generation.load(Ordering::Acquire)
    }

    fn snapshot(&self) -> (u64, EqSettings) {
        let ver = self.generation();
        let settings = self.shared.settings.lock().unwrap().clone();
        (ver, settings)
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

#[cfg(feature = "desktop")]
#[derive(Clone, Copy, Default)]
struct DelayState {
    z1: f64,
    z2: f64,
}

#[cfg(feature = "desktop")]
impl DelayState {
    #[inline]
    fn process(&mut self, x: f64, c: &Coeffs) -> f64 {
        let y = c.b0 * x + self.z1;
        self.z1 = c.b1 * x - c.a1 * y + self.z2;
        self.z2 = c.b2 * x - c.a2 * y;
        y
    }
}

/// Transparent up to ±0.85, then smoothly limits toward ±1.0 to avoid harsh clipping.
#[cfg(feature = "desktop")]
#[inline]
fn soft_limit(x: f64) -> f32 {
    const KNEE: f64 = 0.85;
    const HEADROOM: f64 = 1.0 - KNEE;
    let ax = x.abs();
    if ax <= KNEE {
        x as f32
    } else {
        let shaped = KNEE + HEADROOM * ((ax - KNEE) / HEADROOM).tanh();
        (shaped * x.signum()) as f32
    }
}

/// `rodio::Source` wrapper applying the live 6-band biquad EQ.
#[cfg(feature = "desktop")]
pub struct EqSource<S> {
    inner: S,
    handle: EqHandle,
    generation: u64,
    enabled: bool,
    coeffs: [Coeffs; BAND_COUNT],
    states: Vec<[DelayState; BAND_COUNT]>,
    channels: usize,
    sample_rate: f64,
    ch_cursor: usize,
    check_countdown: u32,
}

#[cfg(feature = "desktop")]
impl<S: Source<Item = f32>> EqSource<S> {
    pub fn new(inner: S, handle: EqHandle) -> Self {
        let channels = inner.channels().max(1) as usize;
        let sample_rate = f64::from(inner.sample_rate().max(8_000));
        let (generation, settings) = handle.snapshot();
        let enabled = settings.enabled && settings.bands.iter().any(|b| b.abs() >= 0.05);
        let coeffs = build_coeffs(&settings.bands, sample_rate);
        Self {
            inner,
            handle,
            generation,
            enabled,
            coeffs,
            states: vec![[DelayState::default(); BAND_COUNT]; channels],
            channels,
            sample_rate,
            ch_cursor: 0,
            check_countdown: 256,
        }
    }

    fn maybe_refresh(&mut self) {
        if self.check_countdown > 0 {
            self.check_countdown -= 1;
            return;
        }
        self.check_countdown = 256;
        if self.handle.generation() != self.generation {
            let (ver, settings) = self.handle.snapshot();
            self.generation = ver;
            self.enabled = settings.enabled && settings.bands.iter().any(|b| b.abs() >= 0.05);
            self.coeffs = build_coeffs(&settings.bands, self.sample_rate);
        }
    }
}

#[cfg(feature = "desktop")]
impl<S: Source<Item = f32>> Iterator for EqSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.inner.next()?;
        self.maybe_refresh();
        let ch = self.ch_cursor;
        self.ch_cursor = (ch + 1) % self.channels;
        if !self.enabled {
            return Some(sample);
        }
        let mut x = f64::from(sample);
        let st = &mut self.states[ch];
        for i in 0..BAND_COUNT {
            x = st[i].process(x, &self.coeffs[i]);
        }
        Some(soft_limit(x))
    }
}

#[cfg(feature = "desktop")]
impl<S: Source<Item = f32>> Source for EqSource<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)?;
        for ch in &mut self.states {
            *ch = [DelayState::default(); BAND_COUNT];
        }
        self.ch_cursor = 0;
        Ok(())
    }
}

#[cfg(all(test, feature = "desktop"))]
mod tests {
    use super::*;

    struct SineSource {
        freq: f64,
        rate: u32,
        n: usize,
        total: usize,
    }

    impl Iterator for SineSource {
        type Item = f32;
        fn next(&mut self) -> Option<f32> {
            if self.n >= self.total {
                return None;
            }
            let t = self.n as f64 / f64::from(self.rate);
            self.n += 1;
            Some((0.25 * (2.0 * PI * self.freq * t).sin()) as f32)
        }
    }

    impl Source for SineSource {
        fn current_frame_len(&self) -> Option<usize> {
            None
        }
        fn channels(&self) -> u16 {
            1
        }
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    fn rms(samples: &[f32]) -> f32 {
        let sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        (sum / samples.len().max(1) as f64).sqrt() as f32
    }

    #[test]
    fn disabled_or_flat_eq_is_transparent() {
        let src = SineSource {
            freq: 440.0,
            rate: 44_100,
            n: 0,
            total: 1000,
        };
        let raw: Vec<f32> = src.collect();
        let eq = EqSource::new(
            SineSource {
                freq: 440.0,
                rate: 44_100,
                n: 0,
                total: 1000,
            },
            EqHandle::new(EqSettings::default()),
        );
        let out: Vec<f32> = eq.collect();
        assert_eq!(raw, out);
    }

    #[test]
    fn bass_boost_amplifies_low_freq_and_soft_limiter_bounds_peaks() {
        let mut settings = EqSettings::default();
        settings.apply_preset(EqPreset::BassBoost);
        let handle = EqHandle::new(settings.clone());

        let low_raw: Vec<f32> = SineSource {
            freq: 35.0,
            rate: 44_100,
            n: 0,
            total: 6000,
        }
        .collect();
        let low_eq: Vec<f32> = EqSource::new(
            SineSource {
                freq: 35.0,
                rate: 44_100,
                n: 0,
                total: 6000,
            },
            handle.clone(),
        )
        .collect();
        let mid_raw: Vec<f32> = SineSource {
            freq: 1000.0,
            rate: 44_100,
            n: 0,
            total: 4000,
        }
        .collect();
        let mid_eq: Vec<f32> = EqSource::new(
            SineSource {
                freq: 1000.0,
                rate: 44_100,
                n: 0,
                total: 4000,
            },
            handle,
        )
        .collect();
        // Skip filter warmup samples
        let low_ratio = rms(&low_eq[2000..]) / rms(&low_raw[2000..]);
        let mid_ratio = rms(&mid_eq[1000..]) / rms(&mid_raw[1000..]);
        assert!(
            low_ratio > 1.8 && low_ratio > mid_ratio * 1.6,
            "expected strong low-shelf boost vs mids, got low={low_ratio} mid={mid_ratio}"
        );
        assert!(settings.response_db(35.0, 44_100.0) > 5.0);
        assert!(soft_limit(5.0) <= 1.0 && soft_limit(-5.0) >= -1.0);
    }
}
