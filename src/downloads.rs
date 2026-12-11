//! Local offline audio cache & Downloads library.
//!
//! Stores downloaded AAC tracks (`<video_id>.m4a`) alongside a compact
//! `index.json` manifest in the user's local data directory so saved songs
//! play instantaneously with zero network calls. Keeps an in-memory index
//! cache so `load_track` avoids re-parsing `index.json` on every play.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::api::Item;
use crate::stream::{Track, is_valid_video_id};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DownloadedTrack {
    pub item: Item,
    pub duration_secs: f64,
    pub size_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct DownloadStore {
    dir: PathBuf,
    cache: Arc<RwLock<Option<Vec<DownloadedTrack>>>>,
}

impl Default for DownloadStore {
    fn default() -> Self {
        Self::new(Self::default_dir())
    }
}

impl DownloadStore {
    /// Returns the offline downloads folder, honoring `COBHAM_DATA_DIR` when
    /// launched from Cobham Hub.
    pub fn default_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("COBHAM_DATA_DIR") {
            let trimmed = dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("downloads");
            }
        }
        directories::ProjectDirs::from("", "", "cobham-music")
            .map(|d| d.data_local_dir().join("downloads"))
            .unwrap_or_else(|| PathBuf::from("cobham-music-downloads"))
    }

    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            cache: Arc::new(RwLock::new(None)),
        }
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join("index.json")
    }

    /// Returns the validated `.m4a` path for `video_id`, blocking path traversal.
    pub fn audio_path(&self, video_id: &str) -> Option<PathBuf> {
        if !is_valid_video_id(video_id) {
            return None;
        }
        Some(self.dir.join(format!("{video_id}.m4a")))
    }

    pub fn contains(&self, video_id: &str) -> bool {
        self.audio_path(video_id).is_some_and(|p| p.is_file())
    }

    fn load_index_disk(&self) -> Vec<DownloadedTrack> {
        let raw = match fs::read(self.index_path()) {
            Ok(b) => b,
            Err(_) => return Vec::new(),
        };
        let mut entries: Vec<DownloadedTrack> = serde_json::from_slice(&raw).unwrap_or_default();
        entries.retain(|e| self.contains(&e.item.video_id));
        entries
    }

    pub fn list(&self) -> Vec<DownloadedTrack> {
        if let Ok(guard) = self.cache.read()
            && let Some(cached) = guard.as_ref()
        {
            return cached.clone();
        }
        let entries = self.load_index_disk();
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some(entries.clone());
        }
        entries
    }

    /// Loads an offline track straight from disk if downloaded.
    pub fn load_track(&self, video_id: &str) -> Option<Track> {
        let path = self.audio_path(video_id)?;
        let bytes = fs::read(path).ok()?;
        if bytes.is_empty() {
            return None;
        }
        let duration_secs = self
            .list()
            .into_iter()
            .find(|e| e.item.video_id == video_id)
            .map(|e| e.duration_secs)
            .unwrap_or(0.0);
        Some(Track {
            bytes: bytes.into(),
            duration: Duration::from_secs_f64(duration_secs.max(0.0)),
            loudness_db: None,
        })
    }

    /// Saves audio bytes + metadata atomically into the offline library.
    pub fn save(&self, item: &Item, track: &Track) -> io::Result<DownloadedTrack> {
        let path = self
            .audio_path(&item.video_id)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid video ID"))?;
        fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{}.tmp", item.video_id));
        fs::write(&tmp, &track.bytes)?;
        fs::rename(&tmp, &path)?;

        let entry = DownloadedTrack {
            item: item.clone(),
            duration_secs: track.duration.as_secs_f64(),
            size_bytes: track.bytes.len() as u64,
        };
        let mut entries = self.list();
        entries.retain(|e| e.item.video_id != item.video_id);
        entries.insert(0, entry.clone());
        self.write_index(&entries)?;
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some(entries);
        }
        Ok(entry)
    }

    pub fn remove(&self, video_id: &str) -> io::Result<()> {
        if let Some(path) = self.audio_path(video_id)
            && path.exists()
        {
            fs::remove_file(path)?;
        }
        let mut entries = self.list();
        entries.retain(|e| e.item.video_id != video_id);
        self.write_index(&entries)?;
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some(entries);
        }
        Ok(())
    }

    fn write_index(&self, entries: &[DownloadedTrack]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(".index.json.tmp");
        let json = serde_json::to_vec_pretty(entries).map_err(io::Error::other)?;
        fs::write(&tmp, json)?;
        fs::rename(tmp, self.index_path())
    }
}

pub fn total_bytes(tracks: &[DownloadedTrack]) -> u64 {
    tracks.iter().map(|t| t.size_bytes).sum()
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn temp_store(name: &str) -> DownloadStore {
        let dir =
            std::env::temp_dir().join(format!("cobham-music-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        DownloadStore::new(dir)
    }

    #[test]
    fn saves_loads_lists_and_removes_tracks() {
        let store = temp_store("roundtrip");
        let item = Item {
            video_id: "dQw4w9WgXcQ".into(),
            title: "Test Track".into(),
            artists: "Tester".into(),
            ..Item::default()
        };
        let track = Track {
            bytes: Arc::from(vec![0xAA; 2048]),
            duration: Duration::from_secs(212),
            loudness_db: None,
        };
        let saved = store.save(&item, &track).unwrap();
        assert_eq!(saved.size_bytes, 2048);
        assert!(store.contains("dQw4w9WgXcQ"));

        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].item.title, "Test Track");

        let loaded = store.load_track("dQw4w9WgXcQ").unwrap();
        assert_eq!(loaded.bytes.len(), 2048);
        assert_eq!(loaded.duration.as_secs(), 212);

        store.remove("dQw4w9WgXcQ").unwrap();
        assert!(!store.contains("dQw4w9WgXcQ"));
        assert!(store.list().is_empty());
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn rejects_invalid_video_id_path_traversal() {
        let store = temp_store("traversal");
        assert!(store.audio_path("../etc/passwd").is_none());
        assert!(store.audio_path("a/b").is_none());
        assert!(store.audio_path("short").is_none());
        let bad = Item {
            video_id: "../../evil".into(),
            ..Item::default()
        };
        let track = Track {
            bytes: Arc::from(vec![1, 2, 3]),
            duration: Duration::from_secs(10),
            loudness_db: None,
        };
        assert!(store.save(&bad, &track).is_err());
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn formats_byte_sizes_human_readably() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(4096), "4 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
    }
}
