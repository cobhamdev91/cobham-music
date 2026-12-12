//! Getting a song's audio: yt-dlp finds the AAC stream URL, then we download
//! the whole file (a few MB) so seeking is instant and needs no ffmpeg.

use std::collections::HashMap;
use std::io::Read;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::StreamError;

/// Preferred AAC stream bitrate tier passed to `yt-dlp`.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum AudioQuality {
    #[default]
    High,
    Medium,
    Low,
}

impl AudioQuality {
    pub const ALL: [Self; 3] = [Self::High, Self::Medium, Self::Low];

    /// Format selector for `yt-dlp` that stays within AAC/m4a for `symphonia`.
    pub const fn ytdlp_format(self) -> &'static str {
        match self {
            Self::High => "bestaudio[ext=m4a]/140",
            Self::Medium => "140/bestaudio[ext=m4a]",
            Self::Low => "139/bestaudio[abr<=64][ext=m4a]/140",
        }
    }
}

/// Downloaded audio buffer, duration, and optional loudness metadata.
#[derive(Clone)]
pub struct Track {
    pub bytes: Arc<[u8]>,
    pub duration: Duration,
    pub loudness_db: Option<f32>,
}

#[derive(Deserialize)]
struct Info {
    url: String,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    http_headers: HashMap<String, String>,
    #[serde(default)]
    filesize: Option<u64>,
    #[serde(default)]
    loudness_db: Option<f32>,
}

/// Validates a YouTube video ID before embedding it in a URL or passing to `yt-dlp`.
pub fn is_valid_video_id(id: &str) -> bool {
    (6..=32).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Cross-platform executable lookup on `PATH` (supports Unix `:` and Windows `;` + `.exe`/`.cmd`).
fn which(bin: &str) -> Option<std::path::PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        for ext in ["exe", "cmd", "bat"] {
            let with_ext = dir.join(format!("{bin}.{ext}"));
            if with_ext.is_file() {
                return Some(with_ext);
            }
        }
    }
    None
}

fn resolve(
    video_id: &str,
    extra_args: &[String],
    quality: AudioQuality,
) -> Result<Info, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }
    let mut cmd = Command::new("yt-dlp");
    // AAC in MP4: the format symphonia can decode.
    cmd.args([
        "-f",
        quality.ytdlp_format(),
        "-j",
        "--no-playlist",
        "--no-warnings",
    ]);
    if which("deno").is_none()
        && let Some(node) = which("node")
    {
        cmd.arg("--js-runtimes")
            .arg(format!("node:{}", node.display()));
    }
    cmd.args(extra_args);
    cmd.arg("--");
    cmd.arg(format!("https://music.youtube.com/watch?v={video_id}"));
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(StreamError::YtdlpNotFound);
        }
        Err(e) => return Err(StreamError::YtdlpFailed(e.to_string())),
    };
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last = err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("failed");
        return Err(StreamError::YtdlpFailed(last.to_owned()));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| StreamError::UnexpectedOutput(e.to_string()))
}

/// YouTube throttles large single requests; fetch in ranged chunks.
const CHUNK: u64 = 2 * 1024 * 1024;
const READ_BUF: usize = 32 * 1024;
const CHUNK_RETRIES: u32 = 3;

fn is_retryable_status(status: Option<u16>) -> bool {
    matches!(status, None | Some(429) | Some(500..=599))
}

fn resolve_innertube(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
) -> Result<Info, StreamError> {
    let s =
        crate::innertube_stream::resolve_ios_stream_with_cookie(http, cookie, video_id, quality)?;
    let mut headers = HashMap::new();
    headers.insert("User-Agent".to_owned(), s.user_agent);
    Ok(Info {
        url: s.url,
        duration: s.duration_secs,
        http_headers: headers,
        filesize: s.content_length,
        loudness_db: s.loudness_db,
    })
}

fn download_with_progress(
    http: &reqwest::blocking::Client,
    info: &Info,
    cancel: Option<&AtomicBool>,
    on_progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<Vec<u8>, StreamError> {
    let mut known_total = info.filesize;
    let mut data = Vec::with_capacity(known_total.unwrap_or(4 << 20) as usize);
    let mut buf = [0u8; READ_BUF];

    on_progress(0, known_total);

    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(StreamError::Cancelled);
        }
        let from = data.len() as u64;
        let mut chunk_err = None;
        let mut got_eof_bytes = 0usize;
        let mut resp_total = None;

        for retry in 0..CHUNK_RETRIES {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(StreamError::Cancelled);
            }
            if retry > 0 {
                std::thread::sleep(Duration::from_millis(250 * u64::from(retry)));
            }
            let cur_from = data.len() as u64;
            let mut req = http.get(&info.url).header(
                "Range",
                format!("bytes={cur_from}-{}", cur_from + CHUNK - 1),
            );
            for (k, v) in &info.http_headers {
                req = req.header(k, v);
            }
            let resp = match req.send().and_then(|r| r.error_for_status()) {
                Ok(r) => r,
                Err(e) => {
                    let status = e.status().map(|s| s.as_u16());
                    let err = StreamError::Download {
                        status,
                        detail: e.to_string(),
                    };
                    if is_retryable_status(status) && retry + 1 < CHUNK_RETRIES {
                        chunk_err = Some(err);
                        continue;
                    }
                    return Err(err);
                }
            };

            if resp_total.is_none() {
                resp_total = resp
                    .headers()
                    .get("Content-Range")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.rsplit('/').next())
                    .and_then(|v| v.parse::<u64>().ok());
                if resp_total.is_some() {
                    known_total = resp_total;
                }
            }

            let mut reader = resp;
            let mut read_failed = false;
            loop {
                if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                    return Err(StreamError::Cancelled);
                }
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        data.extend_from_slice(&buf[..n]);
                        got_eof_bytes += n;
                        on_progress(data.len() as u64, known_total);
                    }
                    Err(e) => {
                        let err = StreamError::Download {
                            status: None,
                            detail: e.to_string(),
                        };
                        if retry + 1 < CHUNK_RETRIES {
                            chunk_err = Some(err);
                            read_failed = true;
                            break;
                        }
                        return Err(err);
                    }
                }
            }
            if !read_failed {
                chunk_err = None;
                break;
            }
        }
        if let Some(err) = chunk_err {
            return Err(err);
        }
        if data.len() as u64 == from || got_eof_bytes == 0 {
            break;
        }
        match known_total {
            Some(t) if (data.len() as u64) < t => continue,
            _ => break,
        }
    }
    if data.is_empty() {
        return Err(StreamError::EmptyStream);
    }
    Ok(data)
}

/// Resolves and downloads the audio for `video_id`.
///
/// Retries fresh stream URLs up to 3 times and falls back between `yt-dlp` and
/// the pure-Rust InnerTube `VISIONOS` / `IOS_PRODUCER` resolver.
pub fn fetch(
    http: &reqwest::blocking::Client,
    video_id: &str,
    extra_args: &[String],
    quality: AudioQuality,
) -> Result<Track, StreamError> {
    fetch_with_cookie(http, "", video_id, extra_args, quality)
}

/// Resolves and downloads audio, passing an optional session `cookie` to the pure-Rust
/// InnerTube fallback whenever `yt-dlp` is unavailable or fails.
pub fn fetch_with_cookie(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    extra_args: &[String],
    quality: AudioQuality,
) -> Result<Track, StreamError> {
    fetch_with_progress(http, cookie, video_id, extra_args, quality, None, |_, _| {})
}

/// Resolves and downloads audio with incremental byte-progress reporting and optional cancellation.
pub fn fetch_with_progress(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    extra_args: &[String],
    quality: AudioQuality,
    cancel: Option<&AtomicBool>,
    mut on_progress: impl FnMut(u64, Option<u64>),
) -> Result<Track, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }
    let mut last_err = None;
    let mut force_innertube = false;

    for attempt in 1_u64..=3 {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(StreamError::Cancelled);
        }
        let info = if force_innertube {
            resolve_innertube(http, cookie, video_id, quality)?
        } else {
            match resolve(video_id, extra_args, quality) {
                Ok(i) => i,
                Err(StreamError::InvalidVideoId) => return Err(StreamError::InvalidVideoId),
                Err(e) => {
                    log::info!(
                        "yt-dlp resolve failed for {video_id} ({e}); falling back to InnerTube"
                    );
                    force_innertube = true;
                    resolve_innertube(http, cookie, video_id, quality)?
                }
            }
        };

        match download_with_progress(http, &info, cancel, &mut on_progress) {
            Ok(bytes) => {
                return Ok(Track {
                    bytes: bytes.into(),
                    duration: Duration::from_secs_f64(info.duration.max(0.0)),
                    loudness_db: info.loudness_db,
                });
            }
            Err(StreamError::Cancelled) => return Err(StreamError::Cancelled),
            Err(e) => {
                let forbidden = matches!(
                    e,
                    StreamError::Download {
                        status: Some(403),
                        ..
                    }
                );
                let retryable = forbidden
                    || matches!(
                        e,
                        StreamError::Download { status, .. } if is_retryable_status(status)
                    );
                log::info!("download attempt {attempt} for {video_id} failed: {e}");
                last_err = Some(e);
                if forbidden && !force_innertube {
                    // Switch to pure-Rust InnerTube URL on subsequent attempt if yt-dlp URL 403s.
                    force_innertube = true;
                }
                if !retryable {
                    break;
                }
                std::thread::sleep(Duration::from_millis(300 * attempt));
            }
        }
    }
    Err(last_err.expect("at least one attempt"))
}

pub fn http_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .expect("http client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_id_validation_blocks_injection() {
        assert!(is_valid_video_id("qHpE45b4INk"));
        assert!(is_valid_video_id("dQw4w9WgXcQ"));
        assert!(!is_valid_video_id(""));
        assert!(!is_valid_video_id("https://evil.example/x"));
        assert!(!is_valid_video_id("abc def"));
    }
}

/// Network tests: `cargo test -- --ignored`.
#[cfg(all(test, feature = "desktop"))]
mod live_tests {
    use rodio::Source;

    use crate::api::{Client, Filter};

    #[test]
    #[ignore]
    fn search_fetch_and_decode() {
        let api = Client::with_lang("", "en");
        let songs = api
            .search("Son Tung M-TP Noi nay co anh", Filter::Songs)
            .unwrap();
        let song = songs.iter().find(|s| s.playable()).expect("a song");
        println!("{} - {} [{}]", song.title, song.artists, song.duration);

        let started = std::time::Instant::now();
        let track = super::fetch(
            &super::http_client(),
            &song.video_id,
            &[],
            super::AudioQuality::High,
        )
        .unwrap();
        println!(
            "{} KB in {:?}, duration {:?}",
            track.bytes.len() / 1024,
            started.elapsed(),
            track.duration
        );

        let mut dec = crate::decode::AacSource::new(track.bytes).unwrap();
        assert_eq!(
            dec.total_duration().map(|d| d.as_secs()),
            Some(track.duration.as_secs())
        );
        println!("{} Hz, {} ch", dec.sample_rate(), dec.channels());
        dec.try_seek(std::time::Duration::from_secs(60)).unwrap();
        let samples: Vec<f32> = dec.by_ref().take(48_000).collect();
        assert_eq!(samples.len(), 48_000);
        assert!(
            samples.iter().any(|s| s.abs() > 0.01),
            "decoded audio is silent"
        );
        let rest = dec.count() as f64 / 2.0 / 44_100.0;
        println!("{rest:.1}s left after seeking to 60s");
        assert!((rest - (track.duration.as_secs_f64() - 60.5)).abs() < 2.0);
    }

    #[test]
    #[ignore]
    fn browse_album_and_radio() {
        let api = Client::with_lang("", "en");
        let albums = api.search("Sky Decade", Filter::Albums).unwrap();
        let page = api.browse(&albums[0].browse_id).unwrap();
        println!("album {} with {} tracks", page.title, page.items.len());
        assert!(!page.items.is_empty());
        let radio = api.radio(&page.items[0].video_id).unwrap();
        println!("radio: {} songs", radio.len());
        assert!(radio.len() > 5);
    }
}
