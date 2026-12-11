//! Decoding YouTube's AAC audio with symphonia, as a rodio `Source`.
//!
//! rodio's own symphonia wrapper panics on YouTube's fragmented (DASH) MP4
//! files, so we drive symphonia ourselves.

use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use rodio::source::SeekError;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{Decoder, DecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

use crate::error::AudioError;

pub struct AacSource {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    buf: Option<SampleBuffer<f32>>,
    buf_frames: u64,
    pos: usize,
    channels: u16,
    rate: u32,
    duration: Option<Duration>,
}

impl AacSource {
    pub fn new(bytes: Arc<[u8]>) -> Result<Self, AudioError> {
        let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("m4a");
        let probed = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions {
                    enable_gapless: true,
                    ..Default::default()
                },
                &MetadataOptions::default(),
            )
            .map_err(|e| AudioError::UnsupportedFormat(e.to_string()))?;
        let format = probed.format;
        let track = format.default_track().ok_or(AudioError::NoAudioTrack)?;
        let params = &track.codec_params;
        let rate = params.sample_rate.ok_or(AudioError::UnknownSampleRate)?;
        let channels = params.channels.map_or(2, |c| c.count() as u16);
        let duration = params.time_base.zip(params.n_frames).map(|(tb, n)| {
            let t = tb.calc_time(n);
            Duration::from_secs(t.seconds) + Duration::from_secs_f64(t.frac)
        });
        let decoder = symphonia::default::get_codecs()
            .make(params, &DecoderOptions::default())
            .map_err(|e| AudioError::NoDecoder(e.to_string()))?;
        let track_id = track.id;
        Ok(Self {
            format,
            decoder,
            track_id,
            buf: None,
            buf_frames: 0,
            pos: 0,
            channels,
            rate,
            duration,
        })
    }

    /// Decodes the next packet into `buf`; false at the end of the stream.
    fn refill(&mut self) -> bool {
        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(SymError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(_) => return false, // end of stream (or unreadable): stop
            };
            if packet.track_id() != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(audio) => {
                    let spec = *audio.spec();
                    let frames = audio.capacity() as u64;
                    if self.buf.is_none() || frames > self.buf_frames {
                        self.buf = Some(SampleBuffer::new(frames, spec));
                        self.buf_frames = frames;
                    }
                    let buf = self.buf.as_mut().unwrap();
                    buf.copy_interleaved_ref(audio);
                    self.pos = 0;
                    if !buf.samples().is_empty() {
                        return true;
                    }
                }
                Err(SymError::DecodeError(_)) => continue, // skip a corrupt packet
                Err(_) => return false,
            }
        }
    }
}

impl Iterator for AacSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        loop {
            if let Some(buf) = &self.buf
                && let Some(&s) = buf.samples().get(self.pos)
            {
                self.pos += 1;
                return Some(s);
            }
            if !self.refill() {
                return None;
            }
        }
    }
}

impl rodio::Source for AacSource {
    fn current_frame_len(&self) -> Option<usize> {
        None // channel count and sample rate never change within a song
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.duration
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let time = Time::new(pos.as_secs(), f64::from(pos.subsec_nanos()) / 1e9);
        self.format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time,
                    track_id: Some(self.track_id),
                },
            )
            .map_err(|e| SeekError::Other(Box::new(std::io::Error::other(e.to_string()))))?;
        self.decoder.reset();
        self.buf = None;
        self.pos = 0;
        Ok(())
    }
}
