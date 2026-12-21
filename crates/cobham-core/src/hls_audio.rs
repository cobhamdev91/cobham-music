//! Pure-Rust gapless HLS AAC audio streamer for native iOS `AVAudioEngine` DSP.
//!
//! Parses YouTube `VISIONOS` Apple HLS `.m3u8` playlists, unpacks both Apple packed
//! audio (`ID3` + ADTS) and MPEG-TS (`0x47`) segments, and decodes continuous
//! interleaved `f32` PCM frames through a persistent Symphonia `AacDecoder`.

use std::collections::VecDeque;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mpeg2ts_reader::packet::Packet as TsPacket;
use reqwest::Url;
use reqwest::blocking::Client;
use serde::Serialize;
use symphonia::core::audio::{Channels, SampleBuffer};
use symphonia::core::codecs::{CODEC_TYPE_AAC, CodecParameters, Decoder, DecoderOptions};
use symphonia::core::formats::Packet;
use symphonia::default::codecs::AacDecoder;

use crate::innertube_stream::extract_audio_hls_url;
use crate::stream::AudioQuality;

/// AAC sample rates indexed by ADTS sampling_frequency_index.
const ADTS_RATES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8_000,
    7_350,
];
const AAC_FRAME_SAMPLES: u64 = 1024;
const TIMESTAMP_OWNER: &[u8] = b"com.apple.streaming.transportStreamTimestamp\0";
const MAX_CACHED_SEGMENTS: usize = 6;
/// Maximum mid-stream playlist refreshes on HTTP 403/410 segment expiry.
const MAX_HLS_REFRESHES: u32 = 2;

/// Callback invoked when a segment returns HTTP 403/410 to obtain a fresh `(hls_url, user_agent)`.
pub type RefreshHlsFn = Arc<dyn Fn() -> Result<(String, String), String> + Send + Sync>;

/// Metadata returned when an HLS audio stream opens successfully.
#[derive(Clone, Debug, Serialize)]
pub struct HlsStreamInfo {
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: f64,
    pub actual_start_secs: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MediaPlaylist {
    pub segments: Vec<(f64, String)>,
    pub duration: f64,
}

#[derive(Debug, PartialEq)]
struct AdtsFrame {
    payload: Range<usize>,
    /// MPEG-4 AudioObjectType (2 = AAC-LC, 1 = AAC-Main, 5 = SBR, etc.).
    aot: u8,
    /// ADTS sampling_frequency_index (`0..=12`).
    freq_idx: u8,
    rate: u32,
    channels: u16,
    next: usize,
}

/// Parses an HLS media playlist into `(start_secs, url)` pairs and total duration.
pub fn parse_media_playlist(base: &Url, text: &str) -> Result<MediaPlaylist, String> {
    let mut segments = Vec::new();
    let mut duration = 0.0_f64;
    let mut pending: Option<f64> = None;

    for line in text.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("#EXTINF:") {
            if pending.is_some() {
                return Err("HLS duration has no matching segment".to_owned());
            }
            let seconds = value
                .split(',')
                .next()
                .unwrap_or_default()
                .trim()
                .parse::<f64>()
                .map_err(|e| format!("invalid HLS segment duration: {e}"))?;
            if !seconds.is_finite() || seconds < 0.0 {
                return Err("invalid negative/non-finite HLS segment duration".to_owned());
            }
            pending = Some(seconds);
        } else if !line.starts_with('#') && !line.is_empty() {
            let seconds = pending
                .take()
                .ok_or_else(|| "HLS segment missing #EXTINF duration".to_owned())?;
            let url = base
                .join(line)
                .map_err(|e| format!("invalid HLS segment URL: {e}"))?;
            if !matches!(url.scheme(), "http" | "https") {
                return Err("unsupported HLS segment URL scheme".to_owned());
            }
            segments.push((duration, url.into()));
            duration += seconds;
        }
    }

    if pending.is_some() {
        return Err("dangling #EXTINF without segment".to_owned());
    }
    if !duration.is_finite() || duration <= 0.0 || segments.is_empty() {
        return Err("empty HLS audio playlist".to_owned());
    }
    Ok(MediaPlaylist { segments, duration })
}

fn adts_at(data: &[u8], off: usize) -> Option<AdtsFrame> {
    let h = data.get(off..off + 7)?;
    if h[0] != 0xFF || h[1] & 0xF6 != 0xF0 {
        return None;
    }
    let header = if h[1] & 1 == 1 { 7 } else { 9 };
    let aot = ((h[2] >> 6) & 0x03) + 1;
    let freq_idx = (h[2] >> 2) & 0x0F;
    let rate = *ADTS_RATES.get(freq_idx as usize)?;
    let channels = (((h[2] & 1) << 2) | (h[3] >> 6)) as u16;
    let len = (((h[3] & 3) as usize) << 11) | ((h[4] as usize) << 3) | ((h[5] as usize) >> 5);
    if len < header || off + len > data.len() || h[6] & 3 != 0 {
        return None;
    }
    Some(AdtsFrame {
        payload: off + header..off + len,
        aot,
        freq_idx,
        rate,
        channels,
        next: off + len,
    })
}

fn strip_id3(data: &[u8]) -> (usize, Option<f64>) {
    if data.len() < 10 || &data[..3] != b"ID3" {
        return (0, None);
    }
    let size = data[6..10]
        .iter()
        .fold(0usize, |n, &b| (n << 7) | (b & 0x7F) as usize);
    let footer = if data[5] & 0x10 != 0 { 10 } else { 0 };
    let end = (10 + size + footer).min(data.len());
    let tag = &data[10..end];
    let ts = tag
        .windows(TIMESTAMP_OWNER.len())
        .position(|w| w == TIMESTAMP_OWNER)
        .and_then(|i| {
            let b = tag.get(i + TIMESTAMP_OWNER.len()..i + TIMESTAMP_OWNER.len() + 8)?;
            let pts = u64::from_be_bytes(b.try_into().ok()?) & ((1 << 33) - 1);
            Some(pts as f64 / 90_000.0)
        });
    (end, ts)
}

mod ts_demux {
    use mpeg2ts_reader::StreamType;
    use mpeg2ts_reader::demultiplex::{
        self, Demultiplex, FilterChangeset, FilterRequest, NullPacketFilter, PatPacketFilter,
        PmtPacketFilter,
    };
    use mpeg2ts_reader::packet::{Packet as TsPacket, Pid};
    use mpeg2ts_reader::pes::{ElementaryStreamConsumer, PesContents, PesHeader, PesPacketFilter};

    mpeg2ts_reader::packet_filter_switch! {
        TsFilter<TsAudioContext> {
            Pat: PatPacketFilter<TsAudioContext>,
            Pmt: PmtPacketFilter<TsAudioContext>,
            Audio: PesPacketFilter<TsAudioContext, TsAudioConsumer>,
            Ignore: NullPacketFilter<TsAudioContext>,
        }
    }

    #[derive(Default)]
    pub struct TsAudioContext {
        changes: FilterChangeset<TsFilter>,
        audio_pid: Option<Pid>,
        audio: Vec<u8>,
        damaged: bool,
    }

    impl demultiplex::DemuxContext for TsAudioContext {
        type F = TsFilter;

        fn filter_changeset(&mut self) -> &mut FilterChangeset<TsFilter> {
            &mut self.changes
        }

        fn construct(&mut self, request: FilterRequest<'_, '_>) -> TsFilter {
            match request {
                FilterRequest::ByPid(Pid::PAT) => TsFilter::Pat(PatPacketFilter::default()),
                FilterRequest::Pmt {
                    pid,
                    program_number,
                } => TsFilter::Pmt(PmtPacketFilter::new(pid, program_number)),
                FilterRequest::ByStream {
                    stream_type: StreamType::ADTS,
                    stream_info,
                    ..
                } if *self.audio_pid.get_or_insert(stream_info.elementary_pid())
                    == stream_info.elementary_pid() =>
                {
                    TsFilter::Audio(PesPacketFilter::new(TsAudioConsumer))
                }
                _ => TsFilter::Ignore(NullPacketFilter::default()),
            }
        }
    }

    pub struct TsAudioConsumer;

    impl ElementaryStreamConsumer<TsAudioContext> for TsAudioConsumer {
        fn start_stream(&mut self, _: &mut TsAudioContext) {}

        fn begin_packet(&mut self, ctx: &mut TsAudioContext, header: PesHeader<'_>) {
            match header.contents() {
                PesContents::Parsed(Some(packet)) => ctx.audio.extend_from_slice(packet.payload()),
                _ => ctx.damaged = true,
            }
        }

        fn continue_packet(&mut self, ctx: &mut TsAudioContext, data: &[u8]) {
            ctx.audio.extend_from_slice(data);
        }

        fn end_packet(&mut self, _: &mut TsAudioContext) {}

        fn continuity_error(&mut self, ctx: &mut TsAudioContext) {
            ctx.damaged = true;
        }
    }

    pub fn unpack(segment: &[u8]) -> Result<Vec<u8>, String> {
        let (packets, remainder) = segment.as_chunks::<{ TsPacket::SIZE }>();
        if packets.is_empty() || !remainder.is_empty() || !packets.iter().all(|p| p[0] == 0x47) {
            return Err("invalid MPEG-TS segment".to_owned());
        }
        let mut ctx = TsAudioContext::default();
        Demultiplex::new(&mut ctx).push(&mut ctx, segment);
        if ctx.damaged {
            return Err("damaged MPEG-TS audio track".to_owned());
        }
        if ctx.audio.is_empty() {
            return Err("no AAC frames in MPEG-TS segment".to_owned());
        }
        Ok(ctx.audio)
    }
}

/// Extracts raw ADTS AAC bytes from an MPEG-TS segment when `segment` starts with `0x47`.
pub fn unpack_ts_audio(segment: &[u8]) -> Result<Vec<u8>, String> {
    ts_demux::unpack(segment)
}

fn channel_mask(n: u16) -> Channels {
    match n {
        1 => Channels::FRONT_LEFT,
        _ => Channels::FRONT_LEFT | Channels::FRONT_RIGHT,
    }
}

/// Stateful streaming HLS AAC decoder feeding continuous interleaved `f32` PCM frames.
pub struct HlsAudioStream {
    http: Client,
    user_agent: String,
    segments: Vec<(f64, String)>,
    duration_secs: f64,
    cancelled: Arc<AtomicBool>,
    refresh: Option<RefreshHlsFn>,
    refreshes_used: u32,

    /// Small LRU ring of recently downloaded unpacked segments to make short seeks instant.
    cache: VecDeque<(usize, Vec<u8>)>,
    seg_idx: usize,
    seg_data: Vec<u8>,
    seg_off: usize,
    base_ts: Option<f64>,

    decoder: AacDecoder,
    sample_rate: u32,
    channels: u16,
    sample_buf: Option<SampleBuffer<f32>>,
    pcm_buf: Vec<f32>,
    pcm_pos: usize,
    skip_samples: usize,
}

impl HlsAudioStream {
    /// Opens an HLS audio stream (media or master playlist) and positions it at `start_secs`.
    pub fn open(
        http: Client,
        hls_url: &str,
        user_agent: &str,
        start_secs: f64,
        cancelled: Arc<AtomicBool>,
    ) -> Result<(Self, HlsStreamInfo), String> {
        Self::open_with_refresh(http, hls_url, user_agent, start_secs, cancelled, None)
    }

    /// Opens an HLS audio stream with an optional mid-stream refresh callback invoked
    /// whenever googlevideo rejects an expired segment URL with HTTP 403 or 410.
    pub fn open_with_refresh(
        http: Client,
        hls_url: &str,
        user_agent: &str,
        start_secs: f64,
        cancelled: Arc<AtomicBool>,
        refresh: Option<RefreshHlsFn>,
    ) -> Result<(Self, HlsStreamInfo), String> {
        if cancelled.load(Ordering::Relaxed) {
            return Err("stream cancelled".to_owned());
        }
        let playlist = fetch_media_playlist(&http, hls_url, user_agent)?;
        let clamped_start = if start_secs.is_finite() && start_secs > 0.0 {
            start_secs.min((playlist.duration - 0.1).max(0.0))
        } else {
            0.0
        };

        // Load segment 0 (or target segment) to probe sample rate and channel layout.
        let initial_k = playlist
            .segments
            .partition_point(|(s, _)| *s <= clamped_start)
            .saturating_sub(1);

        let first_raw = fetch_segment(&http, &playlist.segments[initial_k].1, user_agent)?;
        let first_unpacked = unpack_segment(first_raw)?;
        let (off, ts) = strip_id3(&first_unpacked);
        let first_frame = (off..first_unpacked.len().min(off + 4096))
            .find_map(|o| adts_at(&first_unpacked, o))
            .ok_or_else(|| "no valid AAC ADTS frames in HLS segment".to_owned())?;

        let sample_rate = first_frame.rate;
        let channels = first_frame.channels;
        if !matches!(channels, 1 | 2) {
            return Err(format!("unsupported AAC channel count: {channels}"));
        }

        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_AAC)
            .with_sample_rate(sample_rate)
            .with_channels(channel_mask(channels));
        let decoder = AacDecoder::try_new(&params, &DecoderOptions::default())
            .map_err(|e| format!("failed to initialize AAC decoder: {e}"))?;

        let base_ts = if initial_k == 0 { ts } else { None };
        let seg_start = playlist.segments[initial_k].0;
        let skip_frames = ((clamped_start - seg_start).max(0.0) * f64::from(sample_rate)) as usize;
        let skip_samples = skip_frames * usize::from(channels);

        let mut cache = VecDeque::with_capacity(MAX_CACHED_SEGMENTS);
        cache.push_back((initial_k, first_unpacked.clone()));

        let info = HlsStreamInfo {
            sample_rate,
            channels,
            duration_secs: playlist.duration,
            actual_start_secs: clamped_start,
        };

        let stream = Self {
            http,
            user_agent: user_agent.to_owned(),
            segments: playlist.segments,
            duration_secs: playlist.duration,
            cancelled,
            refresh,
            refreshes_used: 0,
            cache,
            seg_idx: initial_k,
            seg_data: first_unpacked,
            seg_off: off,
            base_ts,
            decoder,
            sample_rate,
            channels,
            sample_buf: None,
            pcm_buf: Vec::new(),
            pcm_pos: 0,
            skip_samples,
        };
        Ok((stream, info))
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn duration_secs(&self) -> f64 {
        self.duration_secs
    }

    /// Seeks to `target_secs` and returns the landed timestamp in seconds.
    pub fn seek(&mut self, target_secs: f64) -> Result<f64, String> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("stream cancelled".to_owned());
        }
        let t = if target_secs.is_finite() {
            target_secs.clamp(0.0, (self.duration_secs - 0.05).max(0.0))
        } else {
            0.0
        };
        let mut k = self
            .segments
            .partition_point(|(s, _)| *s <= t)
            .saturating_sub(1);
        let mut seg_start = self.load_segment(k)?;
        if seg_start > t && k > 0 {
            k -= 1;
            seg_start = self.load_segment(k)?;
        }
        self.decoder.reset();
        self.pcm_buf.clear();
        self.pcm_pos = 0;
        let skip_frames = ((t - seg_start).max(0.0) * f64::from(self.sample_rate)) as usize;
        self.skip_samples = skip_frames * usize::from(self.channels);
        Ok(t)
    }

    /// Reads up to `max_frames` interleaved `f32` PCM frames into `out`.
    /// Returns the number of frames written (`0` on EOF).
    pub fn read_frames(&mut self, out: &mut [f32]) -> Result<usize, String> {
        let ch = usize::from(self.channels);
        if ch == 0 || out.len() < ch {
            return Ok(0);
        }
        let max_samples = (out.len() / ch) * ch;
        let mut written = 0usize;

        while written < max_samples {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err("stream cancelled".to_owned());
            }
            if self.pcm_pos >= self.pcm_buf.len() && !self.refill()? {
                break;
            }
            let avail = self.pcm_buf.len() - self.pcm_pos;
            let take = avail.min(max_samples - written);
            out[written..written + take]
                .copy_from_slice(&self.pcm_buf[self.pcm_pos..self.pcm_pos + take]);
            self.pcm_pos += take;
            written += take;
        }
        Ok(written / ch)
    }

    fn load_segment(&mut self, k: usize) -> Result<f64, String> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("stream cancelled".to_owned());
        }
        let unpacked = if let Some((_, cached)) = self.cache.iter().find(|(idx, _)| *idx == k) {
            cached.clone()
        } else {
            let raw = self.fetch_segment_with_refresh(k)?;
            let unpacked = unpack_segment(raw)?;
            if self.cache.len() >= MAX_CACHED_SEGMENTS {
                self.cache.pop_front();
            }
            self.cache.push_back((k, unpacked.clone()));
            unpacked
        };

        let (off, ts) = strip_id3(&unpacked);
        self.seg_idx = k;
        self.seg_data = unpacked;
        self.seg_off = off;

        Ok(match (ts, self.base_ts) {
            (Some(t), Some(b)) if t >= b => t - b,
            _ => self.segments[k].0,
        })
    }

    fn fetch_segment_with_refresh(&mut self, k: usize) -> Result<Vec<u8>, String> {
        loop {
            let url = self
                .segments
                .get(k)
                .map(|(_, u)| u.as_str())
                .ok_or_else(|| "segment index out of bounds".to_owned())?;
            match fetch_segment(&self.http, url, &self.user_agent) {
                Ok(bytes) => return Ok(bytes),
                Err(err)
                    if is_refreshable_segment_error(&err)
                        && self.refreshes_used < MAX_HLS_REFRESHES
                        && self.refresh.is_some() =>
                {
                    let Some(refresh_fn) = self.refresh.clone() else {
                        return Err(err);
                    };
                    self.refreshes_used += 1;
                    log::info!(
                        "HLS segment {k} hit {err}; refreshing playlist ({}/{})",
                        self.refreshes_used,
                        MAX_HLS_REFRESHES
                    );
                    let (fresh_hls_url, fresh_ua) = refresh_fn()?;
                    let fresh_playlist =
                        fetch_media_playlist(&self.http, &fresh_hls_url, &fresh_ua)?;
                    if k >= fresh_playlist.segments.len() {
                        return Err(
                            "refreshed HLS playlist shorter than current position".to_owned()
                        );
                    }
                    self.segments = fresh_playlist.segments;
                    self.duration_secs = fresh_playlist.duration;
                    self.user_agent = fresh_ua;
                    self.cache.clear();
                }
                Err(err) => return Err(err),
            }
        }
    }

    fn next_adts_payload(&mut self) -> Result<Option<Vec<u8>>, String> {
        loop {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err("stream cancelled".to_owned());
            }
            if let Some(frame) = adts_at(&self.seg_data, self.seg_off) {
                self.seg_off = frame.next;
                return Ok(Some(self.seg_data[frame.payload].to_vec()));
            }
            let resync = (self.seg_off + 1..self.seg_data.len().saturating_sub(1))
                .find(|&i| self.seg_data[i] == 0xFF && self.seg_data[i + 1] & 0xF6 == 0xF0);
            match resync {
                Some(i) if self.seg_off < self.seg_data.len() => {
                    self.seg_off = i;
                }
                _ => {
                    if self.seg_idx + 1 >= self.segments.len() {
                        return Ok(None);
                    }
                    self.load_segment(self.seg_idx + 1)?;
                }
            }
        }
    }

    fn refill(&mut self) -> Result<bool, String> {
        loop {
            let Some(payload) = self.next_adts_payload()? else {
                return Ok(false);
            };
            let packet = Packet::new_from_slice(0, 0, AAC_FRAME_SAMPLES, &payload);
            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    let (spec, cap) = (*decoded.spec(), decoded.capacity() as u64);
                    let sb = match &mut self.sample_buf {
                        Some(sb) if sb.capacity() >= cap as usize * spec.channels.count() => sb,
                        slot => slot.insert(SampleBuffer::new(cap, spec)),
                    };
                    sb.copy_interleaved_ref(decoded);
                    self.pcm_buf.clear();
                    self.pcm_buf.extend_from_slice(sb.samples());
                    let drop = self.skip_samples.min(self.pcm_buf.len());
                    self.skip_samples -= drop;
                    self.pcm_pos = drop;
                    if self.pcm_pos < self.pcm_buf.len() {
                        return Ok(true);
                    }
                }
                Err(e) => {
                    log::debug!("skipping damaged HLS AAC frame: {e}");
                }
            }
        }
    }
}

fn fetch_media_playlist(
    http: &Client,
    hls_url: &str,
    user_agent: &str,
) -> Result<MediaPlaylist, String> {
    let mut current_url = hls_url.trim().to_owned();
    if current_url.is_empty() {
        return Err("empty HLS playlist URL".to_owned());
    }
    for _ in 0..2 {
        let mut req = http.get(&current_url).timeout(Duration::from_secs(10));
        if !user_agent.is_empty() {
            req = req.header("User-Agent", user_agent);
        }
        let resp = req
            .send()
            .map_err(|e| format!("failed to fetch HLS playlist: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HLS playlist HTTP {}", resp.status().as_u16()));
        }
        let base = resp.url().clone();
        let text = resp
            .text()
            .map_err(|e| format!("failed to read HLS playlist: {e}"))?;
        if text.contains("#EXT-X-MEDIA:") && !text.contains("#EXTINF:") {
            if let Some(audio_url) = extract_audio_hls_url(&text, AudioQuality::High) {
                current_url = audio_url;
                continue;
            }
            return Err("master HLS playlist had no audio variant".to_owned());
        }
        return parse_media_playlist(&base, &text);
    }
    Err("HLS playlist redirect depth exceeded".to_owned())
}

fn is_refreshable_segment_error(err: &str) -> bool {
    err.contains("HTTP 403") || err.contains("HTTP 410")
}

fn fetch_segment(http: &Client, url: &str, user_agent: &str) -> Result<Vec<u8>, String> {
    let mut req = http.get(url).timeout(Duration::from_secs(12));
    if !user_agent.is_empty() {
        req = req.header("User-Agent", user_agent);
    }
    let resp = req
        .send()
        .map_err(|e| format!("failed to fetch HLS segment: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HLS segment HTTP {}", resp.status().as_u16()));
    }
    resp.bytes()
        .map(|b| b.to_vec())
        .map_err(|e| format!("failed to read HLS segment bytes: {e}"))
}

fn unpack_segment(raw: Vec<u8>) -> Result<Vec<u8>, String> {
    if raw.first() == Some(&0x47) && raw.len() >= TsPacket::SIZE {
        unpack_ts_audio(&raw)
    } else {
        Ok(raw)
    }
}

/// Summary returned after downloading an HLS audio stream and muxing it to a plain `.m4a`.
#[derive(Clone, Debug, Serialize)]
pub struct HlsDownloadResult {
    pub bytes_written: u64,
    pub duration_secs: f64,
}

fn mp4_box(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let size = (body.len() + 8) as u32;
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend_from_slice(&size.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    out
}

fn mp4_full_box(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut full = Vec::with_capacity(4 + body.len());
    let vf = (u32::from(version) << 24) | (flags & 0x00FF_FFFF);
    full.extend_from_slice(&vf.to_be_bytes());
    full.extend_from_slice(body);
    mp4_box(kind, &full)
}

struct AacTrackSpec {
    sample_rate: u32,
    channels: u16,
    aot: u8,
    freq_idx: u8,
    avg_bitrate: u32,
}

fn build_moov_for_aac(
    spec: &AacTrackSpec,
    frame_sizes: &[u32],
    chunk_offsets: &[u32],
    chunk_frames: u32,
) -> Vec<u8> {
    let sample_rate = spec.sample_rate;
    let channels = spec.channels;
    let aot = spec.aot;
    let freq_idx = spec.freq_idx;
    let avg_bitrate = spec.avg_bitrate;
    let total_frames = frame_sizes.len() as u32;
    let total_samples = total_frames.saturating_mul(AAC_FRAME_SAMPLES as u32);
    let identity_matrix: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

    // mvhd (version 0)
    let mut mvhd_body = Vec::with_capacity(96);
    mvhd_body.extend_from_slice(&0u32.to_be_bytes()); // creation_time
    mvhd_body.extend_from_slice(&0u32.to_be_bytes()); // modification_time
    mvhd_body.extend_from_slice(&sample_rate.to_be_bytes()); // timescale
    mvhd_body.extend_from_slice(&total_samples.to_be_bytes()); // duration
    mvhd_body.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // rate 1.0
    mvhd_body.extend_from_slice(&0x0100u16.to_be_bytes()); // volume 1.0
    mvhd_body.extend_from_slice(&[0u8; 10]); // reserved
    for m in identity_matrix {
        mvhd_body.extend_from_slice(&m.to_be_bytes());
    }
    mvhd_body.extend_from_slice(&[0u8; 24]); // pre_defined
    mvhd_body.extend_from_slice(&2u32.to_be_bytes()); // next_track_id
    let mvhd = mp4_full_box(b"mvhd", 0, 0, &mvhd_body);

    // tkhd (version 0, flags = 3: track enabled | in movie)
    let mut tkhd_body = Vec::with_capacity(80);
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // creation_time
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // modification_time
    tkhd_body.extend_from_slice(&1u32.to_be_bytes()); // track_id
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // reserved
    tkhd_body.extend_from_slice(&total_samples.to_be_bytes()); // duration
    tkhd_body.extend_from_slice(&[0u8; 8]); // reserved
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // layer
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // alternate_group
    tkhd_body.extend_from_slice(&0x0100u16.to_be_bytes()); // volume 1.0
    tkhd_body.extend_from_slice(&0u16.to_be_bytes()); // reserved
    for m in identity_matrix {
        tkhd_body.extend_from_slice(&m.to_be_bytes());
    }
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // width
    tkhd_body.extend_from_slice(&0u32.to_be_bytes()); // height
    let tkhd = mp4_full_box(b"tkhd", 0, 3, &tkhd_body);

    // mdhd (version 0)
    let mut mdhd_body = Vec::with_capacity(20);
    mdhd_body.extend_from_slice(&0u32.to_be_bytes()); // creation_time
    mdhd_body.extend_from_slice(&0u32.to_be_bytes()); // modification_time
    mdhd_body.extend_from_slice(&sample_rate.to_be_bytes()); // timescale
    mdhd_body.extend_from_slice(&total_samples.to_be_bytes()); // duration
    mdhd_body.extend_from_slice(&0x55C4u16.to_be_bytes()); // language = "und"
    mdhd_body.extend_from_slice(&0u16.to_be_bytes()); // pre_defined
    let mdhd = mp4_full_box(b"mdhd", 0, 0, &mdhd_body);

    // hdlr
    let mut hdlr_body = Vec::with_capacity(33);
    hdlr_body.extend_from_slice(&0u32.to_be_bytes()); // pre_defined
    hdlr_body.extend_from_slice(b"soun");
    hdlr_body.extend_from_slice(&[0u8; 12]); // reserved
    hdlr_body.extend_from_slice(b"SoundHandler\0");
    let hdlr = mp4_full_box(b"hdlr", 0, 0, &hdlr_body);

    // smhd
    let smhd = mp4_full_box(b"smhd", 0, 0, &[0u8; 4]);

    // dinf -> dref -> url (self-contained)
    let url_box = mp4_full_box(b"url ", 0, 1, &[]);
    let mut dref_body = Vec::with_capacity(4 + url_box.len());
    dref_body.extend_from_slice(&1u32.to_be_bytes());
    dref_body.extend_from_slice(&url_box);
    let dref = mp4_full_box(b"dref", 0, 0, &dref_body);
    let dinf = mp4_box(b"dinf", &dref);

    // esds (ISO 14496-14 Elementary Stream Descriptor with 2-byte AudioSpecificConfig)
    let asc: u16 = (u16::from(aot & 0x1F) << 11)
        | (u16::from(freq_idx & 0x0F) << 7)
        | ((channels & 0x0F) << 3);
    let max_br = avg_bitrate.max(128_000);
    let mut esds_body = Vec::with_capacity(27);
    esds_body.push(0x03); // ES_DescrTag
    esds_body.push(25); // length
    esds_body.extend_from_slice(&1u16.to_be_bytes()); // ES_ID
    esds_body.push(0x00); // streamDependenceFlag / URL_Flag / OCRstreamFlag
    esds_body.push(0x04); // DecoderConfigDescrTag
    esds_body.push(17); // length (13 + 4)
    esds_body.push(0x40); // objectTypeIndication: Audio ISO/IEC 14496-3
    esds_body.push(0x15); // streamType: Audio (5 << 2) | 1
    esds_body.extend_from_slice(&[0x00, 0x00, 0x00]); // bufferSizeDB
    esds_body.extend_from_slice(&max_br.to_be_bytes()); // maxBitrate
    esds_body.extend_from_slice(&avg_bitrate.to_be_bytes()); // avgBitrate
    esds_body.push(0x05); // DecSpecificInfoTag
    esds_body.push(2); // length
    esds_body.extend_from_slice(&asc.to_be_bytes());
    esds_body.push(0x06); // SLConfigDescrTag
    esds_body.push(1); // length
    esds_body.push(0x02); // predefined MP4
    let esds = mp4_full_box(b"esds", 0, 0, &esds_body);

    // mp4a sample entry
    let mut mp4a_body = Vec::with_capacity(28 + esds.len());
    mp4a_body.extend_from_slice(&[0u8; 6]); // reserved
    mp4a_body.extend_from_slice(&1u16.to_be_bytes()); // data_reference_index
    mp4a_body.extend_from_slice(&[0u8; 8]); // reserved
    mp4a_body.extend_from_slice(&channels.to_be_bytes());
    mp4a_body.extend_from_slice(&16u16.to_be_bytes()); // sample_size
    mp4a_body.extend_from_slice(&0u32.to_be_bytes()); // pre_defined + reserved
    mp4a_body.extend_from_slice(&(sample_rate << 16).to_be_bytes()); // 16.16 fixed point
    mp4a_body.extend_from_slice(&esds);
    let mp4a = mp4_box(b"mp4a", &mp4a_body);

    // stsd
    let mut stsd_body = Vec::with_capacity(4 + mp4a.len());
    stsd_body.extend_from_slice(&1u32.to_be_bytes());
    stsd_body.extend_from_slice(&mp4a);
    let stsd = mp4_full_box(b"stsd", 0, 0, &stsd_body);

    // stts
    let mut stts_body = Vec::with_capacity(12);
    stts_body.extend_from_slice(&1u32.to_be_bytes());
    stts_body.extend_from_slice(&total_frames.to_be_bytes());
    stts_body.extend_from_slice(&(AAC_FRAME_SAMPLES as u32).to_be_bytes());
    let stts = mp4_full_box(b"stts", 0, 0, &stts_body);

    // stsc
    let full_chunks = total_frames / chunk_frames;
    let rem_frames = total_frames % chunk_frames;
    let mut stsc_body = Vec::with_capacity(28);
    if full_chunks == 0 {
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&rem_frames.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
    } else if rem_frames == 0 {
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&chunk_frames.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
    } else {
        stsc_body.extend_from_slice(&2u32.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&chunk_frames.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
        stsc_body.extend_from_slice(&(full_chunks + 1).to_be_bytes());
        stsc_body.extend_from_slice(&rem_frames.to_be_bytes());
        stsc_body.extend_from_slice(&1u32.to_be_bytes());
    }
    let stsc = mp4_full_box(b"stsc", 0, 0, &stsc_body);

    // stsz
    let mut stsz_body = Vec::with_capacity(8 + frame_sizes.len() * 4);
    stsz_body.extend_from_slice(&0u32.to_be_bytes()); // uniform sample_size = 0
    stsz_body.extend_from_slice(&total_frames.to_be_bytes());
    for &sz in frame_sizes {
        stsz_body.extend_from_slice(&sz.to_be_bytes());
    }
    let stsz = mp4_full_box(b"stsz", 0, 0, &stsz_body);

    // stco
    let mut stco_body = Vec::with_capacity(4 + chunk_offsets.len() * 4);
    stco_body.extend_from_slice(&(chunk_offsets.len() as u32).to_be_bytes());
    for &off in chunk_offsets {
        stco_body.extend_from_slice(&off.to_be_bytes());
    }
    let stco = mp4_full_box(b"stco", 0, 0, &stco_body);

    let mut stbl_body =
        Vec::with_capacity(stsd.len() + stts.len() + stsc.len() + stsz.len() + stco.len());
    stbl_body.extend_from_slice(&stsd);
    stbl_body.extend_from_slice(&stts);
    stbl_body.extend_from_slice(&stsc);
    stbl_body.extend_from_slice(&stsz);
    stbl_body.extend_from_slice(&stco);
    let stbl = mp4_box(b"stbl", &stbl_body);

    let mut minf_body = Vec::with_capacity(smhd.len() + dinf.len() + stbl.len());
    minf_body.extend_from_slice(&smhd);
    minf_body.extend_from_slice(&dinf);
    minf_body.extend_from_slice(&stbl);
    let minf = mp4_box(b"minf", &minf_body);

    let mut mdia_body = Vec::with_capacity(mdhd.len() + hdlr.len() + minf.len());
    mdia_body.extend_from_slice(&mdhd);
    mdia_body.extend_from_slice(&hdlr);
    mdia_body.extend_from_slice(&minf);
    let mdia = mp4_box(b"mdia", &mdia_body);

    let mut trak_body = Vec::with_capacity(tkhd.len() + mdia.len());
    trak_body.extend_from_slice(&tkhd);
    trak_body.extend_from_slice(&mdia);
    let trak = mp4_box(b"trak", &trak_body);

    let mut moov_body = Vec::with_capacity(mvhd.len() + trak.len());
    moov_body.extend_from_slice(&mvhd);
    moov_body.extend_from_slice(&trak);
    mp4_box(b"moov", &moov_body)
}

/// Packages raw AAC access units extracted from ADTS frames into a standard plain `.m4a`
/// (ISO BMFF `ftyp` + `moov` + `mdat`) playable natively by Apple CoreAudio (`AVPlayer`,
/// `AVAudioFile`), Android `ExoPlayer`, and `symphonia`.
pub fn mux_adts_frames_to_m4a(
    raw_adts_stream: &[u8],
) -> Result<(Vec<u8>, f64), String> {
    const CHUNK_FRAMES: usize = 32;

    let mut aot: Option<u8> = None;
    let mut freq_idx: Option<u8> = None;
    let mut sample_rate: Option<u32> = None;
    let mut channels: Option<u16> = None;
    let mut frame_sizes: Vec<u32> = Vec::new();
    let mut mdat_payload: Vec<u8> = Vec::with_capacity(raw_adts_stream.len());

    let mut off = 0usize;
    while off + 7 <= raw_adts_stream.len() {
        if let Some(frame) = adts_at(raw_adts_stream, off) {
            let payload = &raw_adts_stream[frame.payload];
            if !payload.is_empty() {
                if sample_rate.is_none() {
                    if !matches!(frame.channels, 1 | 2) {
                        return Err(format!("unsupported AAC channel count: {}", frame.channels));
                    }
                    aot = Some(frame.aot);
                    freq_idx = Some(frame.freq_idx);
                    sample_rate = Some(frame.rate);
                    channels = Some(frame.channels);
                }
                frame_sizes.push(payload.len() as u32);
                mdat_payload.extend_from_slice(payload);
            }
            off = frame.next;
        } else {
            let Some(next_sync) = (off + 1..raw_adts_stream.len().saturating_sub(1))
                .find(|&i| raw_adts_stream[i] == 0xFF && raw_adts_stream[i + 1] & 0xF6 == 0xF0)
            else {
                break;
            };
            off = next_sync;
        }
    }

    let (Some(aot), Some(freq_idx), Some(sample_rate), Some(channels)) =
        (aot, freq_idx, sample_rate, channels)
    else {
        return Err("no valid AAC ADTS frames found in HLS segments".to_owned());
    };
    if frame_sizes.is_empty() {
        return Err("empty AAC payload".to_owned());
    }

    let duration_secs = (frame_sizes.len() as f64 * AAC_FRAME_SAMPLES as f64) / f64::from(sample_rate);
    let avg_bitrate = if duration_secs > 0.0 {
        ((mdat_payload.len() as f64 * 8.0) / duration_secs) as u32
    } else {
        128_000
    };

    let chunk_count = frame_sizes.len().div_ceil(CHUNK_FRAMES);
    let ftyp = mp4_box(b"ftyp", b"M4A \0\0\0\0M4A mp42isom");

    let spec = AacTrackSpec {
        sample_rate,
        channels,
        aot,
        freq_idx,
        avg_bitrate,
    };

    // Pass 1: measure exact `moov` size with placeholder chunk offsets.
    let dummy_offsets = vec![0u32; chunk_count];
    let dummy_moov = build_moov_for_aac(
        &spec,
        &frame_sizes,
        &dummy_offsets,
        CHUNK_FRAMES as u32,
    );
    let mdat_data_start = ftyp.len() + dummy_moov.len() + 8;
    let total_size = mdat_data_start + mdat_payload.len();
    if total_size > i32::MAX as usize {
        return Err("M4A output exceeds 32-bit chunk offset limit".to_owned());
    }

    // Pass 2: compute exact `stco` offsets into `mdat`.
    let mut offsets = Vec::with_capacity(chunk_count);
    let mut cursor = mdat_data_start as u32;
    for chunk in frame_sizes.chunks(CHUNK_FRAMES) {
        offsets.push(cursor);
        let chunk_bytes: u32 = chunk.iter().copied().sum();
        cursor = cursor.saturating_add(chunk_bytes);
    }
    let moov = build_moov_for_aac(
        &spec,
        &frame_sizes,
        &offsets,
        CHUNK_FRAMES as u32,
    );

    let mut out = Vec::with_capacity(total_size);
    out.extend_from_slice(&ftyp);
    out.extend_from_slice(&moov);
    out.extend_from_slice(&((mdat_payload.len() + 8) as u32).to_be_bytes());
    out.extend_from_slice(b"mdat");
    out.extend_from_slice(&mdat_payload);
    Ok((out, duration_secs))
}

/// Downloads an entire Apple HLS audio stream (`.m3u8`), extracts raw AAC ADTS frames
/// from every segment (both packed-audio ID3+ADTS and MPEG-TS), remuxes into a standard
/// plain `.m4a`, and writes it atomically to `dest_path`.
pub fn download_hls_to_m4a(
    http: &Client,
    hls_url: &str,
    user_agent: &str,
    dest_path: &Path,
) -> Result<HlsDownloadResult, String> {
    let playlist = fetch_media_playlist(http, hls_url, user_agent)?;
    let mut all_adts = Vec::with_capacity(playlist.segments.len() * 64 * 1024);

    for (idx, (_, seg_url)) in playlist.segments.iter().enumerate() {
        let mut last_err = None;
        let mut fetched = None;
        for retry in 0..3u32 {
            if retry > 0 {
                std::thread::sleep(Duration::from_millis(200 * u64::from(retry)));
            }
            match fetch_segment(http, seg_url, user_agent) {
                Ok(raw) => {
                    fetched = Some(raw);
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        }
        let raw = fetched.ok_or_else(|| {
            last_err.unwrap_or_else(|| format!("failed to fetch HLS segment {idx}"))
        })?;
        let unpacked = unpack_segment(raw)?;
        let (off, _) = strip_id3(&unpacked);
        if off < unpacked.len() {
            all_adts.extend_from_slice(&unpacked[off..]);
        }
    }

    let (m4a_bytes, duration_secs) = mux_adts_frames_to_m4a(&all_adts)?;
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create download directory: {e}"))?;
    }
    let tmp_name = format!(
        ".{}.hls.tmp",
        dest_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("track")
    );
    let tmp_path = dest_path.with_file_name(tmp_name);
    fs::write(&tmp_path, &m4a_bytes)
        .map_err(|e| format!("failed to write temporary M4A file: {e}"))?;
    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    fs::rename(&tmp_path, dest_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("failed to move M4A file into place: {e}")
    })?;

    Ok(HlsDownloadResult {
        bytes_written: m4a_bytes.len() as u64,
        duration_secs: if duration_secs > 0.0 {
            duration_secs
        } else {
            playlist.duration
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_adts_frame(payload_len: usize) -> Vec<u8> {
        let len = payload_len + 7;
        let mut f = vec![
            0xFF,
            0xF1,
            (1 << 6) | (4 << 2),
            (2 << 6) | ((len >> 11) & 3) as u8,
            ((len >> 3) & 0xFF) as u8,
            (((len & 7) << 5) as u8) | 0x1F,
            0xFC,
        ];
        f.resize(len, 0x21);
        f
    }

    fn make_id3_tag(pts: u64) -> Vec<u8> {
        let mut body = b"PRIV".to_vec();
        let content = [TIMESTAMP_OWNER, &pts.to_be_bytes()].concat();
        body.extend_from_slice(&(content.len() as u32).to_be_bytes());
        body.extend_from_slice(&[0, 0]);
        body.extend_from_slice(&content);
        let n = body.len();
        let mut tag = vec![
            b'I',
            b'D',
            b'3',
            4,
            0,
            0,
            ((n >> 21) as u8) & 0x7F,
            ((n >> 14) as u8) & 0x7F,
            ((n >> 7) as u8) & 0x7F,
            (n as u8) & 0x7F,
        ];
        tag.extend_from_slice(&body);
        tag
    }

    #[test]
    fn parses_media_playlist_segments_and_duration() {
        let base = Url::parse("https://example.com/hls/index.m3u8").unwrap();
        let m3u8 = "#EXTM3U\n#EXT-X-TARGETDURATION:6\n#EXTINF:5.0,\nseg0.aac\n#EXTINF:5.5,\nhttps://cdn.example.com/seg1.aac\n#EXT-X-ENDLIST\n";
        let pl = parse_media_playlist(&base, m3u8).unwrap();
        assert_eq!(pl.segments.len(), 2);
        assert_eq!(
            pl.segments[0],
            (0.0, "https://example.com/hls/seg0.aac".to_owned())
        );
        assert_eq!(
            pl.segments[1],
            (5.0, "https://cdn.example.com/seg1.aac".to_owned())
        );
        assert!((pl.duration - 10.5).abs() < 1e-6);
    }

    #[test]
    fn strips_id3_and_parses_consecutive_adts_frames() {
        let tag = make_id3_tag(450_000); // 5.0s at 90 kHz
        let mut seg = tag.clone();
        seg.extend(make_adts_frame(80));
        seg.extend(make_adts_frame(64));

        let (off, ts) = strip_id3(&seg);
        assert_eq!(off, tag.len());
        assert!((ts.unwrap() - 5.0).abs() < 1e-4);

        let f1 = adts_at(&seg, off).unwrap();
        assert_eq!((f1.rate, f1.channels, f1.payload.len()), (44_100, 2, 80));
        let f2 = adts_at(&seg, f1.next).unwrap();
        assert_eq!(f2.payload.len(), 64);
        assert_eq!(f2.next, seg.len());
    }

    #[test]
    fn rejects_invalid_mpeg_ts_bytes() {
        assert!(unpack_ts_audio(b"not a ts packet").is_err());
    }

    #[test]
    fn muxes_adts_frames_into_valid_m4a_box_layout() {
        let mut adts = Vec::new();
        for i in 0..40 {
            adts.extend(make_adts_frame(64 + (i % 16)));
        }
        let (m4a, dur) = mux_adts_frames_to_m4a(&adts).unwrap();
        assert!(dur > 0.9 && dur < 1.0, "unexpected duration: {dur}");
        // Verify top-level MP4 boxes: ftyp -> moov -> mdat covering the entire buffer.
        let mut pos = 0usize;
        let mut kinds = Vec::new();
        while pos + 8 <= m4a.len() {
            let sz = u32::from_be_bytes(m4a[pos..pos + 4].try_into().unwrap()) as usize;
            assert!(sz >= 8 && pos + sz <= m4a.len(), "invalid box size {sz} at {pos}");
            kinds.push(&m4a[pos + 4..pos + 8]);
            pos += sz;
        }
        assert_eq!(pos, m4a.len());
        assert_eq!(kinds, vec![b"ftyp", b"moov", b"mdat"]);
        // Verify AudioSpecificConfig for AAC-LC (2), 44100 Hz (idx 4), stereo (2): 0x1210
        assert!(m4a.windows(2).any(|w| w == [0x12, 0x10]));
    }
}
