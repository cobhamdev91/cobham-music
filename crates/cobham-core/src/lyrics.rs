//! Time-synced lyrics (LRC) parsing, LRCLIB lookup, timing offsets, and local disk cache.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize};

use crate::api::Lyrics;
use crate::stream::is_valid_video_id;

fn serialize_duration_secs<S: serde::Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64(d.as_secs_f64())
}

fn deserialize_duration_secs<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
    let secs = f64::deserialize(d)?;
    Ok(Duration::from_secs_f64(secs.max(0.0)))
}

/// One timestamped lyric line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncedLine {
    #[serde(
        rename = "time_secs",
        serialize_with = "serialize_duration_secs",
        deserialize_with = "deserialize_duration_secs"
    )]
    pub time: Duration,
    pub text: String,
}

/// Lyrics attached to a track: either time-synced lines or plain static text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsData {
    pub lines: Vec<SyncedLine>,
    pub plain: String,
    pub source: String,
}

impl LyricsData {
    pub fn from_plain(lyr: Lyrics) -> Self {
        Self {
            lines: Vec::new(),
            plain: lyr.text,
            source: lyr.source,
        }
    }

    pub fn is_synced(&self) -> bool {
        !self.lines.is_empty()
    }

    /// Returns the index of the line active at `pos` (largest timestamp <= `pos`).
    pub fn active_index(&self, pos: Duration) -> Option<usize> {
        self.active_index_with_offset(pos, 0)
    }

    /// Returns the active line index applying a per-track timing offset in milliseconds
    /// (positive shifts lyrics earlier / advances highlight; negative delays highlight).
    pub fn active_index_with_offset(&self, pos: Duration, offset_ms: i32) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        // Look slightly ahead (~180ms) so the highlight feels snappy on beat.
        let base_ms = pos.as_millis() as i64 + 180 + i64::from(offset_ms);
        if base_ms < 0 {
            return None;
        }
        let adjusted = Duration::from_millis(base_ms as u64);
        let idx = self.lines.partition_point(|l| l.time <= adjusted);
        idx.checked_sub(1)
    }

    /// Progress (0.0..=1.0) through the active line toward the next line's start.
    pub fn active_line_progress(&self, idx: usize, pos: Duration) -> f32 {
        self.active_line_progress_with_offset(idx, pos, 0)
    }

    pub fn active_line_progress_with_offset(
        &self,
        idx: usize,
        pos: Duration,
        offset_ms: i32,
    ) -> f32 {
        let Some(cur) = self.lines.get(idx) else {
            return 0.0;
        };
        let end = self
            .lines
            .get(idx + 1)
            .map_or(cur.time + Duration::from_secs(4), |n| n.time);
        let span = end.saturating_sub(cur.time).as_secs_f32().max(0.4);
        let adj_ms = (pos.as_millis() as i64 + i64::from(offset_ms)).max(0) as u64;
        let elapsed = Duration::from_millis(adj_ms)
            .saturating_sub(cur.time)
            .as_secs_f32();
        (elapsed / span).clamp(0.0, 1.0)
    }

    /// Short preview lines centered around the active line (or top 4 plain lines).
    pub fn preview_lines(&self, pos: Duration, count: usize) -> Vec<(String, bool)> {
        self.preview_lines_with_offset(pos, 0, count)
    }

    pub fn preview_lines_with_offset(
        &self,
        pos: Duration,
        offset_ms: i32,
        count: usize,
    ) -> Vec<(String, bool)> {
        if self.is_synced() {
            let active_opt = self.active_index_with_offset(pos, offset_ms);
            let active = active_opt.unwrap_or(0);
            let start = active.saturating_sub(1);
            let end = (start + count).min(self.lines.len());
            return (start..end)
                .map(|i| (self.lines[i].text.clone(), Some(i) == active_opt))
                .collect();
        }
        self.plain
            .lines()
            .filter(|l| !l.trim().is_empty())
            .take(count)
            .map(|l| (l.trim().to_owned(), false))
            .collect()
    }

    /// Returns index-aligned lines for translation/romanization (synced lines or non-empty plain lines).
    pub fn line_texts(&self) -> Vec<String> {
        if self.is_synced() {
            self.lines.iter().map(|l| l.text.clone()).collect()
        } else {
            self.plain
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect()
        }
    }
}

/// Directory storing cached lyrics JSON files keyed by validated `video_id`.
pub fn cache_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("COBHAM_DATA_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("lyrics_cache");
        }
    }
    directories::ProjectDirs::from("", "", "cobham-music")
        .map(|d| d.cache_dir().join("lyrics"))
        .unwrap_or_else(|| std::env::temp_dir().join("cobham-music-lyrics"))
}

pub fn load_cached_in(dir: &Path, video_id: &str) -> Option<LyricsData> {
    if !is_valid_video_id(video_id) {
        return None;
    }
    let bytes = fs::read(dir.join(format!("{video_id}.json"))).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_cached_in(dir: &Path, video_id: &str, data: &LyricsData) {
    if !is_valid_video_id(video_id) || (data.lines.is_empty() && data.plain.trim().is_empty()) {
        return;
    }
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let path = dir.join(format!("{video_id}.json"));
    let tmp = dir.join(format!(".{video_id}.json.tmp"));
    if let Ok(json) = serde_json::to_vec(data)
        && fs::write(&tmp, json).is_ok()
    {
        let _ = fs::rename(tmp, path);
    }
}

pub fn load_cached(video_id: &str) -> Option<LyricsData> {
    load_cached_in(&cache_dir(), video_id)
}

pub fn save_cached(video_id: &str, data: &LyricsData) {
    save_cached_in(&cache_dir(), video_id, data);
}

/// Parses standard LRC text (`[mm:ss.xx] line`) into sorted [`SyncedLine`]s.
pub fn parse_lrc(lrc: &str) -> Vec<SyncedLine> {
    let mut out = Vec::new();
    for raw in lrc.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some((tag, tail)) = after_open.split_once(']') else {
                break;
            };
            if let Some(d) = parse_timestamp(tag) {
                stamps.push(d);
            }
            rest = tail.trim_start();
        }
        if stamps.is_empty() {
            continue;
        }
        let text = rest.trim();
        if text.is_empty() {
            continue;
        }
        for time in stamps {
            out.push(SyncedLine {
                time,
                text: text.to_owned(),
            });
        }
    }
    out.sort_by_key(|l| l.time);
    out
}

fn parse_timestamp(tag: &str) -> Option<Duration> {
    let (min_s, sec_part) = tag.split_once(':')?;
    let mins: u64 = min_s.trim().parse().ok()?;
    let (secs, millis) = match sec_part.split_once('.') {
        Some((s, frac)) => {
            let secs: u64 = s.parse().ok()?;
            let ms = match frac.len() {
                0 => 0,
                1 => frac.parse::<u64>().ok()? * 100,
                2 => frac.parse::<u64>().ok()? * 10,
                _ => frac[..3].parse::<u64>().ok()?,
            };
            (secs, ms)
        }
        None => (sec_part.parse().ok()?, 0),
    };
    Some(Duration::from_millis((mins * 60 + secs) * 1000 + millis))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibEntry {
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    synced_lyrics: Option<String>,
    #[serde(default)]
    plain_lyrics: Option<String>,
}

/// Queries LRCLIB for time-synced lyrics matching `title` and `artist`.
/// Returns `None` on network errors or when no match exists (non-fatal).
pub fn fetch_lrclib(
    http: &reqwest::blocking::Client,
    title: &str,
    artist: &str,
    duration_secs: Option<u64>,
) -> Option<LyricsData> {
    let clean_title = clean_track_title(title);
    let primary_artist = artist.split(',').next().unwrap_or(artist).trim();
    if clean_title.is_empty() {
        return None;
    }

    let mut params = vec![("track_name", clean_title.as_str())];
    if !primary_artist.is_empty() {
        params.push(("artist_name", primary_artist));
    }
    let resp = http
        .get("https://lrclib.net/api/search")
        .header("User-Agent", "cobham-music/0.2")
        .query(&params)
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let entries: Vec<LrcLibEntry> = resp.json().ok()?;
    select_best(entries, duration_secs)
}

fn select_best(entries: Vec<LrcLibEntry>, duration_secs: Option<u64>) -> Option<LyricsData> {
    // Prefer a synced entry whose duration is closest to the track's duration.
    let mut best_synced: Option<(f64, Vec<SyncedLine>, String)> = None;
    let mut first_plain: Option<String> = None;

    for e in entries {
        if let Some(synced) = e.synced_lyrics
            && !synced.trim().is_empty()
        {
            let lines = parse_lrc(&synced);
            if !lines.is_empty() {
                let diff = match (duration_secs, e.duration) {
                    (Some(want), Some(got)) => (want as f64 - got).abs(),
                    _ => 0.0,
                };
                if best_synced.as_ref().is_none_or(|(d, _, _)| diff < *d) {
                    let plain = e.plain_lyrics.unwrap_or_default();
                    best_synced = Some((diff, lines, plain));
                }
            }
        } else if first_plain.is_none()
            && let Some(plain) = e.plain_lyrics
            && !plain.trim().is_empty()
        {
            first_plain = Some(plain);
        }
    }

    if let Some((_, lines, plain)) = best_synced {
        let plain = if plain.trim().is_empty() {
            lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            plain
        };
        return Some(LyricsData {
            lines,
            plain,
            source: "Source: LRCLIB".into(),
        });
    }
    first_plain.map(|plain| LyricsData {
        lines: Vec::new(),
        plain,
        source: "Source: LRCLIB".into(),
    })
}

/// Strips noisy suffixes like "(Official Video)" or "(feat. X)" for cleaner lookup.
fn clean_track_title(title: &str) -> String {
    let mut s = title.trim().to_owned();
    for open in ['(', '['] {
        let close = if open == '(' { ')' } else { ']' };
        while let Some(i) = s.find(open) {
            let Some(end) = s[i..].find(close) else {
                break;
            };
            let inside = s[i + 1..i + end].to_ascii_lowercase();
            let noisy = inside.contains("feat")
                || inside.contains("ft.")
                || inside.contains("official")
                || inside.contains("audio")
                || inside.contains("video")
                || inside.contains("mv")
                || inside.contains("lyric");
            if noisy {
                s.replace_range(i..=i + end, "");
            } else {
                break;
            }
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parses `"4:21"` or `"1:02:03"` duration text into seconds.
pub fn parse_duration_secs(text: &str) -> Option<u64> {
    let parts: Vec<u64> = text
        .split(':')
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    match parts.as_slice() {
        [m, s] => Some(m * 60 + s),
        [h, m, s] => Some(h * 3600 + m * 60 + s),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_timestamps_and_tracks_active_line_with_offset() {
        let sample = "\
[ar:Sơn Tùng M-TP]
[00:21.19] Em là ai từ đâu bước đến nơi đây
[00:26.33] Em là ai tựa như ánh nắng ban mai
[00:31.300] Ngắm em thật lâu
";
        let lines = parse_lrc(sample);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].time, Duration::from_millis(21_190));
        assert_eq!(lines[2].time, Duration::from_millis(31_300));

        let data = LyricsData {
            lines,
            plain: String::new(),
            source: "LRCLIB".into(),
        };
        assert_eq!(data.active_index(Duration::from_secs(5)), None);
        assert_eq!(data.active_index(Duration::from_secs(22)), Some(0));
        assert_eq!(data.active_index(Duration::from_secs(27)), Some(1));
        assert_eq!(data.active_index(Duration::from_secs(40)), Some(2));
        // Shifting forward +5s at 22s lands on line 1 (26.33s)
        assert_eq!(
            data.active_index_with_offset(Duration::from_secs(22), 5000),
            Some(1)
        );
        // Shifting backward -2s at 22s lands before line 0
        assert_eq!(
            data.active_index_with_offset(Duration::from_secs(22), -2000),
            None
        );
    }

    #[test]
    fn caches_lyrics_roundtrip_and_rejects_bad_ids() {
        let dir = std::env::temp_dir().join(format!("cobham-lyr-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let data = LyricsData {
            lines: parse_lrc("[00:10.00] Hello world"),
            plain: "Hello world".into(),
            source: "Source: LRCLIB".into(),
        };
        save_cached_in(&dir, "dQw4w9WgXcQ", &data);
        let loaded = load_cached_in(&dir, "dQw4w9WgXcQ").unwrap();
        assert_eq!(loaded, data);
        assert!(load_cached_in(&dir, "../evil").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleans_noisy_parentheticals() {
        assert_eq!(
            clean_track_title("Hãy Trao Cho Anh (feat. Snoop Dogg)"),
            "Hãy Trao Cho Anh"
        );
        assert_eq!(clean_track_title("Song [Official MV]"), "Song");
        assert_eq!(clean_track_title("Song (Acoustic)"), "Song (Acoustic)");
    }

    #[test]
    fn parses_duration_strings() {
        assert_eq!(parse_duration_secs("4:21"), Some(261));
        assert_eq!(parse_duration_secs("1:01:05"), Some(3665));
        assert_eq!(parse_duration_secs(""), None);
    }
}
