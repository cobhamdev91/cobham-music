//! Pure-Rust YouTube InnerTube `VISIONOS` stream resolver.
//!
//! Calls `youtubei/v1/visitor_id` + `youtubei/v1/player` directly over HTTPS
//! without spawning `yt-dlp` or a JavaScript runtime. Returns both:
//! - an audio-only Apple HLS `.m3u8` playlist URL (`hls_url`) that plays
//!   natively in iOS `AVPlayer` with instant startup and zero video overhead, and
//! - a direct full-file AAC/MP4 URL (`url`, itag 140/139) for offline downloads
//!   and desktop fallback.

use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::StreamError;
use crate::stream::{AudioQuality, is_valid_video_id};

const VISITOR_URL: &str = "https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false";
const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const VISIONOS_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) \
    AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";

static CACHED_VISITOR: Mutex<Option<String>> = Mutex::new(None);

/// Resolved audio stream descriptor returned by the pure-Rust resolver.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedStream {
    /// Direct AAC/MP4 file URL (used for offline downloads and desktop fallback).
    pub url: String,
    /// Native audio-only Apple HLS `.m3u8` playlist URL (preferred by iOS `AVPlayer`).
    pub hls_url: Option<String>,
    pub mime_type: String,
    pub bitrate: u64,
    pub duration_secs: f64,
    pub content_length: Option<u64>,
    pub user_agent: String,
}

fn fetch_visitor_data(http: &reqwest::blocking::Client, force_refresh: bool) -> Option<String> {
    if !force_refresh
        && let Ok(guard) = CACHED_VISITOR.lock()
        && let Some(cached) = guard.as_ref()
    {
        return Some(cached.clone());
    }
    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20250301.00.00"
            }
        }
    });
    let resp = http.post(VISITOR_URL).json(&body).send().ok()?;
    let json: Value = resp.json().ok()?;
    let vd = json
        .pointer("/responseContext/visitorData")
        .and_then(Value::as_str)?
        .trim()
        .to_owned();
    if vd.is_empty() {
        return None;
    }
    if let Ok(mut guard) = CACHED_VISITOR.lock() {
        *guard = Some(vd.clone());
    }
    Some(vd)
}

/// Resolves playable audio stream URLs (audio-only HLS + direct AAC/MP4) for `video_id`.
pub fn resolve_ios_stream(
    http: &reqwest::blocking::Client,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }

    for attempt in 0..2 {
        let visitor = fetch_visitor_data(http, attempt > 0).unwrap_or_default();
        let mut client_ctx = json!({
            "clientName": "VISIONOS",
            "clientVersion": "1.02",
            "deviceMake": "Apple",
            "deviceModel": "RealityDevice17,1",
            "osName": "visionOS",
            "osVersion": "26.5.23O471",
            "hl": "en",
            "gl": "US"
        });
        if !visitor.is_empty() {
            client_ctx["visitorData"] = Value::String(visitor.clone());
        }
        let body = json!({
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true,
            "context": { "client": client_ctx }
        });

        let mut req = http
            .post(PLAYER_URL)
            .header("User-Agent", VISIONOS_USER_AGENT)
            .header("X-YouTube-Client-Name", "101")
            .header("X-YouTube-Client-Version", "1.02");
        if !visitor.is_empty() {
            req = req.header("X-Goog-Visitor-Id", &visitor);
        }
        let resp = req.json(&body).send().map_err(|e| StreamError::Download {
            status: e.status().map(|s| s.as_u16()),
            detail: e.to_string(),
        })?;
        let status = resp.status();
        if !status.is_success() {
            return Err(StreamError::Download {
                status: Some(status.as_u16()),
                detail: format!("InnerTube player returned HTTP {}", status.as_u16()),
            });
        }
        let json: Value = resp
            .json()
            .map_err(|e| StreamError::UnexpectedOutput(e.to_string()))?;

        match select_audio_stream(&json, quality) {
            Ok(mut resolved) => {
                if let Some(master_url) = resolved.hls_url.as_deref()
                    && let Ok(master_resp) = http
                        .get(master_url)
                        .header("User-Agent", VISIONOS_USER_AGENT)
                        .send()
                    && master_resp.status().is_success()
                    && let Ok(master_text) = master_resp.text()
                    && let Some(audio_m3u8) = extract_audio_hls_url(&master_text, quality)
                {
                    resolved.hls_url = Some(audio_m3u8);
                }
                return Ok(resolved);
            }
            Err(e) if attempt == 0 => {
                // Retry once with a fresh visitorData token if session was stale.
                log::info!("VISIONOS resolve attempt 1 failed ({e}), refreshing visitorData");
                continue;
            }
            Err(e) => return Err(e),
        }
    }
    Err(StreamError::EmptyStream)
}

/// Extracts an audio-only `.m3u8` variant URL from a master HLS manifest.
pub fn extract_audio_hls_url(master_playlist: &str, quality: AudioQuality) -> Option<String> {
    let mut uris: Vec<String> = Vec::new();
    for line in master_playlist.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("#EXT-X-MEDIA:") || !trimmed.contains("TYPE=AUDIO") {
            continue;
        }
        if let Some(rest) = trimmed.split("URI=\"").nth(1)
            && let Some(uri) = rest.split('"').next()
            && (uri.starts_with("https://") || uri.starts_with("http://"))
        {
            uris.push(uri.to_owned());
        }
    }
    if uris.is_empty() {
        return None;
    }
    match quality {
        AudioQuality::Low => uris.into_iter().next(),
        AudioQuality::Medium | AudioQuality::High => uris.into_iter().last(),
    }
}

/// Parses an InnerTube `player` response and picks the best matching AAC/MP4 stream + HLS URL.
pub fn select_audio_stream(
    root: &Value,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    let status = root
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
        .unwrap_or("UNKNOWN");
    if status != "OK" {
        let reason = root
            .pointer("/playabilityStatus/reason")
            .and_then(Value::as_str)
            .unwrap_or(status);
        return Err(StreamError::YtdlpFailed(reason.to_owned()));
    }

    let duration_secs = root
        .pointer("/videoDetails/lengthSeconds")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let hls_manifest = root
        .pointer("/streamingData/hlsManifestUrl")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let mut mp4_audio: Vec<ResolvedStream> = root
        .pointer("/streamingData/adaptiveFormats")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let url = f.get("url")?.as_str()?.trim();
            if url.is_empty() {
                return None;
            }
            let mime = f.get("mimeType")?.as_str()?;
            if !mime.starts_with("audio/mp4") {
                return None;
            }
            let bitrate = f.get("bitrate").and_then(Value::as_u64).unwrap_or(0);
            let approx_dur = f
                .get("approxDurationMs")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<f64>().ok())
                .map(|ms| ms / 1000.0)
                .filter(|&d| d > 0.0)
                .unwrap_or(duration_secs);
            let content_length = f
                .get("contentLength")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<u64>().ok());
            Some(ResolvedStream {
                url: url.to_owned(),
                hls_url: hls_manifest.clone(),
                mime_type: mime.to_owned(),
                bitrate,
                duration_secs: approx_dur,
                content_length,
                user_agent: VISIONOS_USER_AGENT.to_owned(),
            })
        })
        .collect();

    if mp4_audio.is_empty() {
        if let Some(hls) = hls_manifest {
            return Ok(ResolvedStream {
                url: hls.clone(),
                hls_url: Some(hls),
                mime_type: "application/vnd.apple.mpegurl".to_owned(),
                bitrate: 128_000,
                duration_secs,
                content_length: None,
                user_agent: VISIONOS_USER_AGENT.to_owned(),
            });
        }
        return Err(StreamError::EmptyStream);
    }

    mp4_audio.sort_by_key(|s| s.bitrate);
    let chosen = match quality {
        AudioQuality::Low => mp4_audio.into_iter().next().unwrap(),
        AudioQuality::Medium => mp4_audio
            .into_iter()
            .min_by_key(|s| s.bitrate.abs_diff(132_000))
            .unwrap(),
        AudioQuality::High => mp4_audio.into_iter().last().unwrap(),
    };
    Ok(chosen)
}

impl ResolvedStream {
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.duration_secs.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_aac_mp4_stream_by_quality() {
        let payload = json!({
            "playabilityStatus": { "status": "OK" },
            "videoDetails": { "lengthSeconds": "175" },
            "streamingData": {
                "hlsManifestUrl": "https://manifest.example.test/master.m3u8",
                "adaptiveFormats": [
                    { "itag": 139, "mimeType": "audio/mp4; codecs=\"mp4a.40.5\"", "bitrate": 48800, "url": "https://example.test/low" },
                    { "itag": 140, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 129500, "url": "https://example.test/med", "contentLength": "2840000" },
                    { "itag": 141, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 256000, "url": "https://example.test/high" },
                    { "itag": 251, "mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 160000, "url": "https://example.test/opus" }
                ]
            }
        });

        let low = select_audio_stream(&payload, AudioQuality::Low).unwrap();
        assert_eq!(low.url, "https://example.test/low");
        assert_eq!(
            low.hls_url.as_deref(),
            Some("https://manifest.example.test/master.m3u8")
        );
        assert_eq!(
            select_audio_stream(&payload, AudioQuality::Medium)
                .unwrap()
                .url,
            "https://example.test/med"
        );
        assert_eq!(
            select_audio_stream(&payload, AudioQuality::High)
                .unwrap()
                .url,
            "https://example.test/high"
        );
    }

    #[test]
    fn extracts_audio_only_hls_playlist_by_quality() {
        let master = r#"#EXTM3U
#EXT-X-MEDIA:URI="https://manifest.example.test/audio_low.m3u8",TYPE=AUDIO,GROUP-ID="233",NAME="default"
#EXT-X-MEDIA:URI="https://manifest.example.test/audio_high.m3u8",TYPE=AUDIO,GROUP-ID="234",NAME="default"
#EXT-X-STREAM-INF:BANDWIDTH=500000,AUDIO="234"
https://manifest.example.test/video.m3u8
"#;
        assert_eq!(
            extract_audio_hls_url(master, AudioQuality::Low).as_deref(),
            Some("https://manifest.example.test/audio_low.m3u8")
        );
        assert_eq!(
            extract_audio_hls_url(master, AudioQuality::High).as_deref(),
            Some("https://manifest.example.test/audio_high.m3u8")
        );
    }

    #[test]
    fn surfaces_unplayable_status() {
        let payload = json!({
            "playabilityStatus": { "status": "LOGIN_REQUIRED", "reason": "Sign in to confirm" }
        });
        let err = select_audio_stream(&payload, AudioQuality::High).unwrap_err();
        assert!(matches!(err, StreamError::YtdlpFailed(ref s) if s.contains("Sign in")));
    }
}
