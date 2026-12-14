//! Async Desktop InnerTube `/player` wrapper delegating client profiles, request
//! construction, original-track detection (`acont=original`), loudness extraction,
//! PO-Token attachment, and circuit-breaker health tracking to `cobham_core::innertube_protocol`
//! (SSOT shared with iOS and Android).

use cobham_core::innertube_protocol::{
    self, ANDROID_VR_PROFILE, ANDROID_VR_USER_AGENT, FailureKind, IOS_PRODUCER_PROFILE,
    IOS_PRODUCER_USER_AGENT, InnerTubeClientId, InnerTubeClientProfile, NEXT_URL, VISIONOS_PROFILE,
    VISIONOS_USER_AGENT, append_po_token_to_url, build_player_request, extract_loudness_db,
    parse_hls_audio_playlist, parse_hls_segments, select_audio_format_by_itag,
};
use cobham_core::po_token;
use serde_json::{Value, json};

use crate::locale::ENGLISH;

pub const UA: &str = VISIONOS_USER_AGENT;
pub const ANDROID_VR_UA: &str = ANDROID_VR_USER_AGENT;
pub const IOS_PRODUCER_UA: &str = IOS_PRODUCER_USER_AGENT;

/// The audio format a stream is picked in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// To play: whichever sounds best, Opus or AAC.
    Play,
    /// A download saved as .m4a: AAC only.
    Aac,
    /// A download saved as .opus: Opus first, AAC where the song has none.
    Opus,
}

pub struct Stream {
    pub url: String,
    pub size: u64,
    pub duration_ms: u64,
    /// dB above YouTube's -14 LUFS loudness target (positive = louder).
    pub loudness_db: Option<f32>,
    /// Opus in WebM; otherwise AAC in MP4.
    pub opus: bool,
}

/// A format's loudness relative to YouTube's target, falling back to `playerConfig.audioConfig`.
pub fn loudness(resp: &Value, format: &Value) -> Option<f32> {
    extract_loudness_db(resp, format)
}

/// The audio format with `itag`, preferring original audio (`acont=original`) over auto-dubs.
pub fn audio_format(formats: &[Value], itag: u64) -> Option<&Value> {
    select_audio_format_by_itag(formats, itag)
}

#[cfg(test)]
fn is_original(xtags: &str) -> bool {
    innertube_protocol::is_original_audio_xtags(xtags)
}

/// The Android VR client's queue for an album's playlist (`OLAK5uy_…`).
pub async fn album_queue(http: &reqwest::Client, playlist_id: &str) -> anyhow::Result<Value> {
    let p = &ANDROID_VR_PROFILE;
    let body = json!({
        "context": {"client": {
            "clientName": p.name,
            "clientVersion": p.version,
            "deviceMake": p.device_make,
            "deviceModel": p.device_model,
            "osName": p.os_name,
            "osVersion": p.os_version,
            "androidSdkVersion": p.android_sdk_version.unwrap_or(29),
            "hl": ENGLISH.hl,
            "gl": ENGLISH.gl,
        }},
        "playlistId": playlist_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    Ok(http
        .post(NEXT_URL)
        .header("User-Agent", p.ua)
        .header("X-YouTube-Client-Name", p.id)
        .header("X-YouTube-Client-Version", p.version)
        .timeout(std::time::Duration::from_secs(8))
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

/// Opus (itag 251, ~130-160 kbps) when the song has it and `want` takes it, else AAC.
pub async fn audio_stream(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
    want: Want,
) -> anyhow::Result<Stream> {
    let pot = crate::pot::active_or_hydrate(http, Some(visitor_data)).await;
    let pot_str = pot.as_ref().map(|e| e.po_token.as_str());
    let resp = player_with(http, video_id, visitor_data, pot_str, &VISIONOS_PROFILE).await?;
    pick_audio(&resp, video_id, want, &VISIONOS_PROFILE, pot_str)
}

/// Unciphered Opus/AAC stream via `ANDROID_VR` (requires no PO-Token or JS signature solver).
pub async fn android_vr_audio_stream(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
    want: Want,
) -> anyhow::Result<Stream> {
    let resp = player_with(http, video_id, visitor_data, None, &ANDROID_VR_PROFILE).await?;
    pick_audio(&resp, video_id, want, &ANDROID_VR_PROFILE, None)
}

/// [`audio_stream`] as iOS Producer, for a Made for Kids song refused by `VISIONOS`.
pub async fn ios_producer_audio_stream(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
) -> anyhow::Result<Stream> {
    let pot = po_token::global_store().get();
    let pot_str = pot.as_ref().map(|e| e.po_token.as_str());
    let resp = player_with(http, video_id, visitor_data, pot_str, &IOS_PRODUCER_PROFILE).await?;
    pick_audio(&resp, video_id, Want::Aac, &IOS_PRODUCER_PROFILE, pot_str)
}

fn pick_audio(
    resp: &Value,
    video_id: &str,
    want: Want,
    profile: &InnerTubeClientProfile,
    po_token: Option<&str>,
) -> anyhow::Result<Stream> {
    let formats = resp["streamingData"]["adaptiveFormats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let itags: &[u64] = if want == Want::Aac {
        &[140, 139]
    } else {
        &[251, 140, 139]
    };
    let effective_pot = profile.supports_po_token.then_some(po_token).flatten();
    let client_label = profile.kind.label();
    itags
        .iter()
        .find_map(|itag| {
            let f = audio_format(formats, *itag)?;
            let raw_url = f["url"].as_str()?;
            log::info!(
                "{client_label}: {video_id} itag {itag} ({} kbps)",
                f["averageBitrate"]
                    .as_u64()
                    .or(f["bitrate"].as_u64())
                    .unwrap_or(0)
                    / 1000
            );
            Some(Stream {
                url: append_po_token_to_url(raw_url, effective_pot),
                size: f["contentLength"].as_str()?.parse().ok()?,
                duration_ms: f["approxDurationMs"]
                    .as_str()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(0),
                loudness_db: loudness(resp, f),
                opus: *itag == 251,
            })
        })
        .ok_or_else(|| anyhow::anyhow!("no audio stream in {client_label} player response"))
}

/// The AAC stream as HLS segments: plays where YouTube cuts progressive URLs at 1 MiB.
pub struct HlsStream {
    /// Each segment's start (s) and URL.
    pub segments: Vec<(f64, String)>,
    pub duration_ms: u64,
    pub loudness_db: Option<f32>,
}

/// HLS audio: itag 234, the AAC-LC of itag 140.
pub async fn hls_audio(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
) -> anyhow::Result<HlsStream> {
    let pot = crate::pot::active_or_hydrate(http, Some(visitor_data)).await;
    let pot_str = pot.as_ref().map(|e| e.po_token.as_str());
    let resp = player_with(http, video_id, visitor_data, pot_str, &VISIONOS_PROFILE).await?;
    let master_url = resp["streamingData"]["hlsManifestUrl"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("no HLS manifest in visionOS player response"))?;
    let get = |url: String| async move {
        let r = http
            .get(url)
            .header("User-Agent", UA)
            .timeout(std::time::Duration::from_secs(8))
            .send()
            .await?
            .error_for_status()?;
        anyhow::Ok(r.text().await?)
    };
    let formats = resp["streamingData"]["adaptiveFormats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let aac = audio_format(formats, 140);
    let track = aac.and_then(|f| f["audioTrack"]["id"].as_str());
    let master = get(master_url.to_owned()).await?;
    let media_url = hls_audio_playlist(&master, "234", track)
        .ok_or_else(|| anyhow::anyhow!("no AAC audio (234) in the HLS manifest"))?;
    let (segments, listed) = hls_segments(&get(media_url).await?);
    anyhow::ensure!(!segments.is_empty(), "empty HLS audio playlist");
    let duration_ms = aac
        .and_then(|f| f["approxDurationMs"].as_str()?.parse().ok())
        .unwrap_or((listed * 1000.0) as u64);
    log::info!(
        "visionOS: {video_id} HLS itag 234 ({} segments)",
        segments.len()
    );
    Ok(HlsStream {
        segments,
        duration_ms,
        loudness_db: loudness(&resp, aac.unwrap_or(&Value::Null)),
    })
}

fn hls_audio_playlist(master: &str, group: &str, track: Option<&str>) -> Option<String> {
    parse_hls_audio_playlist(master, group, track)
}

fn hls_segments(media: &str) -> (Vec<(f64, String)>, f64) {
    parse_hls_segments(media)
}

/// A video's H.264 in fragmented MP4, the only video this app decodes.
#[derive(Clone, Debug, PartialEq)]
pub struct VideoStream {
    pub url: String,
    pub width: u32,
    pub height: u32,
    /// Last byte of the header.
    pub init_end: u64,
    /// First and last byte of the fragment index.
    pub index: (u64, u64),
}

fn pick_video(formats: &[Value], max_height: u64) -> Option<VideoStream> {
    let range = |v: &Value| Some((v["start"].as_str()?.parse().ok()?, v["end"].as_str()?.parse().ok()?));
    formats
        .iter()
        .filter(|f| {
            f["mimeType"]
                .as_str()
                .is_some_and(|m| m.starts_with("video/mp4") && m.contains("avc1"))
        })
        .filter(|f| f["height"].as_u64().is_some_and(|h| h <= max_height))
        .max_by_key(|f| (f["height"].as_u64(), std::cmp::Reverse(f["fps"].as_u64())))
        .and_then(|f| {
            let (_, init_end) = range(&f["initRange"])?;
            Some(VideoStream {
                url: f["url"].as_str()?.to_owned(),
                width: f["width"].as_u64()? as u32,
                height: f["height"].as_u64()? as u32,
                init_end,
                index: range(&f["indexRange"])?,
            })
        })
}

pub async fn video_stream(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
    max_height: u64,
) -> anyhow::Result<VideoStream> {
    let pot = po_token::global_store().get();
    let pot_str = pot.as_ref().map(|e| e.po_token.as_str());
    let resp = player_with(http, video_id, visitor_data, pot_str, &VISIONOS_PROFILE).await?;
    let formats = resp["streamingData"]["adaptiveFormats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    pick_video(formats, max_height)
        .ok_or_else(|| anyhow::anyhow!("no H.264 video in visionOS player response"))
}

/// Records client-level health outcomes into the shared core circuit breaker.
pub fn record_client_failure(client: InnerTubeClientId, kind: FailureKind) {
    innertube_protocol::global_health().record_failure(client, kind);
}

pub fn is_client_healthy(client: InnerTubeClientId) -> bool {
    innertube_protocol::global_health().is_healthy(client)
}

async fn player_with(
    http: &reqwest::Client,
    video_id: &str,
    visitor_data: &str,
    po_token: Option<&str>,
    profile: &InnerTubeClientProfile,
) -> anyhow::Result<Value> {
    let spec = build_player_request(
        profile,
        video_id,
        visitor_data,
        po_token,
        ENGLISH.hl,
        ENGLISH.gl,
    );
    let mut req = http
        .post(spec.url)
        .timeout(std::time::Duration::from_secs(8));
    for (k, v) in &spec.headers {
        req = req.header(*k, v);
    }

    let http_resp = match req.json(&spec.body).send().await {
        Ok(r) => r,
        Err(e) => {
            innertube_protocol::global_health()
                .record_failure(profile.kind, FailureKind::Transient);
            return Err(e.into());
        }
    };
    let status_code = http_resp.status();
    if !status_code.is_success() {
        let kind = if matches!(status_code.as_u16(), 403 | 410 | 429) {
            FailureKind::Http403
        } else {
            FailureKind::Transient
        };
        innertube_protocol::global_health().record_failure(profile.kind, kind);
        return Err(http_resp.error_for_status().unwrap_err().into());
    }

    let resp: Value = http_resp.json().await?;
    let status = &resp["playabilityStatus"];
    if status["status"] != "OK" {
        let st = status["status"].as_str().unwrap_or("UNPLAYABLE").to_owned();
        let reason = status["reason"]
            .as_str()
            .unwrap_or("no reason given")
            .to_owned();
        if st == "LOGIN_REQUIRED" && reason.to_ascii_lowercase().contains("not a bot") {
            innertube_protocol::global_health()
                .record_failure(profile.kind, FailureKind::Http403);
        }
        return Err(Refused { status: st, reason }.into());
    }
    innertube_protocol::global_health().record_success(profile.kind);
    Ok(resp)
}

/// The player's `playabilityStatus` when it won't play the video.
#[derive(Debug)]
pub struct Refused {
    pub status: String,
    pub reason: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.status, self.reason)
    }
}

impl std::error::Error for Refused {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hls_audio_rendition_and_segments() {
        let master = "#EXTM3U\n\
            #EXT-X-MEDIA:URI=\"https://m/itag/233/index.m3u8\",TYPE=AUDIO,GROUP-ID=\"233\",NAME=\"Default\"\n\
            #EXT-X-MEDIA:URI=\"https://m/itag/234/index.m3u8\",TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Default\",DEFAULT=YES\n\
            #EXT-X-STREAM-INF:BANDWIDTH=149344,CODECS=\"avc1.4D400C,mp4a.40.2\",AUDIO=\"234\"\n\
            https://m/video.m3u8\n";
        assert_eq!(
            hls_audio_playlist(master, "234", None).as_deref(),
            Some("https://m/itag/234/index.m3u8")
        );
        assert_eq!(
            hls_audio_playlist(master, "234", Some("en.4")).as_deref(),
            Some("https://m/itag/234/index.m3u8")
        );
        assert_eq!(hls_audio_playlist(master, "140", None), None);
        let media = "#EXTM3U\n#EXT-X-TARGETDURATION:7\n#EXTINF:7.0,\nhttps://s/0\n#EXTINF:7.0,\nhttps://s/1\n#EXTINF:5.04,\nhttps://s/2\n#EXT-X-ENDLIST\n";
        assert_eq!(
            hls_segments(media),
            (
                vec![
                    (0.0, "https://s/0".to_owned()),
                    (7.0, "https://s/1".to_owned()),
                    (14.0, "https://s/2".to_owned())
                ],
                19.04
            )
        );
        let odd = "#EXTM3U\n#EXTINF:7.0,\nhttps://s/0\n#EXTINF:abc,\nhttps://s/1\n#EXTINF:5.0,\nhttps://s/2\n#EXT-X-ENDLIST\n";
        assert_eq!(
            hls_segments(odd),
            (
                vec![
                    (0.0, "https://s/0".to_owned()),
                    (7.0, "https://s/1".to_owned()),
                    (7.0, "https://s/2".to_owned())
                ],
                12.0
            )
        );
    }

    #[test]
    fn video_is_the_tallest_h264_within_the_limit() {
        let format = |itag: u64, mime: &str, height: u64| {
            json!({"itag": itag, "mimeType": mime, "height": height, "width": height * 16 / 9, "url": format!("u{itag}"), "initRange": {"start": "0", "end": "740"}, "indexRange": {"start": "741", "end": "2000"}})
        };
        let formats = [
            format(137, "video/mp4; codecs=\"avc1.640028\"", 1080),
            format(136, "video/mp4; codecs=\"avc1.4D401F\"", 720),
            format(135, "video/mp4; codecs=\"avc1.4D401E\"", 480),
            format(247, "video/webm; codecs=\"vp9\"", 720),
            format(398, "video/mp4; codecs=\"av01.0.05M.08\"", 720),
        ];
        let v = pick_video(&formats, 720).unwrap();
        assert_eq!(
            (v.url.as_str(), v.height, v.init_end, v.index),
            ("u136", 720, 740, (741, 2000))
        );
        assert_eq!(pick_video(&formats, 480).unwrap().url, "u135");
        assert_eq!(pick_video(&formats, 100), None);
        assert_eq!(pick_video(&formats[3..], 1080), None);
        let at = |itag: u64, fps: u64| {
            let mut f = format(itag, "video/mp4; codecs=\"avc1.4D401F\"", 720);
            f["fps"] = json!(fps);
            f
        };
        assert_eq!(
            pick_video(&[at(298, 60), at(136, 30)], 720).unwrap().url,
            "u136"
        );
        assert_eq!(
            pick_video(&[at(136, 30), at(298, 60)], 720).unwrap().url,
            "u136"
        );
    }

    #[test]
    fn a_dubbed_videos_hls_plays_its_own_track() {
        let master = "#EXTM3U\n\
            #EXT-X-MEDIA:URI=\"https://m/234/ar\",TYPE=AUDIO,GROUP-ID=\"234\",LANGUAGE=\"ar\",NAME=\"Arabic - dubbed\",YT-EXT-AUDIO-CONTENT-ID=\"ar.3\",DEFAULT=NO\n\
            #EXT-X-MEDIA:URI=\"https://m/234/en\",TYPE=AUDIO,GROUP-ID=\"234\",LANGUAGE=\"en-US\",NAME=\"American English - original\",YT-EXT-AUDIO-CONTENT-ID=\"en-US.4\",DEFAULT=NO\n";
        assert_eq!(
            hls_audio_playlist(master, "234", Some("en-US.4")).as_deref(),
            Some("https://m/234/en")
        );
        assert_eq!(
            hls_audio_playlist(master, "234", None).as_deref(),
            Some("https://m/234/ar")
        );
        let uriless = format!("#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Muxed\"\n{master}");
        assert_eq!(
            hls_audio_playlist(&uriless, "234", None).as_deref(),
            Some("https://m/234/ar")
        );
    }

    #[test]
    fn a_dubbed_video_plays_its_original_track() {
        let (dub, original) = (
            "Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICYXI",
            "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw",
        );
        assert!(is_original(original) && !is_original(dub) && !is_original("not base64!"));
        let f = |itag: u64, xtags: Option<&str>, id: &str, default: bool| {
            let mut f = json!({"itag": itag, "url": format!("https://a/{itag}/{id}"), "audioTrack": {"id": id, "audioIsDefault": default}});
            if let Some(x) = xtags {
                f["xtags"] = json!(x);
            }
            f
        };
        let dubbed = [
            f(140, Some(dub), "ar.3", false),
            f(140, Some(original), "en-US.4", true),
            f(251, Some(dub), "ar.3", true),
            f(251, Some(original), "en-US.4", false),
        ];
        assert_eq!(
            audio_format(&dubbed, 140).unwrap()["url"],
            "https://a/140/en-US.4"
        );
        assert_eq!(
            audio_format(&dubbed, 251).unwrap()["url"],
            "https://a/251/en-US.4"
        );
        let untagged = [f(140, None, "ar.3", false), f(140, None, "en.4", true)];
        assert_eq!(
            audio_format(&untagged, 140).unwrap()["url"],
            "https://a/140/en.4"
        );
        let song = [json!({"itag": 140, "url": "https://a/140"})];
        assert_eq!(audio_format(&song, 140).unwrap()["url"], "https://a/140");
        assert_eq!(audio_format(&song, 251), None);
    }

    #[test]
    fn pick_audio_prefers_opus_then_aac() {
        let resp = json!({
            "streamingData": {
                "adaptiveFormats": [
                    {"itag": 139, "url": "https://a/139", "contentLength": "1126625", "approxDurationMs": "182000"},
                    {"itag": 251, "url": "https://a/251", "contentLength": "2200000", "approxDurationMs": "182000"}
                ]
            }
        });
        let opus = pick_audio(&resp, "seTbuUPzwFw", Want::Play, &VISIONOS_PROFILE, None).unwrap();
        assert_eq!(
            (opus.url.as_str(), opus.size, opus.opus),
            ("https://a/251", 2_200_000, true)
        );
        let aac =
            pick_audio(&resp, "seTbuUPzwFw", Want::Aac, &IOS_PRODUCER_PROFILE, None).unwrap();
        assert_eq!(
            (aac.url.as_str(), aac.size, aac.opus),
            ("https://a/139", 1_126_625, false)
        );
    }
}
