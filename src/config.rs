//! Settings saved between runs.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    /// The `Cookie` header of a signed-in music.youtube.com tab.
    pub cookie: String,
    /// Extra arguments for yt-dlp, e.g. `--cookies-from-browser firefox`.
    pub ytdlp_args: String,
    pub volume: f32,
    pub autoplay: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cookie: String::new(),
            ytdlp_args: String::new(),
            volume: 0.8,
            autoplay: true,
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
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
