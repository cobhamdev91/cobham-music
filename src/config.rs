//! Settings saved between runs.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::eq::EqSettings;
use crate::i18n::Language;
use crate::queue::RepeatMode;
use crate::stream::AudioQuality;

pub const DEFAULT_RIGHT_PANEL_WIDTH: f32 = 340.0;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    /// The `Cookie` header of a signed-in music.youtube.com tab.
    pub cookie: String,
    /// Extra arguments for yt-dlp, e.g. `--cookies-from-browser firefox`.
    pub ytdlp_args: String,
    pub volume: f32,
    pub autoplay: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub right_panel_open: bool,
    pub right_panel_width: f32,
    pub language: Language,
    pub audio_quality: AudioQuality,
    pub eq: EqSettings,
    /// Normalize track loudness using YouTube's `loudnessDb` metadata.
    pub normalize_volume: bool,
    /// Playback speed multiplier (`0.5`..=`2.0`, default `1.0`).
    pub playback_speed: f32,
    /// Per-track lyric timing offsets in milliseconds (`video_id` -> `offset_ms`).
    pub lyric_offsets: HashMap<String, i32>,
    /// Show translated lyric lines beneath original lyrics.
    pub show_lyrics_translation: bool,
    /// Show romanized reading pills for non-Latin lyrics.
    pub show_lyrics_romanization: bool,
    /// Target ISO language code for lyric translation (empty = follow UI locale).
    pub lyrics_target_lang: String,
    /// Pin mini player above other windows.
    pub mini_always_on_top: bool,
    /// Remembered mini-player window size in points.
    pub mini_size: [f32; 2],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cookie: String::new(),
            ytdlp_args: String::new(),
            volume: 0.8,
            autoplay: true,
            shuffle: false,
            repeat: RepeatMode::Off,
            right_panel_open: true,
            right_panel_width: DEFAULT_RIGHT_PANEL_WIDTH,
            language: Language::Auto,
            audio_quality: AudioQuality::High,
            eq: EqSettings::default(),
            normalize_volume: true,
            playback_speed: 1.0,
            lyric_offsets: HashMap::new(),
            show_lyrics_translation: true,
            show_lyrics_romanization: true,
            lyrics_target_lang: String::new(),
            mini_always_on_top: true,
            mini_size: [420.0, 164.0],
        }
    }
}

impl Config {
    /// Returns the configuration file path.
    ///
    /// When launched by Cobham Hub (`COBHAM_DATA_DIR` set), stores config
    /// inside the Hub-managed isolated data directory; otherwise falls back to
    /// the standard OS config directory.
    pub fn path() -> PathBuf {
        if let Ok(dir) = std::env::var("COBHAM_DATA_DIR") {
            let trimmed = dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("config.json");
            }
        }
        directories::ProjectDirs::from("", "", "cobham-music")
            .map(|d| d.config_dir().join("config.json"))
            .unwrap_or_else(|| PathBuf::from("cobham-music.json"))
    }

    pub fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Writes the file readable by the owner only: it holds a login cookie.
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
        std::io::Write::write_all(&mut opts.open(path)?, &json)
    }

    pub fn ytdlp_args(&self) -> Vec<String> {
        self.ytdlp_args
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
}
