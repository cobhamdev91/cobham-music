# Cobham Music Native Streaming DSP, 10-Band Equalizer, and Acoustic Spaces Design

## Goal

Fix the silent EQ bypass on iOS online playback and upgrade both native iOS (`CobhamMusic`) and Desktop (`cobham-music`) to a real-time studio-grade audio DSP architecture featuring a 10-band equalizer, rich acoustic space presets (Studio, Cozy Room, Acoustic Lounge, Studio Plate, Concert Hall, Grand Hall, Cathedral, Live Stadium, Karaoke Stage), echo/delay, anti-clipping headroom control, and instant zero-wait DSP processing on 100% of streamed and offline audio tracks.

## Root Cause of Unresponsive iOS EQ

YouTube's `VISIONOS` InnerTube client serves audio-only HLS `.m3u8` playlists and frequently omits or blocks progressive MP4 downloads past 1 MiB. Previously, `AudioPlayerManager` played online streams via `AVPlayer` (bypassing `AVAudioEngine`) and attempted to download the full track from `stream.url` before calling `AVAudioFile(forReading:)`. When `stream.url` pointed to an `.m3u8` playlist or failed HTTP download, `AVAudioFile` failed silently and `usingProAudio` remained `false`, leaving EQ adjustments completely inaudible on streamed songs.

## Shared Rust Core and Streaming Decoder Architecture

All HLS playlist parsing, segment demuxing, gapless AAC decoding, and DSP preset definitions live in `crates/cobham-core` as the single source of truth and are exposed to iOS through `crates/cobham-ios-ffi`:

- **Gapless HLS AAC PCM Decoder (`crates/cobham-core/src/hls_audio.rs`)**:
  - Uses pure-Rust `symphonia` (`aac`) and `mpeg2ts-reader` (no C dependencies, builds cleanly for `aarch64-apple-ios`).
  - Parses `#EXTINF:` media playlists into an indexed segment timeline `(start_secs, duration_secs, url)`.
  - Unpacks both Apple packed-audio segments (optional `ID3` header + raw ADTS AAC frames) and MPEG-TS segments (`0x47` packets demuxed to ADTS AAC).
  - Keeps a single persistent `AacDecoder` instance across consecutive segments so segment boundaries are sample-continuous with zero MDCT reset clicks.
  - Supports instant seeking by binary-searching the segment table, jumping straight to the covering segment, and trimming leading PCM frames to the exact target timestamp.
  - Uses an `Arc<AtomicBool>` cancellation flag so closing a stream from the UI thread aborts any in-flight work immediately without blocking.
- **Zero-Allocation PCM C-ABI Bridge (`crates/cobham-ios-ffi/src/lib.rs`, `ios/CobhamMusic/Bridge/cobham_ffi.h`)**:
  - `cobham_audio_stream_open(hls_url, user_agent, start_secs)` returns stream metadata (`handle`, `sample_rate`, `channels`, `duration_secs`, `actual_start_secs`).
  - `cobham_audio_stream_read(handle, out_pcm, max_frames)` writes interleaved `f32` PCM frames directly into a caller-owned buffer (`> 0` frames, `0` EOF, `< 0` error).
  - `cobham_audio_stream_seek(handle, target_secs)` seeks to any timestamp and returns the actual landed position in seconds.
  - `cobham_audio_stream_close(handle)` cancels and releases the stream handle cleanly.
- **Shared 10-Band EQ and Acoustic Space Catalog (`crates/cobham-core/src/eq.rs`)**:
  - Upgrades `cobham-core` EQ from 6 bands to the exact 10 octave-spaced bands used on Desktop (`[31.25, 62.5, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]` Hz).
  - Exports curated EQ presets (`flat`, `bass_boost`, `deep_bass`, `treble_boost`, `vocal`, `pop`, `rock`, `electronic`, `acoustic`, `classical`, `jazz`, `hip_hop`, `rnb`, `late_night`, `studio_reference`, `karaoke_vocal`, `airpods_pro`, `harman_target`) and acoustic space presets (`off`, `studio`, `room`, `lounge`, `plate`, `hall`, `grand_hall`, `cathedral`, `arena`, `karaoke`) with default reverb wet mix and echo parameters via `cobham_eq_presets`.

## Native iOS `AVAudioEngine` DSP Pipeline

- **Signal Chain (`ios/CobhamMusic/Sources/ProAudioController.swift`)**:
  - `AVAudioPlayerNode -> AVAudioUnitTimePitch -> AVAudioUnitEQ(10 bands + anti-clipping globalGain) -> AVAudioUnitReverb -> AVAudioUnitDelay -> mainMixerNode`.
  - Runs in two unified source modes:
    1. **Offline File Mode (`load(fileURL:...)`)**: opens local `.m4a` files directly with `AVAudioFile` and schedules via `scheduleSegment`.
    2. **Live Streaming Mode (`loadStream(hlsURL:userAgent:startAt:...)`)**: pumps decoded PCM frames from `cobham_audio_stream_read` on a dedicated background queue into a 4-buffer (~1.5s) lookahead ring of `AVAudioPCMBuffer`s scheduled on `AVAudioPlayerNode`.
  - All EQ gains, anti-clipping preamp attenuation (`globalGain = -maxPositiveBandGain`), `AVAudioUnitReverbPreset` + `wetDryMix`, `AVAudioUnitDelay` (`delayTime`, `feedback`, `wetDryMix`), pitch (`semitones * 100`), and playback rate (`0.5x..2.0x`) update live with zero restart or stutter.
- **Playback Coordinator (`ios/CobhamMusic/Sources/AudioPlayerManager.swift`)**:
  - Activates `ProAudioController` whenever any DSP control is active (`eqConfig.enabled || spaceConfig.isActive || pitchSemitones != 0`) in Audio mode.
  - When DSP is already active, streamed HLS tracks start directly on `ProAudioController.loadStream(...)` from millisecond 0 without waiting for a full-track cache download.
  - When a user enables EQ or an Acoustic Space mid-track while `AVPlayer` is playing, `AudioPlayerManager` stages `ProAudioController.loadStream(..., startAt: livePosition)` and swaps atomically (stopping `AVPlayer` first) to guarantee the single-active-engine invariant.
  - Backward-compatible `EqConfig` decoding migrates legacy 6-band saved arrays cleanly to 10 bands.

## Desktop Audio DSP Parity and Localization

- **Desktop Reverb Spaces (`src/audio/reverb.rs`)**:
  - Expands `RoomSize` from 3 presets (`Room`, `Hall`, `BigHall`) to 7 acoustic environments (`Studio`, `Room`, `Lounge`, `Plate`, `Hall`, `BigHall`, `Cathedral`, `Arena`) with tailored Freeverb comb feedback and high-frequency damping coefficients while keeping legacy saved keys compatible.
- **Desktop EQ Presets (`src/audio/eq.rs`, `src/ui/pages.rs`)**:
  - Adds `Deep bass`, `Jazz`, `Hip-Hop`, `R&B`, `Studio`, and `Karaoke` presets alongside the existing 10 presets.
- **Four-Locale Coverage**:
  - Updates `ios/CobhamMusic/Sources/L10n.swift` and Desktop `locales/{en-US,vi-VN,zh-CN,zh-TW}/settings-extra.ftl` for every new preset, acoustic space, echo control, anti-clipping toggle, and live DSP status badge.

## File Map

- Rust Core & FFI: `crates/cobham-core/Cargo.toml`, `crates/cobham-core/src/lib.rs`, `crates/cobham-core/src/eq.rs`, `crates/cobham-core/src/hls_audio.rs`, `crates/cobham-ios-ffi/src/lib.rs`, `ios/CobhamMusic/Bridge/cobham_ffi.h`.
- Native iOS: `ios/CobhamMusic/Sources/{Models.swift,CoreBridge.swift,ProAudioController.swift,AudioPlayerManager.swift,AudioEffectsSheets.swift,NowPlayingSheet.swift,L10n.swift}`.
- Desktop & Locales: `src/audio/eq.rs`, `src/audio/reverb.rs`, `src/ui/pages.rs`, `locales/{en-US,vi-VN,zh-CN,zh-TW}/settings-extra.ftl`.

## Decisions

- **Rust `symphonia` HLS Decoder over Swift `AudioConverter` C-trampolines**: Decoding YouTube HLS packed-audio and MPEG-TS ADTS streams in `cobham-core` reuses the proven desktop `symphonia` + `mpeg2ts-reader` stack, avoids MDCT reset clicks across segments, enables comprehensive local `cargo test` coverage on Linux, and keeps Swift playback code minimal and memory-safe.
- **Apple Native `AVAudioUnitReverb` + `AVAudioUnitDelay` + `AVAudioUnitEQ(10)`**: Using Apple's hardware-optimized `AVAudioEngine` units delivers authentic room/hall/cathedral/plate acoustics and karaoke echo with zero third-party Swift dependencies and low battery consumption on iOS 16+.
