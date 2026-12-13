//! Pure-Rust YouTube InnerTube `VISIONOS` stream resolver.
//!
//! Calls `youtubei/v1/visitor_id` + `youtubei/v1/player` directly over HTTPS
//! without spawning `yt-dlp` or a JavaScript runtime. Returns both:
//! - an audio-only Apple HLS `.m3u8` playlist URL (`hls_url`) that plays
//!   natively in iOS `AVPlayer` with instant startup and zero video overhead, and
//! - a direct full-file AAC/MP4 URL (`url`, itag 140/139) for offline downloads
//!   and desktop fallback.

use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

use crate::error::StreamError;
use crate::stream::{AudioQuality, is_valid_video_id};

const ORIGIN: &str = "https://www.youtube.com";
const VISITOR_URL: &str = "https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false";
const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const VISIONOS_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) \
    AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
const IOS_PRODUCER_USER_AGENT: &str = "com.google.ios.youtubeproducer/0.147.945 \
    (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";

#[derive(Clone, Copy)]
struct InnerTubeClientProfile {
    name: &'static str,
    id: &'static str,
    version: &'static str,
    ua: &'static str,
    model: &'static str,
    os: &'static str,
    os_version: &'static str,
}

const VISIONOS_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    name: "VISIONOS",
    id: "101",
    version: "1.02",
    ua: VISIONOS_USER_AGENT,
    model: "RealityDevice17,1",
    os: "visionOS",
    os_version: "26.5.23O471",
};

/// Fallback client for Made for Kids tracks refused by `VISIONOS`.
const IOS_PRODUCER_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    name: "IOS_PRODUCER",
    id: "92",
    version: "0.147.945",
    ua: IOS_PRODUCER_USER_AGENT,
    model: "iPhone16,2",
    os: "iPhone",
    os_version: "18.3.2.22D82",
};

static CACHED_VISITOR: Mutex<Option<String>> = Mutex::new(None);

/// Resolved audio stream descriptor returned by the pure-Rust resolver.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedStream {
    /// Direct AAC/MP4 file URL (used for offline downloads and desktop fallback).
    pub url: String,
    /// Native audio-only Apple HLS `.m3u8` playlist URL (preferred by iOS `AVPlayer`).
    pub hls_url: Option<String>,
    /// Master video+audio Apple HLS `.m3u8` playlist URL when a music video stream exists.
    #[serde(default)]
    pub video_hls_url: Option<String>,
    pub mime_type: String,
    pub bitrate: u64,
    pub duration_secs: f64,
    pub content_length: Option<u64>,
    pub user_agent: String,
    /// YouTube's loudness offset relative to -14 LUFS (positive = louder than target).
    #[serde(default)]
    pub loudness_db: Option<f32>,
}

/// Converts YouTube's `loudnessDb` (relative to -14 LUFS) into a linear volume gain.
///
/// Positive `loudnessDb` attenuates loud masters; negative gently boosts quiet tracks,
/// clamped to `[-12 dB, +6 dB]` to avoid clipping or pumping.
pub fn normalization_gain(loudness_db: Option<f32>) -> f32 {
    let Some(db) = loudness_db else {
        return 1.0;
    };
    if !db.is_finite() {
        return 1.0;
    }
    let correction_db = (-db).clamp(-12.0, 6.0);
    10.0_f32.powf(correction_db / 20.0)
}

fn sapisid_auth_header(cookie: &str) -> Option<String> {
    let sid = cookie.split(';').find_map(|part| {
        let (k, v) = part.trim().split_once('=')?;
        matches!(k, "__Secure-3PAPISID" | "SAPISID")
            .then_some(v)
            .filter(|v| !v.is_empty())
    })?;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let hash = Sha1::digest(format!("{ts} {sid} {ORIGIN}"));
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    Some(format!("SAPISIDHASH {ts}_{hex}"))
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
    let resp = http
        .post(VISITOR_URL)
        .timeout(Duration::from_secs(10))
        .json(&body)
        .send()
        .ok()?;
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
    resolve_ios_stream_with_cookie(http, "", video_id, quality)
}

/// Resolves playable audio stream URLs, attempting authenticated playback first when
/// `cookie` carries a valid YouTube session and falling back to anonymous `VISIONOS`.
pub fn resolve_ios_stream_with_cookie(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }

    let trimmed_cookie = cookie.trim();
    let has_auth = !trimmed_cookie.is_empty() && sapisid_auth_header(trimmed_cookie).is_some();
    if has_auth {
        if let Ok(resolved) = resolve_once(
            http,
            &VISIONOS_PROFILE,
            Some(trimmed_cookie),
            false,
            video_id,
            quality,
        ) {
            return Ok(resolved);
        }
        log::info!(
            "authenticated VISIONOS resolve failed for {video_id}, falling back to anonymous"
        );
    }

    let mut last_err = None;
    for attempt in 0..2 {
        match resolve_once(
            http,
            &VISIONOS_PROFILE,
            None,
            attempt > 0,
            video_id,
            quality,
        ) {
            Ok(resolved) => return Ok(resolved),
            Err(e) => {
                log::info!("VISIONOS resolve attempt {} failed: {e}", attempt + 1);
                last_err = Some(e);
            }
        }
    }

    // Fallback to IOS_PRODUCER (handles Made for Kids or regional VISIONOS refusals).
    if let Ok(resolved) = resolve_once(http, &IOS_PRODUCER_PROFILE, None, false, video_id, quality)
    {
        return Ok(resolved);
    }

    Err(last_err.unwrap_or(StreamError::EmptyStream))
}

fn resolve_once(
    http: &reqwest::blocking::Client,
    profile: &InnerTubeClientProfile,
    cookie: Option<&str>,
    force_refresh_visitor: bool,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    let visitor = fetch_visitor_data(http, force_refresh_visitor).unwrap_or_default();
    let mut client_ctx = json!({
        "clientName": profile.name,
        "clientVersion": profile.version,
        "deviceMake": "Apple",
        "deviceModel": profile.model,
        "userAgent": profile.ua,
        "osName": profile.os,
        "osVersion": profile.os_version,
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
        .timeout(Duration::from_secs(12))
        .header("User-Agent", profile.ua)
        .header("X-YouTube-Client-Name", profile.id)
        .header("X-YouTube-Client-Version", profile.version);
    if !visitor.is_empty() {
        req = req.header("X-Goog-Visitor-Id", &visitor);
    }
    if let Some(c) = cookie
        && let Some(auth) = sapisid_auth_header(c)
    {
        req = req
            .header("Cookie", c)
            .header("Authorization", auth)
            .header("Origin", ORIGIN)
            .header("X-Origin", ORIGIN)
            .header("X-Goog-AuthUser", "0");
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

    let mut resolved = select_audio_stream_with_ua(&json, quality, profile.ua)?;
    if let Some(master_url) = resolved.hls_url.clone()
        && let Ok(master_resp) = http
            .get(&master_url)
            .timeout(Duration::from_secs(10))
            .header("User-Agent", profile.ua)
            .send()
        && master_resp.status().is_success()
        && let Ok(master_text) = master_resp.text()
    {
        if master_text.contains("#EXT-X-STREAM-INF:") {
            resolved.video_hls_url = Some(master_url);
        }
        if let Some(audio_m3u8) = extract_audio_hls_url(&master_text, quality) {
            resolved.hls_url = Some(audio_m3u8);
        }
    }
    Ok(resolved)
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
    select_audio_stream_with_ua(root, quality, VISIONOS_USER_AGENT)
}

fn select_audio_stream_with_ua(
    root: &Value,
    quality: AudioQuality,
    user_agent: &str,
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

    let track_loudness_db = root
        .pointer("/playerConfig/audioConfig/loudnessDb")
        .and_then(Value::as_f64)
        .or_else(|| {
            let ac = root.pointer("/playerConfig/audioConfig")?;
            let track = ac
                .get("trackAbsoluteLoudnessLkfs")
                .or_else(|| ac.get("perceptualLoudnessDb"))
                .and_then(Value::as_f64)?;
            let target = ac
                .get("loudnessTargetLkfs")
                .and_then(Value::as_f64)
                .unwrap_or(-14.0);
            Some(track - target)
        })
        .map(|v| v as f32)
        .filter(|v| v.is_finite());

    let hls_manifest = root
        .pointer("/streamingData/hlsManifestUrl")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let mut mp4_audio: Vec<(bool, ResolvedStream)> = root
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
            let is_default = f
                .pointer("/audioTrack/audioIsDefault")
                .and_then(Value::as_bool)
                .unwrap_or(true);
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
            let fmt_loudness = f
                .get("loudnessDb")
                .and_then(Value::as_f64)
                .map(|v| v as f32)
                .filter(|v| v.is_finite())
                .or(track_loudness_db);
            Some((
                is_default,
                ResolvedStream {
                    url: url.to_owned(),
                    hls_url: hls_manifest.clone(),
                    video_hls_url: None,
                    mime_type: mime.to_owned(),
                    bitrate,
                    duration_secs: approx_dur,
                    content_length,
                    user_agent: user_agent.to_owned(),
                    loudness_db: fmt_loudness,
                },
            ))
        })
        .collect();

    // Prefer default/original audio tracks when dubbed tracks are present.
    if mp4_audio.iter().any(|(def, _)| *def) {
        mp4_audio.retain(|(def, _)| *def);
    }
    let mut mp4_audio: Vec<ResolvedStream> = mp4_audio.into_iter().map(|(_, s)| s).collect();

    if mp4_audio.is_empty() {
        if let Some(hls) = hls_manifest {
            return Ok(ResolvedStream {
                url: hls.clone(),
                hls_url: Some(hls.clone()),
                video_hls_url: Some(hls),
                mime_type: "application/vnd.apple.mpegurl".to_owned(),
                bitrate: 128_000,
                duration_secs,
                content_length: None,
                user_agent: user_agent.to_owned(),
                loudness_db: track_loudness_db,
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

    #[test]
    fn parses_loudness_and_computes_safe_normalization_gain() {
        let payload = json!({
            "playabilityStatus": { "status": "OK" },
            "playerConfig": { "audioConfig": { "loudnessDb": 6.0 } },
            "streamingData": {
                "adaptiveFormats": [
                    { "itag": 140, "mimeType": "audio/mp4", "bitrate": 128000, "url": "https://example.test/a" }
                ]
            }
        });
        let stream = select_audio_stream(&payload, AudioQuality::High).unwrap();
        assert_eq!(stream.loudness_db, Some(6.0));
        let atten = normalization_gain(stream.loudness_db);
        assert!((atten - 0.501).abs() < 0.01);
        assert_eq!(normalization_gain(None), 1.0);
        // Extreme quiet track is capped at +6 dB (~2.0x)
        assert!(normalization_gain(Some(-30.0)) <= 2.01);
    }
}
