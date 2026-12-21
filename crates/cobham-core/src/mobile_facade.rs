//! Shared mobile runtime facade used by `cobham-mobile-ffi` (BoltFFI),
//! `cobham-ios-ffi` (legacy C-ABI), and `cobham-android-jni` (legacy JNI).
//!
//! Centralizes pooled HTTP clients, locale/filter/quality normalization,
//! PO-Token management, stream health diagnostics, and HLS PCM stream slots so
//! iOS and Android bridges never duplicate runtime logic.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use serde::Serialize;

use crate::api::{Client, Filter, HttpClient};
use crate::hls_audio::{self, HlsAudioStream, HlsDownloadResult};
use crate::innertube_protocol::{self, ClientHealthStatus, FailureKind, InnerTubeClientId};
use crate::innertube_stream;
use crate::occasions::{self, ActiveOccasionResult, OccasionSpec, SeasonalMode};
use crate::po_token::{self, PoTokenSource, PoTokenStatus};
use crate::stream::{self, AudioQuality};
use crate::themes::{self, ThemeCatalogPayload};

/// Shared pooled HTTP client for YouTube Music API requests (reuses TLS & HTTP/2).
pub static API_HTTP: LazyLock<HttpClient> = LazyLock::new(Client::build_http_client);

/// Shared pooled HTTP client for audio streaming & HLS segments.
pub static STREAM_HTTP: LazyLock<HttpClient> = LazyLock::new(stream::http_client);

/// Normalizes an iOS/Android BCP-47 locale tag into a YouTube Music `hl` parameter.
pub fn normalize_hl(lang: &str) -> &'static str {
    let lower = lang.trim().to_ascii_lowercase();
    if lower == "vi" || lower.starts_with("vi-") {
        "vi"
    } else if lower == "zh-tw" || lower == "zh-hant" {
        "zh-TW"
    } else if lower == "zh-cn" || lower == "zh-hans" || lower == "zh" {
        "zh-CN"
    } else if lower == "ja" || lower.starts_with("ja-") {
        "ja"
    } else if lower == "ko" || lower.starts_with("ko-") {
        "ko"
    } else {
        "en"
    }
}

/// Builds a pooled YouTube Music API client for `cookie` + `lang`.
pub fn api_client(cookie: &str, lang: &str) -> Client {
    Client::with_http_locale(API_HTTP.clone(), cookie, normalize_hl(lang), "")
}

/// Builds a pooled YouTube Music API client with explicit country code `gl`.
pub fn api_client_gl(cookie: &str, lang: &str, gl: &str) -> Client {
    Client::with_http_locale(API_HTTP.clone(), cookie, normalize_hl(lang), gl)
}

/// Parses a search filter string into [`Filter`].
pub fn parse_filter(raw: &str) -> Filter {
    match raw.to_ascii_lowercase().as_str() {
        "videos" => Filter::Videos,
        "albums" => Filter::Albums,
        "artists" => Filter::Artists,
        "playlists" => Filter::Playlists,
        _ => Filter::Songs,
    }
}

/// Parses a quality tier string (`"low" | "medium" | "high"`) into [`AudioQuality`].
pub fn parse_quality(raw: &str) -> AudioQuality {
    match raw.to_ascii_lowercase().as_str() {
        "low" => AudioQuality::Low,
        "medium" => AudioQuality::Medium,
        _ => AudioQuality::High,
    }
}

/// Combined stream resilience diagnostics snapshot (PO-Token + InnerTube client health).
#[derive(Clone, Debug, Serialize)]
pub struct StreamHealthReport {
    pub po_token: PoTokenStatus,
    pub clients: Vec<ClientHealthStatus>,
}

/// Stores a WebView-minted PO-Token in the shared core cache and returns the updated status.
pub fn set_webview_po_token(
    po_token: &str,
    visitor_data: &str,
    ttl_secs: u64,
) -> Result<PoTokenStatus, String> {
    po_token::global_store().set(po_token, visitor_data, ttl_secs, PoTokenSource::WebView)?;
    Ok(po_token::global_store().status())
}

/// Clears any cached PO-Token (e.g. on sign-out or forced refresh).
pub fn clear_po_token() -> PoTokenStatus {
    po_token::global_store().clear();
    po_token::global_store().status()
}

/// Returns current PO-Token + InnerTube client circuit breaker health diagnostics.
pub fn stream_health_report() -> StreamHealthReport {
    StreamHealthReport {
        po_token: po_token::global_store().status(),
        clients: innertube_protocol::global_health().snapshot(),
    }
}

/// Records an external stream/download failure (e.g. HTTP 403 or 1 MiB cutoff on
/// `googlevideo.com`) against the shared InnerTube client circuit breaker so subsequent
/// resolutions immediately promote the next healthy client.
pub fn report_stream_failure(client_id: &str, kind: &str) -> Result<StreamHealthReport, String> {
    let client = InnerTubeClientId::parse(client_id)
        .ok_or_else(|| format!("unknown InnerTube client id: {client_id}"))?;
    let failure = FailureKind::parse(kind).unwrap_or(FailureKind::Http403);
    innertube_protocol::global_health().record_failure(client, failure);
    Ok(stream_health_report())
}

/// Parses a comma-separated list of InnerTube client IDs to exclude from resolution.
pub fn parse_client_ids(raw: &str) -> Vec<InnerTubeClientId> {
    raw.split(',')
        .filter_map(InnerTubeClientId::parse)
        .collect()
}

/// Downloads an Apple HLS audio stream (`.m3u8`) and remuxes all AAC segments into a
/// standard plain `.m4a` file at `dest_path`.
pub fn download_hls_to_m4a(
    hls_url: &str,
    user_agent: &str,
    dest_path: &str,
) -> Result<HlsDownloadResult, String> {
    let trimmed_dest = dest_path.trim();
    if trimmed_dest.is_empty() {
        return Err("empty destination path".to_owned());
    }
    hls_audio::download_hls_to_m4a(
        &STREAM_HTTP,
        hls_url,
        user_agent,
        std::path::Path::new(trimmed_dest),
    )
}

/// Returns the shared catalog of 14 cross-platform theme presets and 8 accent options.
pub fn theme_catalog() -> ThemeCatalogPayload {
    themes::theme_catalog()
}

/// Returns all 15 seasonal, holiday, and birthday atmosphere definitions.
pub fn occasion_catalog() -> Vec<OccasionSpec> {
    occasions::occasion_catalog()
}

/// Resolves the active seasonal/holiday/birthday atmosphere for a local Gregorian date
/// (`year`, `month`, `day`), user mode (`"auto" | "manual" | "off"`), optional `manual_id`,
/// and optional local birthday (`birthday_month` / `birthday_day`, `0` = unset).
pub fn resolve_active_occasion(
    year: i32,
    month: u8,
    day: u8,
    mode: &str,
    manual_id: &str,
    birthday_month: u8,
    birthday_day: u8,
) -> ActiveOccasionResult {
    occasions::resolve_active_occasion(
        year,
        month,
        day,
        SeasonalMode::parse(mode),
        manual_id.trim(),
        birthday_month,
        birthday_day,
    )
}

/// Metadata returned when opening a gapless HLS PCM audio stream handle.
#[derive(Clone, Debug, Serialize)]
pub struct OpenAudioStreamHandle {
    pub handle: u64,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: f64,
    pub actual_start_secs: f64,
}

struct AudioStreamSlot {
    cancelled: Arc<AtomicBool>,
    stream: Arc<Mutex<HlsAudioStream>>,
}

/// Process-wide handle table for active native HLS PCM streams.
pub struct AudioStreamRegistry {
    next_id: AtomicU64,
    slots: Mutex<HashMap<u64, AudioStreamSlot>>,
}

static GLOBAL_AUDIO_STREAMS: LazyLock<AudioStreamRegistry> =
    LazyLock::new(AudioStreamRegistry::new);

/// Returns the shared HLS audio stream handle registry.
pub fn audio_streams() -> &'static AudioStreamRegistry {
    &GLOBAL_AUDIO_STREAMS
}

impl AudioStreamRegistry {
    fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            slots: Mutex::new(HashMap::new()),
        }
    }

    /// Opens an HLS PCM audio stream from a direct `.m3u8` URL.
    pub fn open(
        &self,
        hls_url: &str,
        user_agent: &str,
        start_secs: f64,
    ) -> Result<OpenAudioStreamHandle, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let (stream, info) = HlsAudioStream::open(
            STREAM_HTTP.clone(),
            hls_url,
            user_agent,
            start_secs.max(0.0),
            Arc::clone(&cancelled),
        )?;
        self.register(stream, info, cancelled)
    }

    /// Opens an HLS PCM audio stream with automatic mid-stream HTTP 403/410 playlist refresh.
    pub fn open_with_refresh(
        &self,
        hls_url: &str,
        user_agent: &str,
        start_secs: f64,
        video_id: String,
        cookie: String,
        quality: AudioQuality,
    ) -> Result<OpenAudioStreamHandle, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let http_refresh = STREAM_HTTP.clone();
        let refresh: hls_audio::RefreshHlsFn = Arc::new(move || {
            let resolved = innertube_stream::resolve_ios_stream_with_cookie(
                &http_refresh,
                &cookie,
                &video_id,
                quality,
            )
            .map_err(|e| e.to_string())?;
            let url = resolved
                .hls_url
                .ok_or_else(|| "refreshed stream had no HLS playlist".to_owned())?;
            Ok((url, resolved.user_agent))
        });
        let (stream, info) = HlsAudioStream::open_with_refresh(
            STREAM_HTTP.clone(),
            hls_url,
            user_agent,
            start_secs.max(0.0),
            Arc::clone(&cancelled),
            Some(refresh),
        )?;
        self.register(stream, info, cancelled)
    }

    fn register(
        &self,
        stream: HlsAudioStream,
        info: hls_audio::HlsStreamInfo,
        cancelled: Arc<AtomicBool>,
    ) -> Result<OpenAudioStreamHandle, String> {
        let handle = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut map = self
            .slots
            .lock()
            .map_err(|_| "audio stream table poisoned".to_owned())?;
        map.insert(
            handle,
            AudioStreamSlot {
                cancelled,
                stream: Arc::new(Mutex::new(stream)),
            },
        );
        Ok(OpenAudioStreamHandle {
            handle,
            sample_rate: info.sample_rate,
            channels: info.channels,
            duration_secs: info.duration_secs,
            actual_start_secs: info.actual_start_secs,
        })
    }

    /// Reads interleaved `f32` PCM samples into `out_pcm`. Returns frames written (`>= 0`) or `Err`.
    pub fn read_into(&self, handle: u64, out_pcm: &mut [f32]) -> Result<usize, String> {
        let (frames, _) = self.read_into_with_channels(handle, out_pcm)?;
        Ok(frames)
    }

    /// Reads interleaved `f32` PCM samples into `out_pcm` and returns `(frames_written, channels)`.
    pub fn read_into_with_channels(
        &self,
        handle: u64,
        out_pcm: &mut [f32],
    ) -> Result<(usize, u16), String> {
        let stream_arc = self.get_stream(handle)?;
        let mut stream = stream_arc
            .lock()
            .map_err(|_| "audio stream poisoned".to_owned())?;
        let channels = stream.channels();
        let frames = stream.read_frames(out_pcm)?;
        Ok((frames, channels))
    }

    /// Seeks an open HLS stream to `target_secs`.
    pub fn seek(&self, handle: u64, target_secs: f64) -> Result<f64, String> {
        let stream_arc = self.get_stream(handle)?;
        let mut stream = stream_arc
            .lock()
            .map_err(|_| "audio stream poisoned".to_owned())?;
        stream.seek(target_secs)
    }

    /// Cancels and removes an open HLS stream handle.
    pub fn close(&self, handle: u64) {
        if let Ok(mut map) = self.slots.lock()
            && let Some(slot) = map.remove(&handle)
        {
            slot.cancelled.store(true, Ordering::Relaxed);
        }
    }

    fn get_stream(&self, handle: u64) -> Result<Arc<Mutex<HlsAudioStream>>, String> {
        let map = self
            .slots
            .lock()
            .map_err(|_| "audio stream table poisoned".to_owned())?;
        let slot = map
            .get(&handle)
            .ok_or_else(|| "invalid audio stream handle".to_owned())?;
        if slot.cancelled.load(Ordering::Relaxed) {
            return Err("audio stream cancelled".to_owned());
        }
        Ok(Arc::clone(&slot.stream))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_locales_and_parses_enums() {
        assert_eq!(normalize_hl("vi-VN"), "vi");
        assert_eq!(normalize_hl("zh-TW"), "zh-TW");
        assert_eq!(normalize_hl("zh-Hans"), "zh-CN");
        assert_eq!(normalize_hl("ja-JP"), "ja");
        assert_eq!(normalize_hl("ko-KR"), "ko");
        assert_eq!(normalize_hl("fr-FR"), "en");

        assert_eq!(parse_quality("low"), AudioQuality::Low);
        assert_eq!(parse_quality("MEDIUM"), AudioQuality::Medium);
        assert_eq!(parse_quality("unknown"), AudioQuality::High);
    }

    #[test]
    fn audio_registry_rejects_unknown_handle() {
        let mut buf = [0.0_f32; 32];
        assert!(audio_streams().read_into(999_999, &mut buf).is_err());
        assert!(audio_streams().seek(999_999, 10.0).is_err());
        audio_streams().close(999_999);
    }

    #[test]
    fn theme_and_occasion_facade_exports_full_catalogs() {
        let themes = theme_catalog();
        assert_eq!(themes.presets.len(), 14);
        assert!(themes.accents.iter().any(|a| a.id == "dynamic_cover"));

        let occs = occasion_catalog();
        assert_eq!(occs.len(), 15);

        let tet = resolve_active_occasion(2025, 1, 29, "auto", "", 0, 0);
        assert_eq!(tet.occasion.as_ref().map(|o| o.id.as_str()), Some("tet"));

        let bday = resolve_active_occasion(2025, 1, 29, "auto", "", 1, 29);
        assert_eq!(
            bday.occasion.as_ref().map(|o| o.id.as_str()),
            Some("birthday")
        );

        let off = resolve_active_occasion(2025, 1, 29, "off", "", 1, 29);
        assert!(off.occasion.is_none());
    }
}
