//! Pure-Rust YouTube InnerTube `IOS` client stream resolver.
//!
//! Calls `youtubei/v1/player` directly over HTTPS without spawning `yt-dlp` or
//! a JavaScript runtime. Used as the primary stream resolver on iOS (where
//! external subprocesses are prohibited by the sandbox) and as an automatic
//! fallback on desktop when `yt-dlp` is unavailable.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::StreamError;
use crate::stream::{AudioQuality, is_valid_video_id};

const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const IOS_USER_AGENT: &str =
    "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";

/// Resolved direct audio stream descriptor returned by the pure-Rust resolver.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedStream {
    pub url: String,
    pub mime_type: String,
    pub bitrate: u64,
    pub duration_secs: f64,
    pub content_length: Option<u64>,
    pub user_agent: String,
}

/// Resolves a direct playable AAC/MP4 audio stream URL for `video_id` via InnerTube `IOS`.
pub fn resolve_ios_stream(
    http: &reqwest::blocking::Client,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }
    let body = json!({
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
        "context": {
            "client": {
                "clientName": "IOS",
                "clientVersion": "20.10.4",
                "deviceMake": "Apple",
                "deviceModel": "iPhone16,2",
                "osName": "iPhone",
                "osVersion": "18.3.2.22D82",
                "hl": "en",
                "gl": "US"
            }
        }
    });
    let resp = http
        .post(PLAYER_URL)
        .header("User-Agent", IOS_USER_AGENT)
        .header("X-YouTube-Client-Name", "5")
        .header("X-YouTube-Client-Version", "20.10.4")
        .json(&body)
        .send()
        .map_err(|e| StreamError::Download {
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
    select_audio_stream(&json, quality)
}

/// Parses an InnerTube `player` response and picks the best matching direct AAC/MP4 stream.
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

    let formats = root
        .pointer("/streamingData/adaptiveFormats")
        .and_then(Value::as_array)
        .ok_or(StreamError::EmptyStream)?;

    let mut mp4_audio: Vec<ResolvedStream> = formats
        .iter()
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
                mime_type: mime.to_owned(),
                bitrate,
                duration_secs: approx_dur,
                content_length,
                user_agent: IOS_USER_AGENT.to_owned(),
            })
        })
        .collect();

    if mp4_audio.is_empty() {
        return Err(StreamError::EmptyStream);
    }

    mp4_audio.sort_by_key(|s| s.bitrate);
    let chosen = match quality {
        AudioQuality::Low => mp4_audio.into_iter().next().unwrap(),
        AudioQuality::Medium => {
            // Prefer ~128 kbps (closest to 132_000 bps) without jumping to huge bitrates.
            mp4_audio
                .into_iter()
                .min_by_key(|s| s.bitrate.abs_diff(132_000))
                .unwrap()
        }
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
                "adaptiveFormats": [
                    { "itag": 139, "mimeType": "audio/mp4; codecs=\"mp4a.40.5\"", "bitrate": 48800, "url": "https://example.test/low" },
                    { "itag": 140, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 129500, "url": "https://example.test/med", "contentLength": "2840000" },
                    { "itag": 141, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 256000, "url": "https://example.test/high" },
                    { "itag": 251, "mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 160000, "url": "https://example.test/opus" }
                ]
            }
        });

        assert_eq!(
            select_audio_stream(&payload, AudioQuality::Low)
                .unwrap()
                .url,
            "https://example.test/low"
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
    fn surfaces_unplayable_status() {
        let payload = json!({
            "playabilityStatus": { "status": "LOGIN_REQUIRED", "reason": "Sign in to confirm" }
        });
        let err = select_audio_stream(&payload, AudioQuality::High).unwrap_err();
        assert!(matches!(err, StreamError::YtdlpFailed(ref s) if s.contains("Sign in")));
    }
}
