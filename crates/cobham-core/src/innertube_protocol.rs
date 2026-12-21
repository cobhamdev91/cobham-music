//! Sans-IO YouTube InnerTube protocol definitions, format selection, and session
//! circuit breaker shared across Desktop (async), iOS, and Android (blocking).
//!
//! Keeping request construction, response parsing, original-track detection,
//! PO-Token attachment, and client health tracking transport-agnostic guarantees
//! identical stream resilience behavior across every platform.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const ORIGIN: &str = "https://www.youtube.com";
pub const VISITOR_URL: &str = "https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false";
pub const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
pub const NEXT_URL: &str = "https://youtubei.googleapis.com/youtubei/v1/next?prettyPrint=false";

pub const VISIONOS_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) \
    AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
pub const ANDROID_VR_USER_AGENT: &str =
    "com.google.android.apps.youtube.vr.pico/1.73.21 (Linux; U; Android 10; A8110 Build/QKQ1) gzip";
pub const IOS_PRODUCER_USER_AGENT: &str = "com.google.ios.youtubeproducer/0.147.945 \
    (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";
pub const TV_EMBEDDED_USER_AGENT: &str = "Mozilla/5.0 (ChromiumStylePlatform) Cobalt/Version";
pub const WEB_REMIX_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

/// Cooldown after HTTP 403 or 1 MiB stream cutoff (15 minutes).
pub const HARD_FAILURE_COOLDOWN_SECS: u64 = 15 * 60;
/// Cooldown after consecutive transient failures (5 minutes).
pub const TRANSIENT_COOLDOWN_SECS: u64 = 5 * 60;
/// Number of consecutive transient failures before tripping cooldown.
pub const TRANSIENT_FAILURE_THRESHOLD: u32 = 2;

/// Canonical InnerTube client identifiers supported across Desktop and Mobile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InnerTubeClientId {
    VisionOs,
    AndroidVr,
    IosProducer,
    TvEmbedded,
    WebRemix,
}

impl InnerTubeClientId {
    /// Stable display label for logs and diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::VisionOs => "visionOS",
            Self::AndroidVr => "Android VR",
            Self::IosProducer => "iOS Producer",
            Self::TvEmbedded => "TV Embedded",
            Self::WebRemix => "Web Music",
        }
    }

    /// Canonical fallback order for pure-Rust anonymous/direct playback.
    pub const WATERFALL_ORDER: [Self; 4] = [
        Self::VisionOs,
        Self::AndroidVr,
        Self::IosProducer,
        Self::TvEmbedded,
    ];

    /// Preferred fallback order for progressive `.m4a` offline downloads.
    /// `ANDROID_VR` returns unciphered direct `audio/mp4` URLs without requiring
    /// a PO-Token or web cookie, avoiding YouTube's HTTP 403 / 1 MiB cutoff on
    /// `VISIONOS` progressive URLs.
    pub const DOWNLOAD_WATERFALL_ORDER: [Self; 4] = [
        Self::AndroidVr,
        Self::IosProducer,
        Self::VisionOs,
        Self::TvEmbedded,
    ];

    /// Parses a serialized snake_case client identifier (e.g. `"vision_os"`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "vision_os" | "visionos" => Some(Self::VisionOs),
            "android_vr" | "androidvr" => Some(Self::AndroidVr),
            "ios_producer" | "iosproducer" => Some(Self::IosProducer),
            "tv_embedded" | "tvembedded" => Some(Self::TvEmbedded),
            "web_remix" | "webremix" => Some(Self::WebRemix),
            _ => None,
        }
    }

    /// Returns the static client profile for this identifier.
    pub const fn profile(self) -> &'static InnerTubeClientProfile {
        match self {
            Self::VisionOs => &VISIONOS_PROFILE,
            Self::AndroidVr => &ANDROID_VR_PROFILE,
            Self::IosProducer => &IOS_PRODUCER_PROFILE,
            Self::TvEmbedded => &TV_EMBEDDED_PROFILE,
            Self::WebRemix => &WEB_REMIX_PROFILE,
        }
    }
}

/// Static InnerTube client fingerprint matching `yt-dlp` / InnerTube specifications.
#[derive(Clone, Copy, Debug)]
pub struct InnerTubeClientProfile {
    pub kind: InnerTubeClientId,
    pub name: &'static str,
    pub id: &'static str,
    pub version: &'static str,
    pub ua: &'static str,
    pub device_make: &'static str,
    pub device_model: &'static str,
    pub os_name: &'static str,
    pub os_version: &'static str,
    pub android_sdk_version: Option<u32>,
    pub supports_hls: bool,
    pub supports_opus: bool,
    pub supports_po_token: bool,
}

pub const VISIONOS_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    kind: InnerTubeClientId::VisionOs,
    name: "VISIONOS",
    id: "101",
    version: "1.02",
    ua: VISIONOS_USER_AGENT,
    device_make: "Apple",
    device_model: "RealityDevice17,1",
    os_name: "visionOS",
    os_version: "26.5.23O471",
    android_sdk_version: None,
    supports_hls: true,
    supports_opus: true,
    supports_po_token: true,
};

/// Unciphered Opus/AAC client requiring neither JS signature deciphering nor a PO-Token.
pub const ANDROID_VR_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    kind: InnerTubeClientId::AndroidVr,
    name: "ANDROID_VR",
    id: "28",
    version: "1.73.21",
    ua: ANDROID_VR_USER_AGENT,
    device_make: "Pico",
    device_model: "A8110",
    os_name: "Android",
    os_version: "10",
    android_sdk_version: Some(29),
    supports_hls: false,
    supports_opus: true,
    supports_po_token: false,
};

/// Apple client that plays Made-for-Kids tracks refused by `VISIONOS`.
pub const IOS_PRODUCER_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    kind: InnerTubeClientId::IosProducer,
    name: "IOS_PRODUCER",
    id: "92",
    version: "0.147.945",
    ua: IOS_PRODUCER_USER_AGENT,
    device_make: "Apple",
    device_model: "iPhone16,2",
    os_name: "iPhone",
    os_version: "18.3.2.22D82",
    android_sdk_version: None,
    supports_hls: true,
    supports_opus: false,
    supports_po_token: true,
};

/// Embedded TV fallback client for regional or mobile-client refusals.
pub const TV_EMBEDDED_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    kind: InnerTubeClientId::TvEmbedded,
    name: "TVHTML5_SIMPLY_EMBEDDED_PLAYER",
    id: "85",
    version: "2.0",
    ua: TV_EMBEDDED_USER_AGENT,
    device_make: "Cobalt",
    device_model: "Cobalt",
    os_name: "Linux",
    os_version: "1.0",
    android_sdk_version: None,
    supports_hls: false,
    supports_opus: true,
    supports_po_token: true,
};

pub const WEB_REMIX_PROFILE: InnerTubeClientProfile = InnerTubeClientProfile {
    kind: InnerTubeClientId::WebRemix,
    name: "WEB_REMIX",
    id: "67",
    version: "1.20260707.12.00",
    ua: WEB_REMIX_USER_AGENT,
    device_make: "",
    device_model: "",
    os_name: "Windows",
    os_version: "10.0",
    android_sdk_version: None,
    supports_hls: false,
    supports_opus: true,
    supports_po_token: true,
};

/// Transport-agnostic `/youtubei/v1/player` HTTP request specification.
#[derive(Clone, Debug)]
pub struct PlayerRequestSpec {
    pub url: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Value,
}

/// Builds a canonical InnerTube `/player` request with optional `visitorData` and `poToken`.
pub fn build_player_request(
    profile: &InnerTubeClientProfile,
    video_id: &str,
    visitor_data: &str,
    po_token: Option<&str>,
    hl: &str,
    gl: &str,
) -> PlayerRequestSpec {
    let mut client_ctx = json!({
        "clientName": profile.name,
        "clientVersion": profile.version,
        "userAgent": profile.ua,
        "osName": profile.os_name,
        "osVersion": profile.os_version,
        "hl": if hl.is_empty() { "en" } else { hl },
        "gl": if gl.is_empty() { "US" } else { gl },
    });
    if !profile.device_make.is_empty() {
        client_ctx["deviceMake"] = Value::String(profile.device_make.to_owned());
    }
    if !profile.device_model.is_empty() {
        client_ctx["deviceModel"] = Value::String(profile.device_model.to_owned());
    }
    if let Some(sdk) = profile.android_sdk_version {
        client_ctx["androidSdkVersion"] = Value::from(sdk);
    }
    let vd = visitor_data.trim();
    if !vd.is_empty() {
        client_ctx["visitorData"] = Value::String(vd.to_owned());
    }

    let mut context = json!({ "client": client_ctx });
    if profile.kind == InnerTubeClientId::TvEmbedded {
        context["thirdParty"] = json!({ "embedUrl": ORIGIN });
    }

    let mut body = json!({
        "context": context,
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
    });

    if profile.supports_po_token
        && let Some(pot) = po_token.map(str::trim).filter(|s| !s.is_empty())
    {
        body["serviceIntegrityDimensions"] = json!({ "poToken": pot });
    }

    let mut headers = vec![
        ("User-Agent", profile.ua.to_owned()),
        ("X-YouTube-Client-Name", profile.id.to_owned()),
        ("X-YouTube-Client-Version", profile.version.to_owned()),
        ("Origin", ORIGIN.to_owned()),
    ];
    if !vd.is_empty() {
        headers.push(("X-Goog-Visitor-Id", vd.to_owned()));
    }

    PlayerRequestSpec {
        url: PLAYER_URL,
        headers,
        body,
    }
}

/// Returns `true` when `xtags` (URL-safe base64 protobuf) marks an original audio track
/// (`acont=original`), filtering out auto-dubbed tracks (`acont=dubbed` / `acont=dubbed-auto`).
pub fn is_original_audio_xtags(xtags: &str) -> bool {
    const PAIR: &[u8] = b"\x05acont\x12\x08original";
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(xtags.trim_end_matches('='))
        .is_ok_and(|bytes| bytes.windows(PAIR.len()).any(|w| w == PAIR))
}

/// Extracts loudness offset (dB above YouTube's -14 LUFS target) from a format entry,
/// falling back to the track-level `playerConfig.audioConfig`.
pub fn extract_loudness_db(root: &Value, format: &Value) -> Option<f32> {
    format
        .get("loudnessDb")
        .and_then(Value::as_f64)
        .or_else(|| {
            let ac = root.pointer("/playerConfig/audioConfig")?;
            ac.get("loudnessDb").and_then(Value::as_f64).or_else(|| {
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
        })
        .map(|v| v as f32)
        .filter(|v| v.is_finite())
}

/// Picks the audio format matching `itag`, preferring original (`acont=original`) over
/// default (`audioIsDefault`) over first match.
pub fn select_audio_format_by_itag(formats: &[Value], itag: u64) -> Option<&Value> {
    let same = || formats.iter().filter(move |f| f["itag"] == itag);
    same()
        .find(|f| f["xtags"].as_str().is_some_and(is_original_audio_xtags))
        .or_else(|| same().find(|f| f["audioTrack"]["audioIsDefault"] == true))
        .or_else(|| same().next())
}

/// Safely appends `&pot=<token>` to a `googlevideo.com` stream URL if a PO-Token is
/// available and `pot=` is not already present.
pub fn append_po_token_to_url(url: &str, po_token: Option<&str>) -> String {
    let Some(pot) = po_token.map(str::trim).filter(|s| !s.is_empty()) else {
        return url.to_owned();
    };
    let Ok(mut parsed) = reqwest::Url::parse(url) else {
        return url.to_owned();
    };
    let is_googlevideo = parsed
        .host_str()
        .is_some_and(|h| h == "googlevideo.com" || h.ends_with(".googlevideo.com"));
    if !is_googlevideo {
        return url.to_owned();
    }
    let already_has_pot = parsed.query_pairs().any(|(k, _)| k == "pot");
    if already_has_pot {
        return url.to_owned();
    }
    parsed.query_pairs_mut().append_pair("pot", pot);
    parsed.into()
}

/// Selects the matching audio rendition URI for `group` (e.g. `"234"`) from an Apple HLS master playlist.
pub fn parse_hls_audio_playlist(master: &str, group: &str, track: Option<&str>) -> Option<String> {
    let group_tag = format!("GROUP-ID=\"{group}\"");
    let renditions = || {
        master.lines().filter(|l| {
            l.starts_with("#EXT-X-MEDIA:")
                && l.contains("TYPE=AUDIO")
                && l.contains(&group_tag)
                && l.contains("URI=\"")
        })
    };
    let wanted = track.map(|t| format!("YT-EXT-AUDIO-CONTENT-ID=\"{t}\""));
    let line = wanted
        .and_then(|w| renditions().find(|l| l.contains(&w)))
        .or_else(|| renditions().next())?;
    let rest = &line[line.find("URI=\"")? + 5..];
    Some(rest[..rest.find('"')?].to_owned())
}

/// Parses an HLS media playlist into `(start_secs, segment_url)` entries and total duration.
pub fn parse_hls_segments(media: &str) -> (Vec<(f64, String)>, f64) {
    let (mut out, mut at, mut dur) = (Vec::new(), 0.0, 0.0);
    for line in media.lines().map(str::trim) {
        if let Some(d) = line.strip_prefix("#EXTINF:") {
            dur = d
                .split(',')
                .next()
                .and_then(|d| d.trim().parse().ok())
                .unwrap_or(0.0);
        } else if !line.is_empty() && !line.starts_with('#') {
            out.push((at, line.to_owned()));
            at += dur;
            dur = 0.0;
        }
    }
    (out, at)
}

/// Failure category used by [`ClientHealthTracker`] to decide cooldown behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    /// HTTP 403 / 410 or bot check on the stream/player endpoint.
    Http403,
    /// Progressive file stream truncated at ~1 MiB (YouTube PO-Token experiment).
    Cutoff1MiB,
    /// Video-specific refusal (`UNPLAYABLE`, `LOGIN_REQUIRED`) — does not penalize client health.
    VideoRefused,
    /// Network timeout, 5xx, or parse glitch.
    Transient,
}

impl FailureKind {
    /// Parses a serialized snake_case failure kind (defaults to `Http403` for `"403"` / `"http_403"`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "http_403" | "403" | "http_410" | "410" => Some(Self::Http403),
            "cutoff_1_mib" | "cutoff" | "truncated" => Some(Self::Cutoff1MiB),
            "video_refused" | "refused" => Some(Self::VideoRefused),
            "transient" | "network" => Some(Self::Transient),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ClientHealthEntry {
    consecutive_failures: u32,
    cooldown_until_unix: u64,
    last_failure: Option<FailureKind>,
    successes: u64,
    failures: u64,
}

/// Serializable diagnostic snapshot for a single InnerTube client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientHealthStatus {
    pub client: InnerTubeClientId,
    pub label: String,
    pub healthy: bool,
    pub cooldown_remaining_secs: u64,
    pub consecutive_failures: u32,
    pub successes: u64,
    pub failures: u64,
    pub last_failure: Option<FailureKind>,
}

/// Session-scoped circuit breaker tracking InnerTube client health across calls.
#[derive(Default)]
pub struct ClientHealthTracker {
    entries: RwLock<HashMap<InnerTubeClientId, ClientHealthEntry>>,
}

static GLOBAL_HEALTH: LazyLock<ClientHealthTracker> = LazyLock::new(ClientHealthTracker::default);

/// Returns the shared process-wide InnerTube client health tracker.
pub fn global_health() -> &'static ClientHealthTracker {
    &GLOBAL_HEALTH
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl ClientHealthTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks `client` healthy and resets any active cooldown.
    pub fn record_success(&self, client: InnerTubeClientId) {
        if let Ok(mut map) = self.entries.write() {
            let entry = map.entry(client).or_default();
            entry.consecutive_failures = 0;
            entry.cooldown_until_unix = 0;
            entry.last_failure = None;
            entry.successes = entry.successes.saturating_add(1);
        }
    }

    /// Records a failure using the current wall clock.
    pub fn record_failure(&self, client: InnerTubeClientId, kind: FailureKind) {
        self.record_failure_at(client, kind, unix_now());
    }

    /// Records a failure at an explicit Unix timestamp (deterministic for tests).
    pub fn record_failure_at(&self, client: InnerTubeClientId, kind: FailureKind, now_unix: u64) {
        if kind == FailureKind::VideoRefused {
            return;
        }
        if let Ok(mut map) = self.entries.write() {
            let entry = map.entry(client).or_default();
            entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);
            entry.failures = entry.failures.saturating_add(1);
            entry.last_failure = Some(kind);
            match kind {
                FailureKind::Http403 | FailureKind::Cutoff1MiB => {
                    entry.cooldown_until_unix = now_unix.saturating_add(HARD_FAILURE_COOLDOWN_SECS);
                }
                FailureKind::Transient => {
                    if entry.consecutive_failures >= TRANSIENT_FAILURE_THRESHOLD {
                        entry.cooldown_until_unix =
                            now_unix.saturating_add(TRANSIENT_COOLDOWN_SECS);
                    }
                }
                FailureKind::VideoRefused => {}
            }
        }
    }

    /// Returns whether `client` is currently outside any failure cooldown window.
    pub fn is_healthy(&self, client: InnerTubeClientId) -> bool {
        self.is_healthy_at(client, unix_now())
    }

    /// Returns whether `client` is healthy at `now_unix`.
    pub fn is_healthy_at(&self, client: InnerTubeClientId, now_unix: u64) -> bool {
        let Ok(map) = self.entries.read() else {
            return true;
        };
        map.get(&client)
            .is_none_or(|e| now_unix >= e.cooldown_until_unix)
    }

    /// Returns `candidates` reordered so healthy clients are tried first and cooled-down
    /// clients remain at the tail as last-resort fallbacks (never permanently locked out).
    pub fn ordered_candidates(&self, candidates: &[InnerTubeClientId]) -> Vec<InnerTubeClientId> {
        self.ordered_candidates_at(candidates, unix_now())
    }

    /// Deterministic version of [`Self::ordered_candidates`] evaluated at `now_unix`.
    pub fn ordered_candidates_at(
        &self,
        candidates: &[InnerTubeClientId],
        now_unix: u64,
    ) -> Vec<InnerTubeClientId> {
        let mut healthy = Vec::with_capacity(candidates.len());
        let mut cooling = Vec::new();
        for &c in candidates {
            if self.is_healthy_at(c, now_unix) {
                healthy.push(c);
            } else {
                cooling.push(c);
            }
        }
        healthy.extend(cooling);
        healthy
    }

    /// Returns diagnostic health status for all waterfall clients.
    pub fn snapshot(&self) -> Vec<ClientHealthStatus> {
        self.snapshot_at(unix_now())
    }

    /// Deterministic snapshot evaluated at `now_unix`.
    pub fn snapshot_at(&self, now_unix: u64) -> Vec<ClientHealthStatus> {
        let map = self.entries.read().ok();
        InnerTubeClientId::WATERFALL_ORDER
            .iter()
            .map(|&client| {
                let entry = map.as_ref().and_then(|m| m.get(&client));
                let remaining = entry
                    .map(|e| e.cooldown_until_unix.saturating_sub(now_unix))
                    .unwrap_or(0);
                ClientHealthStatus {
                    client,
                    label: client.label().to_owned(),
                    healthy: remaining == 0,
                    cooldown_remaining_secs: remaining,
                    consecutive_failures: entry.map(|e| e.consecutive_failures).unwrap_or(0),
                    successes: entry.map(|e| e.successes).unwrap_or(0),
                    failures: entry.map(|e| e.failures).unwrap_or(0),
                    last_failure: entry.and_then(|e| e.last_failure),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_original_vs_dubbed_audio_xtags() {
        let dub = "Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICYXI";
        let orig = "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw";
        assert!(is_original_audio_xtags(orig));
        assert!(!is_original_audio_xtags(dub));
        assert!(!is_original_audio_xtags("not_valid_base64!!!"));
    }

    #[test]
    fn builds_player_request_with_po_token_and_android_sdk() {
        let spec = build_player_request(
            &VISIONOS_PROFILE,
            "dQw4w9WgXcQ",
            "Cgt2aXNpdG9y",
            Some("MnS-testPot123"),
            "vi",
            "VN",
        );
        assert_eq!(spec.body["videoId"], "dQw4w9WgXcQ");
        assert_eq!(
            spec.body["serviceIntegrityDimensions"]["poToken"],
            "MnS-testPot123"
        );
        assert_eq!(
            spec.body["context"]["client"]["visitorData"],
            "Cgt2aXNpdG9y"
        );

        // ANDROID_VR does not attach PO-Token and carries androidSdkVersion = 29.
        let vr = build_player_request(
            &ANDROID_VR_PROFILE,
            "dQw4w9WgXcQ",
            "",
            Some("MnS-testPot123"),
            "en",
            "US",
        );
        assert_eq!(vr.body["context"]["client"]["androidSdkVersion"], 29);
        assert!(vr.body.get("serviceIntegrityDimensions").is_none());
    }

    #[test]
    fn appends_po_token_only_to_googlevideo_urls_once() {
        let gurl = "https://rr1---sn-abc.googlevideo.com/videoplayback?itag=140&expire=999";
        let with_pot = append_po_token_to_url(gurl, Some("POT_123"));
        assert!(with_pot.contains("pot=POT_123"));
        // Idempotent when already present
        assert_eq!(append_po_token_to_url(&with_pot, Some("OTHER")), with_pot);
        // Never leaks PO-Token to third-party podcast hosts
        let third_party = "https://cdn.podcast.example/ep1.mp3";
        assert_eq!(
            append_po_token_to_url(third_party, Some("POT_123")),
            third_party
        );
    }

    #[test]
    fn circuit_breaker_demotes_403_client_and_recovers_after_cooldown() {
        let tracker = ClientHealthTracker::new();
        let base = &InnerTubeClientId::WATERFALL_ORDER;

        assert_eq!(
            tracker.ordered_candidates_at(base, 1_000)[0],
            InnerTubeClientId::VisionOs
        );

        // Hard 403 demotes VisionOs to tail immediately while keeping it as last resort.
        tracker.record_failure_at(InnerTubeClientId::VisionOs, FailureKind::Http403, 1_000);
        let ordered = tracker.ordered_candidates_at(base, 1_010);
        assert_eq!(ordered[0], InnerTubeClientId::AndroidVr);
        assert_eq!(*ordered.last().unwrap(), InnerTubeClientId::VisionOs);

        // Single transient failure does not trip cooldown; second one does.
        tracker.record_failure_at(InnerTubeClientId::AndroidVr, FailureKind::Transient, 1_010);
        assert!(tracker.is_healthy_at(InnerTubeClientId::AndroidVr, 1_015));
        tracker.record_failure_at(InnerTubeClientId::AndroidVr, FailureKind::Transient, 1_020);
        assert!(!tracker.is_healthy_at(InnerTubeClientId::AndroidVr, 1_025));

        // Cooldown expires cleanly.
        assert!(tracker.is_healthy_at(
            InnerTubeClientId::VisionOs,
            1_000 + HARD_FAILURE_COOLDOWN_SECS
        ));

        // Explicit success resets immediately.
        tracker.record_success(InnerTubeClientId::AndroidVr);
        assert!(tracker.is_healthy_at(InnerTubeClientId::AndroidVr, 1_025));
    }

    #[test]
    fn video_refusal_does_not_penalize_client_health() {
        let tracker = ClientHealthTracker::new();
        tracker.record_failure_at(InnerTubeClientId::VisionOs, FailureKind::VideoRefused, 500);
        assert!(tracker.is_healthy_at(InnerTubeClientId::VisionOs, 501));
    }

    #[test]
    fn download_waterfall_prioritizes_android_vr_and_parses_identifiers() {
        assert_eq!(
            InnerTubeClientId::DOWNLOAD_WATERFALL_ORDER[0],
            InnerTubeClientId::AndroidVr
        );
        assert_eq!(
            InnerTubeClientId::parse("vision_os"),
            Some(InnerTubeClientId::VisionOs)
        );
        assert_eq!(
            InnerTubeClientId::parse("ANDROID_VR"),
            Some(InnerTubeClientId::AndroidVr)
        );
        assert_eq!(InnerTubeClientId::parse("unknown"), None);
        assert_eq!(FailureKind::parse("http_403"), Some(FailureKind::Http403));
        assert_eq!(
            FailureKind::parse("cutoff_1_mib"),
            Some(FailureKind::Cutoff1MiB)
        );
    }
}
