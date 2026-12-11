//! Time-synced lyrics (LRC) parsing and LRCLIB lookup.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::api::Lyrics;

fn serialize_duration_secs<S: serde::Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64(d.as_secs_f64())
}

/// One timestamped lyric line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SyncedLine {
    #[serde(rename = "time_secs", serialize_with = "serialize_duration_secs")]
    pub time: Duration,
    pub text: String,
}

/// Lyrics attached to a track: either time-synced lines or plain static text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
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
        if self.lines.is_empty() {
            return None;
        }
        // Look slightly ahead (~180ms) so the highlight feels snappy on beat.
        let adjusted = pos + Duration::from_millis(180);
        let idx = self.lines.partition_point(|l| l.time <= adjusted);
        idx.checked_sub(1)
    }

    /// Progress (0.0..=1.0) through the active line toward the next line's start.
    pub fn active_line_progress(&self, idx: usize, pos: Duration) -> f32 {
        let Some(cur) = self.lines.get(idx) else {
            return 0.0;
        };
        let end = self
            .lines
            .get(idx + 1)
            .map_or(cur.time + Duration::from_secs(4), |n| n.time);
        let span = end.saturating_sub(cur.time).as_secs_f32().max(0.4);
        let elapsed = pos.saturating_sub(cur.time).as_secs_f32();
        (elapsed / span).clamp(0.0, 1.0)
    }

    /// Short preview lines centered around the active line (or top 4 plain lines).
    pub fn preview_lines(&self, pos: Duration, count: usize) -> Vec<(String, bool)> {
        if self.is_synced() {
            let active = self.active_index(pos).unwrap_or(0);
            let start = active.saturating_sub(1);
            let end = (start + count).min(self.lines.len());
            return (start..end)
                .map(|i| {
                    (
                        self.lines[i].text.clone(),
                        Some(i) == self.active_index(pos),
                    )
                })
                .collect();
        }
        self.plain
            .lines()
            .filter(|l| !l.trim().is_empty())
            .take(count)
            .map(|l| (l.trim().to_owned(), false))
            .collect()
    }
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
        .header("User-Agent", "cobham-music/0.1")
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
    fn parses_lrc_timestamps_and_tracks_active_line() {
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
