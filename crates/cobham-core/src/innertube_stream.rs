//! Pure-Rust multi-client YouTube InnerTube stream resolver.
//!
//! Uses [`crate::innertube_protocol`] and [`crate::po_token`] as a single source of
//! truth shared with Desktop, iOS, and Android:
//! - Multi-client waterfall: `VISIONOS` -> `ANDROID_VR` -> `IOS_PRODUCER` -> `TV_EMBEDDED`
//! - Session circuit breaker ([`ClientHealthTracker`]) demoting 403 / 1 MiB cutoff clients
//! - Optional PO-Token (`serviceIntegrityDimensions.poToken` + `&pot=` URL parameter)
//! - Original-track preference via `acont=original` xtags (avoiding auto-dubbed tracks)

use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

use crate::error::StreamError;
use crate::innertube_protocol::{
    self, ClientHealthTracker, FailureKind, InnerTubeClientId, InnerTubeClientProfile, ORIGIN,
    VISIONOS_PROFILE, VISIONOS_USER_AGENT, VISITOR_URL, append_po_token_to_url,
    build_player_request, extract_loudness_db, is_original_audio_xtags,
};
use crate::po_token::{self, PoTokenStore};
use crate::stream::{AudioQuality, is_valid_video_id};

static CACHED_VISITOR: Mutex<Option<String>> = Mutex::new(None);

/// Resolved audio stream descriptor returned by the pure-Rust resolver.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedStream {
    /// Direct AAC/MP4 (or Opus/WebM) file URL.
    pub url: String,
    /// Native audio-only Apple HLS `.m3u8` playlist URL (preferred by iOS `AVPlayer` / DSP).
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
    /// Which InnerTube client produced this stream (diagnostic metadata).
    #[serde(default)]
    pub client_id: Option<InnerTubeClientId>,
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

/// Resolves playable audio stream URLs (audio-only HLS + direct AAC/MP4) anonymously.
pub fn resolve_ios_stream(
    http: &reqwest::blocking::Client,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    resolve_ios_stream_with_cookie(http, "", video_id, quality)
}

/// Resolves playable audio stream URLs using the unified multi-client waterfall,
/// session circuit breaker, and cached PO-Token (when available).
pub fn resolve_ios_stream_with_cookie(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    resolve_with_resilience(
        http,
        cookie,
        video_id,
        quality,
        innertube_protocol::global_health(),
        po_token::global_store(),
    )
}

/// Resolves an offline-download audio stream prioritizing progressive-friendly clients
/// (`ANDROID_VR` -> `IOS_PRODUCER` -> `VISIONOS` -> `TV_EMBEDDED`) while skipping any
/// clients in `excluded` that already failed on `googlevideo.com` (e.g. HTTP 403 / 1 MiB cutoff).
pub fn resolve_download_stream_with_cookie(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
    excluded: &[InnerTubeClientId],
) -> Result<ResolvedStream, StreamError> {
    resolve_download_with_resilience(
        http,
        cookie,
        video_id,
        quality,
        excluded,
        innertube_protocol::global_health(),
        po_token::global_store(),
    )
}

/// Dependency-injected download stream resolver for deterministic testing.
pub fn resolve_download_with_resilience(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
    excluded: &[InnerTubeClientId],
    health: &ClientHealthTracker,
    pot_store: &PoTokenStore,
) -> Result<ResolvedStream, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }

    let active_pot = pot_store
        .get()
        .or_else(|| po_token::try_hydrate_from_local_provider_blocking(http, None));
    let pot_str = active_pot.as_ref().map(|e| e.po_token.as_str());
    let paired_visitor = active_pot
        .as_ref()
        .map(|e| e.visitor_data.as_str())
        .filter(|s| !s.is_empty());

    let ordered: Vec<InnerTubeClientId> = health
        .ordered_candidates(&InnerTubeClientId::DOWNLOAD_WATERFALL_ORDER)
        .into_iter()
        .filter(|c| !excluded.contains(c))
        .collect();

    let mut last_err = None;
    for client_id in ordered {
        let profile = client_id.profile();
        match resolve_once(
            http,
            profile,
            None,
            paired_visitor,
            pot_str,
            false,
            video_id,
            quality,
        ) {
            Ok(resolved) => {
                health.record_success(client_id);
                return Ok(resolved);
            }
            Err(e) => {
                let kind = classify_error(&e);
                log::info!(
                    "download {} resolve failed for {video_id}: {e}",
                    client_id.label()
                );
                if kind == FailureKind::Http403 || kind == FailureKind::Transient {
                    health.record_failure(client_id, kind);
                }
                last_err = Some(e);
            }
        }
    }

    // Fall back to authenticated VISIONOS only when anonymous clients couldn't serve
    // the track (e.g. age-restricted, private uploads, or member-only tracks).
    let trimmed_cookie = cookie.trim();
    let has_auth = !trimmed_cookie.is_empty() && sapisid_auth_header(trimmed_cookie).is_some();
    if has_auth && !excluded.contains(&InnerTubeClientId::VisionOs) {
        match resolve_once(
            http,
            &VISIONOS_PROFILE,
            Some(trimmed_cookie),
            paired_visitor,
            pot_str,
            false,
            video_id,
            quality,
        ) {
            Ok(resolved) => {
                health.record_success(InnerTubeClientId::VisionOs);
                return Ok(resolved);
            }
            Err(e) => {
                log::info!("authenticated download VISIONOS failed for {video_id}: {e}");
                last_err = Some(e);
            }
        }
    }

    Err(last_err.unwrap_or(StreamError::EmptyStream))
}

/// Dependency-injected stream resolution entrypoint for deterministic testing.
pub fn resolve_with_resilience(
    http: &reqwest::blocking::Client,
    cookie: &str,
    video_id: &str,
    quality: AudioQuality,
    health: &ClientHealthTracker,
    pot_store: &PoTokenStore,
) -> Result<ResolvedStream, StreamError> {
    if !is_valid_video_id(video_id) {
        return Err(StreamError::InvalidVideoId);
    }

    // Opportunistically hydrate from optional COBHAM_POT_PROVIDER_URL if empty.
    let active_pot = pot_store
        .get()
        .or_else(|| po_token::try_hydrate_from_local_provider_blocking(http, None));
    let pot_str = active_pot.as_ref().map(|e| e.po_token.as_str());
    let paired_visitor = active_pot
        .as_ref()
        .map(|e| e.visitor_data.as_str())
        .filter(|s| !s.is_empty());

    let trimmed_cookie = cookie.trim();
    let has_auth = !trimmed_cookie.is_empty() && sapisid_auth_header(trimmed_cookie).is_some();

    // Try authenticated VISIONOS first when signed in and healthy.
    if has_auth && health.is_healthy(InnerTubeClientId::VisionOs) {
        match resolve_once(
            http,
            &VISIONOS_PROFILE,
            Some(trimmed_cookie),
            paired_visitor,
            pot_str,
            false,
            video_id,
            quality,
        ) {
            Ok(resolved) => {
                health.record_success(InnerTubeClientId::VisionOs);
                return Ok(resolved);
            }
            Err(e) => {
                log::info!(
                    "authenticated VISIONOS resolve failed for {video_id}: {e}; trying waterfall"
                );
            }
        }
    }

    let ordered = health.ordered_candidates(&InnerTubeClientId::WATERFALL_ORDER);
    let mut last_err = None;

    for client_id in ordered {
        let profile = client_id.profile();
        let max_attempts = if client_id == InnerTubeClientId::VisionOs {
            2
        } else {
            1
        };

        for attempt in 0..max_attempts {
            match resolve_once(
                http,
                profile,
                None,
                if attempt == 0 { paired_visitor } else { None },
                pot_str,
                attempt > 0,
                video_id,
                quality,
            ) {
                Ok(resolved) => {
                    health.record_success(client_id);
                    return Ok(resolved);
                }
                Err(e) => {
                    let kind = classify_error(&e);
                    log::info!(
                        "{} resolve attempt {} failed for {video_id}: {e}",
                        client_id.label(),
                        attempt + 1
                    );
                    if attempt + 1 == max_attempts || kind == FailureKind::Http403 {
                        health.record_failure(client_id, kind);
                    }
                    last_err = Some(e);
                    if kind == FailureKind::VideoRefused {
                        break;
                    }
                }
            }
        }
    }

    Err(last_err.unwrap_or(StreamError::EmptyStream))
}

fn classify_error(err: &StreamError) -> FailureKind {
    match err {
        StreamError::Download {
            status: Some(403 | 410 | 429),
            ..
        } => FailureKind::Http403,
        StreamError::YtdlpFailed(reason) => {
            let lower = reason.to_ascii_lowercase();
            if lower.contains("bot") || lower.contains("confirm you") {
                FailureKind::Http403
            } else {
                FailureKind::VideoRefused
            }
        }
        StreamError::Download { .. } | StreamError::UnexpectedOutput(_) => FailureKind::Transient,
        StreamError::EmptyStream | StreamError::InvalidVideoId | StreamError::Cancelled => {
            FailureKind::VideoRefused
        }
        StreamError::YtdlpNotFound => FailureKind::Transient,
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_once(
    http: &reqwest::blocking::Client,
    profile: &InnerTubeClientProfile,
    cookie: Option<&str>,
    paired_visitor: Option<&str>,
    po_token: Option<&str>,
    force_refresh_visitor: bool,
    video_id: &str,
    quality: AudioQuality,
) -> Result<ResolvedStream, StreamError> {
    let visitor = if let Some(v) = paired_visitor.filter(|_| !force_refresh_visitor) {
        v.to_owned()
    } else {
        fetch_visitor_data(http, force_refresh_visitor).unwrap_or_default()
    };

    let spec = build_player_request(profile, video_id, &visitor, po_token, "en", "US");
    let mut req = http.post(spec.url).timeout(Duration::from_secs(12));
    for (k, v) in &spec.headers {
        req = req.header(*k, v);
    }
    if let Some(c) = cookie
        && let Some(auth) = sapisid_auth_header(c)
    {
        req = req
            .header("Cookie", c)
            .header("Authorization", auth)
            .header("X-Origin", ORIGIN)
            .header("X-Goog-AuthUser", "0");
    }

    let resp = req
        .json(&spec.body)
        .send()
        .map_err(|e| StreamError::Download {
            status: e.status().map(|s| s.as_u16()),
            detail: e.to_string(),
        })?;
    let status = resp.status();
    if !status.is_success() {
        return Err(StreamError::Download {
            status: Some(status.as_u16()),
            detail: format!(
                "InnerTube {} returned HTTP {}",
                profile.name,
                status.as_u16()
            ),
        });
    }
    let json: Value = resp
        .json()
        .map_err(|e| StreamError::UnexpectedOutput(e.to_string()))?;

    let mut resolved = select_audio_stream_for_profile(&json, quality, profile, po_token)?;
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
    select_audio_stream_for_profile(root, quality, &VISIONOS_PROFILE, None)
}

fn select_audio_stream_for_profile(
    root: &Value,
    quality: AudioQuality,
    profile: &InnerTubeClientProfile,
    po_token: Option<&str>,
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

    let track_loudness_db = extract_loudness_db(root, &Value::Null);

    let hls_manifest = root
        .pointer("/streamingData/hlsManifestUrl")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let effective_pot = profile.supports_po_token.then_some(po_token).flatten();

    // Rank tuple: (is_original_xtags, is_default_audio_track, ResolvedStream)
    let mut mp4_audio: Vec<(bool, bool, ResolvedStream)> = root
        .pointer("/streamingData/adaptiveFormats")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let raw_url = f.get("url")?.as_str()?.trim();
            if raw_url.is_empty() {
                return None;
            }
            let mime = f.get("mimeType")?.as_str()?;
            if !mime.starts_with("audio/mp4") {
                return None;
            }
            let is_original = f
                .get("xtags")
                .and_then(Value::as_str)
                .is_some_and(is_original_audio_xtags);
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
            let fmt_loudness = extract_loudness_db(root, f).or(track_loudness_db);
            let url = append_po_token_to_url(raw_url, effective_pot);
            Some((
                is_original,
                is_default,
                ResolvedStream {
                    url,
                    hls_url: hls_manifest.clone(),
                    video_hls_url: None,
                    mime_type: mime.to_owned(),
                    bitrate,
                    duration_secs: approx_dur,
                    content_length,
                    user_agent: profile.ua.to_owned(),
                    loudness_db: fmt_loudness,
                    client_id: Some(profile.kind),
                },
            ))
        })
        .collect();

    // Prefer `acont=original` tracks first, then `audioIsDefault`, to never select auto-dubs.
    if mp4_audio.iter().any(|(orig, _, _)| *orig) {
        mp4_audio.retain(|(orig, _, _)| *orig);
    } else if mp4_audio.iter().any(|(_, def, _)| *def) {
        mp4_audio.retain(|(_, def, _)| *def);
    }
    let mut mp4_audio: Vec<ResolvedStream> = mp4_audio.into_iter().map(|(_, _, s)| s).collect();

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
                user_agent: profile.ua.to_owned(),
                loudness_db: track_loudness_db,
                client_id: Some(profile.kind),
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

/// Re-export canonical `VISIONOS_USER_AGENT` for compatibility with callers.
pub fn default_user_agent() -> &'static str {
    VISIONOS_USER_AGENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::innertube_protocol::ANDROID_VR_PROFILE;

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
        assert_eq!(low.client_id, Some(InnerTubeClientId::VisionOs));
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
    fn prefers_original_xtags_over_dubbed_default_track() {
        let dub = "Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICYXI";
        let orig = "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw";
        let payload = json!({
            "playabilityStatus": { "status": "OK" },
            "streamingData": {
                "adaptiveFormats": [
                    {
                        "itag": 140,
                        "mimeType": "audio/mp4",
                        "bitrate": 130000,
                        "xtags": dub,
                        "audioTrack": { "audioIsDefault": true },
                        "url": "https://rr1.googlevideo.com/videoplayback?id=dub"
                    },
                    {
                        "itag": 140,
                        "mimeType": "audio/mp4",
                        "bitrate": 128000,
                        "xtags": orig,
                        "audioTrack": { "audioIsDefault": false },
                        "url": "https://rr1.googlevideo.com/videoplayback?id=orig"
                    }
                ]
            }
        });
        let chosen = select_audio_stream_for_profile(
            &payload,
            AudioQuality::High,
            &VISIONOS_PROFILE,
            Some("POT_TOKEN_XYZ"),
        )
        .unwrap();
        assert!(chosen.url.contains("id=orig"));
        assert!(chosen.url.contains("pot=POT_TOKEN_XYZ"));

        // ANDROID_VR should NOT append pot=
        let vr_chosen = select_audio_stream_for_profile(
            &payload,
            AudioQuality::High,
            &ANDROID_VR_PROFILE,
            Some("POT_TOKEN_XYZ"),
        )
        .unwrap();
        assert!(vr_chosen.url.contains("id=orig"));
        assert!(!vr_chosen.url.contains("pot="));
        assert_eq!(vr_chosen.client_id, Some(InnerTubeClientId::AndroidVr));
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
