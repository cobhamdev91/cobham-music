//! Pure-Rust gapless HLS AAC audio streamer for native iOS `AVAudioEngine` DSP.
//!
//! Parses YouTube `VISIONOS` Apple HLS `.m3u8` playlists, unpacks both Apple packed
//! audio (`ID3` + ADTS) and MPEG-TS (`0x47`) segments, and decodes continuous
//! interleaved `f32` PCM frames through a persistent Symphonia `AacDecoder`.

use std::collections::VecDeque;
use std::ops::Range;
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
    let rate = *ADTS_RATES.get(((h[2] >> 2) & 0xF) as usize)?;
    let channels = (((h[2] & 1) << 2) | (h[3] >> 6)) as u16;
    let len = (((h[3] & 3) as usize) << 11) | ((h[4] as usize) << 3) | ((h[5] as usize) >> 5);
    if len < header || off + len > data.len() || h[6] & 3 != 0 {
        return None;
    }
    Some(AdtsFrame {
        payload: off + header..off + len,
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
}
