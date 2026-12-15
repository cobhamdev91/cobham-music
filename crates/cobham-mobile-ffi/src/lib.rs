//! Unified zero-copy BoltFFI bridge exposing `cobham-core` to both native
//! **Swift (iOS)** and **Kotlin (Android)** from a single Rust crate.
//!
//! Unlike the legacy JSON-envelope bridges (`cobham-ios-ffi`, `cobham-android-jni`),
//! every record and error here crosses the FFI boundary natively with zero JSON
//! serialization overhead and zero duplicated Swift/Kotlin model boilerplate.

use boltffi::{data, error, export};
use cobham_core::api::{Item, Kind};
use cobham_core::eq;
use cobham_core::innertube_protocol::{ClientHealthStatus, FailureKind, InnerTubeClientId};
use cobham_core::innertube_stream::{self, ResolvedStream};
use cobham_core::mobile_facade::{
    self, API_HTTP, OpenAudioStreamHandle, STREAM_HTTP, api_client, audio_streams, parse_filter,
    parse_quality,
};
use cobham_core::occasions::{
    ActiveOccasionResult, LunarDate, OccasionKind, OccasionSpec, ParticleKind,
};
use cobham_core::po_token::{PoTokenSource, PoTokenStatus};
use cobham_core::sponsorblock;
use cobham_core::themes::{AccentPresetSpec, LocalizedText, NowPlayingStyle, ThemePresetSpec};

boltffi::scaffolding!();

/// Structured error thrown natively as `Error` in Swift and `Exception` in Kotlin.
#[error]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MobileError {
    InvalidInput(String),
    Core(String),
}

impl std::fmt::Display for MobileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::Core(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for MobileError {}

/// Diagnostic status of the active Proof-of-Origin (PO) token cache.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobilePoTokenStatus {
    pub active: bool,
    pub has_visitor_data: bool,
    pub source: Option<String>,
    pub expires_in_secs: u64,
}

impl From<PoTokenStatus> for MobilePoTokenStatus {
    fn from(s: PoTokenStatus) -> Self {
        let source = s.source.map(|src| {
            match src {
                PoTokenSource::WebView => "web_view",
                PoTokenSource::EnvOverride => "env_override",
                PoTokenSource::LocalProvider => "local_provider",
            }
            .to_owned()
        });
        Self {
            active: s.active,
            has_visitor_data: s.has_visitor_data,
            source,
            expires_in_secs: s.expires_in_secs,
        }
    }
}

/// Circuit breaker health snapshot for a single InnerTube client.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileClientHealth {
    pub client: String,
    pub label: String,
    pub healthy: bool,
    pub cooldown_remaining_secs: u64,
    pub consecutive_failures: u32,
    pub successes: u64,
    pub failures: u64,
    pub last_failure: Option<String>,
}

fn client_id_str(id: InnerTubeClientId) -> &'static str {
    match id {
        InnerTubeClientId::VisionOs => "vision_os",
        InnerTubeClientId::AndroidVr => "android_vr",
        InnerTubeClientId::IosProducer => "ios_producer",
        InnerTubeClientId::TvEmbedded => "tv_embedded",
        InnerTubeClientId::WebRemix => "web_remix",
    }
}

fn failure_kind_str(kind: FailureKind) -> &'static str {
    match kind {
        FailureKind::Http403 => "http_403",
        FailureKind::Cutoff1MiB => "cutoff_1_mib",
        FailureKind::VideoRefused => "video_refused",
        FailureKind::Transient => "transient",
    }
}

impl From<ClientHealthStatus> for MobileClientHealth {
    fn from(c: ClientHealthStatus) -> Self {
        Self {
            client: client_id_str(c.client).to_owned(),
            label: c.label,
            healthy: c.healthy,
            cooldown_remaining_secs: c.cooldown_remaining_secs,
            consecutive_failures: c.consecutive_failures,
            successes: c.successes,
            failures: c.failures,
            last_failure: c.last_failure.map(|k| failure_kind_str(k).to_owned()),
        }
    }
}

/// Combined PO-Token and InnerTube multi-client waterfall diagnostics.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileStreamHealth {
    pub po_token: MobilePoTokenStatus,
    pub clients: Vec<MobileClientHealth>,
}

/// Resolved playable audio/video stream descriptor returned by the shared waterfall.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileResolvedStream {
    pub url: String,
    pub hls_url: Option<String>,
    pub video_hls_url: Option<String>,
    pub mime_type: String,
    pub bitrate: u64,
    pub duration_secs: f64,
    pub content_length: Option<u64>,
    pub user_agent: String,
    pub loudness_db: Option<f32>,
    pub client_id: Option<String>,
}

impl From<ResolvedStream> for MobileResolvedStream {
    fn from(s: ResolvedStream) -> Self {
        Self {
            url: s.url,
            hls_url: s.hls_url,
            video_hls_url: s.video_hls_url,
            mime_type: s.mime_type,
            bitrate: s.bitrate,
            duration_secs: s.duration_secs,
            content_length: s.content_length,
            user_agent: s.user_agent,
            loudness_db: s.loudness_db,
            client_id: s.client_id.map(|c| client_id_str(c).to_owned()),
        }
    }
}

/// SponsorBlock skip interval in seconds.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileSponsorSegment {
    pub start: f64,
    pub end: f64,
    pub category: String,
    pub video_duration: f64,
}

/// Single 10-band EQ curve preset.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileEqPreset {
    pub id: String,
    pub category: String,
    pub gains: Vec<f32>,
}

/// Single acoustic room/hall/karaoke environment preset.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileAcousticSpace {
    pub id: String,
    pub apple_preset: String,
    pub default_reverb_mix: f32,
    pub default_echo_mix: f32,
    pub echo_delay_secs: f32,
    pub echo_feedback: f32,
}

/// Complete 10-band EQ + 10 Acoustic Spaces catalog shared across all platforms.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileEqCatalog {
    pub band_freqs: Vec<f32>,
    pub band_labels: Vec<String>,
    pub min_db: f32,
    pub max_db: f32,
    pub presets: Vec<MobileEqPreset>,
    pub spaces: Vec<MobileAcousticSpace>,
}

/// 4-locale localized text bundle (`en`, `vi`, `zh_hans`, `zh_hant`).
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileLocalizedText {
    pub en: String,
    pub vi: String,
    pub zh_hans: String,
    pub zh_hant: String,
}

impl From<LocalizedText> for MobileLocalizedText {
    fn from(t: LocalizedText) -> Self {
        Self {
            en: t.en,
            vi: t.vi,
            zh_hans: t.zh_hans,
            zh_hant: t.zh_hant,
        }
    }
}

fn now_playing_style_str(style: NowPlayingStyle) -> &'static str {
    match style {
        NowPlayingStyle::Carousel => "carousel",
        NowPlayingStyle::Vinyl => "vinyl",
        NowPlayingStyle::Fullbleed => "fullbleed",
        NowPlayingStyle::LyricsFocus => "lyrics_focus",
    }
}

fn occasion_kind_str(kind: OccasionKind) -> &'static str {
    match kind {
        OccasionKind::Birthday => "birthday",
        OccasionKind::Holiday => "holiday",
        OccasionKind::Season => "season",
    }
}

fn particle_kind_str(kind: ParticleKind) -> &'static str {
    match kind {
        ParticleKind::PetalsTet => "petals_tet",
        ParticleKind::PetalsSakura => "petals_sakura",
        ParticleKind::PetalsRose => "petals_rose",
        ParticleKind::Sunbeams => "sunbeams",
        ParticleKind::AutumnLeaves => "autumn_leaves",
        ParticleKind::Snowflakes => "snowflakes",
        ParticleKind::Hearts => "hearts",
        ParticleKind::Lanterns => "lanterns",
        ParticleKind::Confetti => "confetti",
        ParticleKind::Fireworks => "fireworks",
        ParticleKind::Sunflowers => "sunflowers",
        ParticleKind::Fireflies => "fireflies",
    }
}

/// Curated cross-platform theme preset record.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileThemePreset {
    pub id: String,
    pub category: String,
    pub is_light: bool,
    pub use_dynamic_cover_accent: bool,
    pub bg_hex: String,
    pub surface_hex: String,
    pub surface_elevated_hex: String,
    pub accent_hex: String,
    pub gradient_start_hex: String,
    pub gradient_end_hex: String,
    pub now_playing_style: String,
    pub glass_alpha: f32,
    pub lyric_glow: bool,
    pub card_radius: f32,
    pub name: MobileLocalizedText,
    pub blurb: MobileLocalizedText,
}

impl From<ThemePresetSpec> for MobileThemePreset {
    fn from(p: ThemePresetSpec) -> Self {
        Self {
            id: p.id,
            category: p.category,
            is_light: p.is_light,
            use_dynamic_cover_accent: p.use_dynamic_cover_accent,
            bg_hex: p.bg_hex,
            surface_hex: p.surface_hex,
            surface_elevated_hex: p.surface_elevated_hex,
            accent_hex: p.accent_hex,
            gradient_start_hex: p.gradient_start_hex,
            gradient_end_hex: p.gradient_end_hex,
            now_playing_style: now_playing_style_str(p.now_playing_style).to_owned(),
            glass_alpha: p.glass_alpha,
            lyric_glow: p.lyric_glow,
            card_radius: p.card_radius,
            name: p.name.into(),
            blurb: p.blurb.into(),
        }
    }
}

/// Accent swatch preset record.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileAccentPreset {
    pub id: String,
    pub hex: String,
    pub is_dynamic: bool,
    pub name: MobileLocalizedText,
}

impl From<AccentPresetSpec> for MobileAccentPreset {
    fn from(a: AccentPresetSpec) -> Self {
        Self {
            id: a.id,
            hex: a.hex,
            is_dynamic: a.is_dynamic,
            name: a.name.into(),
        }
    }
}

/// Complete theme & accent catalog.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileThemeCatalog {
    pub default_preset_id: String,
    pub presets: Vec<MobileThemePreset>,
    pub accents: Vec<MobileAccentPreset>,
}

/// Vietnamese Lunar calendar date (UTC+7).
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobileLunarDate {
    pub day: u8,
    pub month: u8,
    pub year: i32,
    pub is_leap: bool,
}

impl From<LunarDate> for MobileLunarDate {
    fn from(l: LunarDate) -> Self {
        Self {
            day: l.day,
            month: l.month,
            year: l.year,
            is_leap: l.is_leap,
        }
    }
}

/// Seasonal, holiday, or birthday visual atmosphere specification.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileOccasionSpec {
    pub id: String,
    pub kind: String,
    pub particle_kind: String,
    pub emoji: String,
    pub colors_hex: Vec<String>,
    pub accent_tint_hex: String,
    pub banner_bg_hex: String,
    pub default_density: f32,
    pub drift_speed: f32,
    pub sway_amplitude: f32,
    pub show_greeting_banner: bool,
    pub name: MobileLocalizedText,
    pub greeting: MobileLocalizedText,
}

impl From<OccasionSpec> for MobileOccasionSpec {
    fn from(o: OccasionSpec) -> Self {
        Self {
            id: o.id,
            kind: occasion_kind_str(o.kind).to_owned(),
            particle_kind: particle_kind_str(o.particle_kind).to_owned(),
            emoji: o.emoji,
            colors_hex: o.colors_hex,
            accent_tint_hex: o.accent_tint_hex,
            banner_bg_hex: o.banner_bg_hex,
            default_density: o.default_density,
            drift_speed: o.drift_speed,
            sway_amplitude: o.sway_amplitude,
            show_greeting_banner: o.show_greeting_banner,
            name: o.name.into(),
            greeting: o.greeting.into(),
        }
    }
}

/// Active seasonal/holiday occasion paired with the computed Vietnamese lunar date.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MobileActiveOccasion {
    pub occasion: Option<MobileOccasionSpec>,
    pub lunar: MobileLunarDate,
}

impl From<ActiveOccasionResult> for MobileActiveOccasion {
    fn from(r: ActiveOccasionResult) -> Self {
        Self {
            occasion: r.occasion.map(Into::into),
            lunar: r.lunar.into(),
        }
    }
}

/// Metadata returned when opening a gapless HLS PCM audio stream handle.
#[data]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobileAudioStreamInfo {
    pub handle: u64,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: f64,
    pub actual_start_secs: f64,
}

impl From<OpenAudioStreamHandle> for MobileAudioStreamInfo {
    fn from(h: OpenAudioStreamHandle) -> Self {
        Self {
            handle: h.handle,
            sample_rate: h.sample_rate,
            channels: h.channels,
            duration_secs: h.duration_secs,
            actual_start_secs: h.actual_start_secs,
        }
    }
}

/// Music search/radio/library row item.
#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileMusicItem {
    pub kind: String,
    pub title: String,
    pub artists: String,
    pub artist_id: String,
    pub album: String,
    pub duration: String,
    pub subtitle: String,
    pub thumbnail: String,
    pub video_id: String,
    pub browse_id: String,
    pub set_video_id: String,
    pub explicit: bool,
}

impl From<Item> for MobileMusicItem {
    fn from(i: Item) -> Self {
        let kind = match i.kind {
            Kind::Song => "Song",
            Kind::Video => "Video",
            Kind::Album => "Album",
            Kind::Artist => "Artist",
            Kind::Playlist => "Playlist",
        }
        .to_owned();
        Self {
            kind,
            title: i.title,
            artists: i.artists,
            artist_id: i.artist_id,
            album: i.album,
            duration: i.duration,
            subtitle: i.subtitle,
            thumbnail: i.thumbnail,
            video_id: i.video_id,
            browse_id: i.browse_id,
            set_video_id: i.set_video_id,
            explicit: i.explicit,
        }
    }
}

/// Stores a WebView-minted Proof-of-Origin (PO) token into the shared `cobham-core` cache.
#[export]
pub fn set_po_token(
    po_token: String,
    visitor_data: String,
    ttl_secs: u64,
) -> Result<MobilePoTokenStatus, MobileError> {
    mobile_facade::set_webview_po_token(&po_token, &visitor_data, ttl_secs)
        .map(MobilePoTokenStatus::from)
        .map_err(MobileError::InvalidInput)
}

/// Clears any cached PO-Token in the shared core store.
#[export]
pub fn clear_po_token() -> MobilePoTokenStatus {
    mobile_facade::clear_po_token().into()
}

/// Returns live PO-Token and InnerTube client circuit breaker health diagnostics.
#[export]
pub fn stream_health() -> MobileStreamHealth {
    let report = mobile_facade::stream_health_report();
    MobileStreamHealth {
        po_token: report.po_token.into(),
        clients: report.clients.into_iter().map(Into::into).collect(),
    }
}

/// Resolves a playable audio/HLS stream using the multi-client InnerTube waterfall.
#[export]
pub fn resolve_stream(
    cookie: String,
    video_id: String,
    quality: String,
) -> Result<MobileResolvedStream, MobileError> {
    let q = parse_quality(&quality);
    innertube_stream::resolve_ios_stream_with_cookie(&STREAM_HTTP, &cookie, &video_id, q)
        .map(MobileResolvedStream::from)
        .map_err(|e| MobileError::Core(e.to_string()))
}

/// Converts YouTube's `loudnessDb` (relative to -14 LUFS) into a safe linear volume gain.
#[export]
pub fn normalization_gain(loudness_db: Option<f32>) -> f32 {
    innertube_stream::normalization_gain(loudness_db)
}

/// Returns the shared 10-band Equalizer and 10 Acoustic Spaces catalog.
#[export]
pub fn eq_catalog() -> MobileEqCatalog {
    let payload = eq::presets_payload();
    MobileEqCatalog {
        band_freqs: payload.band_freqs.to_vec(),
        band_labels: payload
            .band_labels
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        min_db: payload.min_db,
        max_db: payload.max_db,
        presets: payload
            .presets
            .into_iter()
            .map(|p| MobileEqPreset {
                id: p.id.to_owned(),
                category: p.category.to_owned(),
                gains: p.gains.to_vec(),
            })
            .collect(),
        spaces: payload
            .spaces
            .into_iter()
            .map(|s| MobileAcousticSpace {
                id: s.id.to_owned(),
                apple_preset: s.apple_preset.to_owned(),
                default_reverb_mix: s.default_reverb_mix,
                default_echo_mix: s.default_echo_mix,
                echo_delay_secs: s.echo_delay_secs,
                echo_feedback: s.echo_feedback,
            })
            .collect(),
    }
}

/// Fetches SponsorBlock skip segments for `video_id`.
#[export]
pub fn sponsorblock_segments(video_id: String) -> Result<Vec<MobileSponsorSegment>, MobileError> {
    sponsorblock::fetch_segments(&API_HTTP, &video_id)
        .map(|segs| {
            segs.into_iter()
                .map(|s| MobileSponsorSegment {
                    start: s.start,
                    end: s.end,
                    category: s.category,
                    video_duration: s.video_duration,
                })
                .collect()
        })
        .map_err(|e| MobileError::Core(e.to_string()))
}

/// Opens a gapless HLS AAC streaming PCM decoder positioned at `start_secs`.
#[export]
pub fn open_hls_audio_stream(
    hls_url: String,
    user_agent: String,
    start_secs: f64,
) -> Result<MobileAudioStreamInfo, MobileError> {
    audio_streams()
        .open(&hls_url, &user_agent, start_secs)
        .map(MobileAudioStreamInfo::from)
        .map_err(MobileError::Core)
}

/// Opens a gapless HLS AAC streaming PCM decoder with automatic mid-stream 403 refresh.
#[export]
pub fn open_hls_audio_stream_with_refresh(
    hls_url: String,
    user_agent: String,
    start_secs: f64,
    video_id: String,
    cookie: String,
    quality: String,
) -> Result<MobileAudioStreamInfo, MobileError> {
    let q = parse_quality(&quality);
    audio_streams()
        .open_with_refresh(&hls_url, &user_agent, start_secs, video_id, cookie, q)
        .map(MobileAudioStreamInfo::from)
        .map_err(MobileError::Core)
}

/// Reads up to `max_samples` interleaved `f32` PCM samples from an open HLS stream handle.
/// Returns an empty `Vec` on EOF.
#[export]
pub fn read_hls_audio_pcm(handle: u64, max_samples: u32) -> Result<Vec<f32>, MobileError> {
    let cap = (max_samples as usize).min(262_144);
    if cap == 0 {
        return Ok(Vec::new());
    }
    let mut buf = vec![0.0_f32; cap];
    let (frames, channels) = audio_streams()
        .read_into_with_channels(handle, &mut buf)
        .map_err(MobileError::Core)?;
    buf.truncate((frames.saturating_mul(usize::from(channels))).min(cap));
    Ok(buf)
}

/// Seeks an open HLS stream handle to `target_secs`, returning the landed timestamp.
#[export]
pub fn seek_hls_audio_stream(handle: u64, target_secs: f64) -> Result<f64, MobileError> {
    audio_streams()
        .seek(handle, target_secs)
        .map_err(MobileError::Core)
}

/// Cancels and closes an open HLS audio stream handle.
#[export]
pub fn close_hls_audio_stream(handle: u64) {
    audio_streams().close(handle);
}

/// Searches YouTube Music (`filter`: `"songs" | "videos" | "albums" | "artists" | "playlists"`).
#[export]
pub fn search_music(
    cookie: String,
    lang: String,
    query: String,
    filter: String,
) -> Result<Vec<MobileMusicItem>, MobileError> {
    api_client(&cookie, &lang)
        .search(&query, parse_filter(&filter))
        .map(|items| items.into_iter().map(Into::into).collect())
        .map_err(|e| MobileError::Core(e.to_string()))
}

/// Fetches live search autocomplete suggestions.
#[export]
pub fn search_suggestions(
    cookie: String,
    lang: String,
    query: String,
) -> Result<Vec<String>, MobileError> {
    api_client(&cookie, &lang)
        .search_suggestions(&query)
        .map_err(|e| MobileError::Core(e.to_string()))
}

/// Fetches autoplay radio recommendations seeded by `video_id`.
#[export]
pub fn radio_tracks(
    cookie: String,
    lang: String,
    video_id: String,
) -> Result<Vec<MobileMusicItem>, MobileError> {
    api_client(&cookie, &lang)
        .radio(&video_id)
        .map(|items| items.into_iter().map(Into::into).collect())
        .map_err(|e| MobileError::Core(e.to_string()))
}

/// Returns the shared catalog of 14 cross-platform theme presets and 8 accent presets.
#[export]
pub fn theme_catalog() -> MobileThemeCatalog {
    let payload = mobile_facade::theme_catalog();
    MobileThemeCatalog {
        default_preset_id: payload.default_preset_id,
        presets: payload.presets.into_iter().map(Into::into).collect(),
        accents: payload.accents.into_iter().map(Into::into).collect(),
    }
}

/// Returns all 15 seasonal, holiday, and birthday atmosphere specifications.
#[export]
pub fn occasion_catalog() -> Vec<MobileOccasionSpec> {
    mobile_facade::occasion_catalog()
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Resolves the active seasonal/holiday/birthday atmosphere for a local calendar date.
#[export]
pub fn active_occasion(
    year: i32,
    month: u8,
    day: u8,
    mode: String,
    manual_id: String,
    birthday_month: u8,
    birthday_day: u8,
) -> MobileActiveOccasion {
    mobile_facade::resolve_active_occasion(
        year,
        month,
        day,
        &mode,
        &manual_id,
        birthday_month,
        birthday_day,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_catalog_exposes_10_bands_and_acoustic_spaces() {
        let cat = eq_catalog();
        assert_eq!(cat.band_freqs.len(), 10);
        assert_eq!(cat.band_labels.len(), 10);
        assert!(cat.presets.iter().any(|p| p.id == "bass_boost"));
        assert!(cat.spaces.iter().any(|s| s.id == "karaoke"));
        assert!(cat.spaces.iter().any(|s| s.id == "cathedral"));
    }

    #[test]
    fn po_token_roundtrip_and_stream_health_diagnostics() {
        let _ = clear_po_token();
        let status = set_po_token(
            "MnS-boltffi_test_token_123".into(),
            "Cgt2aXNpdG9y".into(),
            600,
        )
        .unwrap();
        assert!(status.active);
        assert!(status.has_visitor_data);
        assert_eq!(status.source.as_deref(), Some("web_view"));

        let health = stream_health();
        assert!(health.po_token.active);
        assert_eq!(health.clients.len(), 4);
        assert!(health.clients.iter().any(|c| c.client == "vision_os"));
        assert!(health.clients.iter().any(|c| c.client == "android_vr"));

        let cleared = clear_po_token();
        assert!(!cleared.active);
    }

    #[test]
    fn rejects_invalid_video_id_and_handles_missing_audio_slot() {
        assert!(resolve_stream(String::new(), "../bad".into(), "high".into()).is_err());
        assert!(sponsorblock_segments("../bad".into()).is_err());
        assert!(read_hls_audio_pcm(999_999, 64).is_err());
        assert!(seek_hls_audio_stream(999_999, 5.0).is_err());
        close_hls_audio_stream(999_999);
    }

    #[test]
    fn normalization_gain_matches_core_bounds() {
        assert_eq!(normalization_gain(None), 1.0);
        assert!(normalization_gain(Some(6.0)) < 0.6);
        assert!(normalization_gain(Some(-30.0)) <= 2.01);
    }

    #[test]
    fn theme_and_occasion_boltffi_exports_work() {
        let cat = theme_catalog();
        assert_eq!(cat.presets.len(), 14);
        assert_eq!(cat.accents.len(), 8);
        assert!(cat.presets.iter().any(|p| p.id == "spinning_vinyl"));

        let occs = occasion_catalog();
        assert_eq!(occs.len(), 15);

        let res = active_occasion(2025, 1, 29, "auto".into(), String::new(), 0, 0);
        assert_eq!(res.occasion.as_ref().map(|o| o.id.as_str()), Some("tet"));
        assert_eq!(res.lunar.day, 1);
        assert_eq!(res.lunar.month, 1);
    }
}
