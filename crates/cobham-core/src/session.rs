//! Playback session persistence so the app resumes the last queue and position.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::api::Item;

/// Maximum number of queued tracks persisted across restarts.
const MAX_SAVED_ITEMS: usize = 200;

/// Serializable playback session saved on exit or periodically.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct SessionSnapshot {
    pub items: Vec<Item>,
    pub current_index: Option<usize>,
    pub position_secs: f64,
    pub context_title: String,
}

impl SessionSnapshot {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the path to `session.json`, honoring `COBHAM_DATA_DIR` under Cobham Hub.
    pub fn default_path() -> PathBuf {
        if let Ok(dir) = std::env::var("COBHAM_DATA_DIR") {
            let trimmed = dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("session.json");
            }
        }
        directories::ProjectDirs::from("", "", "cobham-music")
            .map(|d| d.data_local_dir().join("session.json"))
            .unwrap_or_else(|| PathBuf::from("cobham-music-session.json"))
    }

    pub fn load_from(path: &std::path::Path) -> Option<Self> {
        let bytes = fs::read(path).ok()?;
        let mut snap: Self = serde_json::from_slice(&bytes).ok()?;
        snap.items.retain(Item::playable);
        if snap.items.is_empty() {
            return None;
        }
        snap.current_index = snap
            .current_index
            .map(|i| i.min(snap.items.len().saturating_sub(1)));
        if !snap.position_secs.is_finite() || snap.position_secs < 0.0 {
            snap.position_secs = 0.0;
        }
        Some(snap)
    }

    pub fn load() -> Option<Self> {
        Self::load_from(&Self::default_path())
    }

    pub fn save_to(&self, path: &std::path::Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut bounded = self.clone();
        if bounded.items.len() > MAX_SAVED_ITEMS {
            let cur = bounded.current_index.unwrap_or(0);
            let start = cur.saturating_sub(25);
            let end = (start + MAX_SAVED_ITEMS).min(bounded.items.len());
            bounded.items = bounded.items[start..end].to_vec();
            bounded.current_index = bounded
                .current_index
                .map(|c| c.saturating_sub(start).min(bounded.items.len() - 1));
        }
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_vec_pretty(&bounded).map_err(io::Error::other)?;
        fs::write(&tmp, json)?;
        fs::rename(tmp, path)
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&Self::default_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: &str) -> Item {
        Item {
            video_id: id.into(),
            title: id.into(),
            ..Item::default()
        }
    }

    #[test]
    fn roundtrips_and_sanitizes_session_snapshot() {
        let path = std::env::temp_dir().join(format!("cobham-session-{}.json", std::process::id()));
        let _ = fs::remove_file(&path);

        let snap = SessionSnapshot {
            items: vec![song("trackA123"), song("trackB456")],
            current_index: Some(1),
            position_secs: 42.5,
            context_title: "Mix".into(),
        };
        snap.save_to(&path).unwrap();

        let loaded = SessionSnapshot::load_from(&path).unwrap();
        assert_eq!(loaded, snap);
        let _ = fs::remove_file(&path);
    }
}
