# Cobham Music Native Streaming DSP and Acoustic Spaces Implementation Plan

## Phase 1: Shared Rust Core DSP Catalog and HLS Streaming Decoder

- Update `crates/cobham-core/Cargo.toml` to depend on `symphonia` (`default-features = false`, `features = ["aac"]`) and `mpeg2ts-reader` (matching workspace `Cargo.lock`).
- Upgrade `crates/cobham-core/src/eq.rs` to 10 octave-spaced bands (`31.25..16000` Hz), 18 curated EQ presets (music genres, studio/karaoke, AutoEQ headphone targets), and 10 acoustic space presets (`off`, `studio`, `room`, `lounge`, `plate`, `hall`, `grand_hall`, `cathedral`, `arena`, `karaoke`) serialized in `EqPresetsPayload` with full unit tests.
- Create `crates/cobham-core/src/hls_audio.rs` implementing:
  - HLS media playlist parsing (`#EXTINF`, relative/absolute URLs, duration, seek segment binary search).
  - ID3 header stripping, ADTS frame parsing, and MPEG-TS ADTS audio demuxing.
  - Persistent `symphonia::default::codecs::AacDecoder` streaming reader with exact seek, cancellation flag, and unit tests (including real ADTS/MPEG-TS test vector validation).
- Export `cobham_audio_stream_open`, `cobham_audio_stream_read`, `cobham_audio_stream_seek`, and `cobham_audio_stream_close` in `crates/cobham-ios-ffi/src/lib.rs` and declare them in `ios/CobhamMusic/Bridge/cobham_ffi.h`, with FFI lifecycle tests.

## Phase 2: Native iOS Streaming `ProAudioController` and `AudioPlayerManager`

- Update `ios/CobhamMusic/Sources/Models.swift` and `CoreBridge.swift` with 10-band `EqConfig` (including graceful migration from saved 6-band configs), `AcousticSpaceConfig` (`spaceId`, `reverbMix`, `echoMix`, `preventClipping`), `SpacePresetInfo`, and Swift wrappers for `cobham_audio_stream_*`.
- Upgrade `ios/CobhamMusic/Sources/ProAudioController.swift` to the 5-node `AVAudioEngine` DSP chain (`playerNode -> timePitch -> eqNode(10) -> reverbNode -> delayNode -> mainMixerNode`), adding:
  - Live streaming PCM pump (`loadStream(hlsURL:userAgent:startAt:...)`) with 4-buffer lookahead, exact streaming seek, end-of-stream callback, and clean cancellation.
  - Real-time `applyDSP` updating 10 EQ bands, anti-clipping `globalGain`, `AVAudioUnitReverb` preset + wet/dry mix, and `AVAudioUnitDelay` echo parameters without restarting playback.
- Wire `ios/CobhamMusic/Sources/AudioPlayerManager.swift` so:
  - `hasActiveDsp` includes EQ, Acoustic Space/Reverb, Echo, and Pitch Transpose.
  - Streamed tracks start directly on `ProAudioController.loadStream(...)` whenever DSP is active, and toggling EQ/Space ON mid-track promotes live playback from `AVPlayer` to `ProAudioController` at the current timestamp while preserving the single-active-engine invariant.

## Phase 3: Native iOS Effects UI, Desktop Parity, and Four-Locale i18n

- Redesign `EqualizerAndToneSheet` in `ios/CobhamMusic/Sources/AudioEffectsSheets.swift` with:
  - Active DSP engine status pill (`Pro DSP · Streaming` / `Pro DSP · Offline` / `Video mode`).
  - Acoustic Spaces grid (Phòng thu, Phòng kín, Phòng trà, Vang đĩa, Hội trường, Đại sảnh, Nhà thờ, Sân vận động, Karaoke) with live Reverb & Echo sliders.
  - 10-band Equalizer with live frequency response curve preview, categorized preset chips (Genre / Studio / AutoEQ), anti-clipping toggle, and 10 precision sliders.
  - Pitch Transpose & Speed controls.
- Update `NowPlayingSheet.swift` active-utility indicator to reflect active Acoustic Space / Echo alongside EQ and Pitch.
- Expand Desktop `src/audio/reverb.rs` (`RoomSize`: Studio, Room, Lounge, Plate, Hall, BigHall, Cathedral, Arena), `src/audio/eq.rs` (new presets matching `cobham-core`), `src/ui/pages.rs`, and `locales/{en-US,vi-VN,zh-CN,zh-TW}/settings-extra.ftl` + `ios/CobhamMusic/Sources/L10n.swift`.

## Phase 4: Verification and CI Validation

- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` inside `.worktrees/feat-native-dsp-eq`.
- Push `feat/native-dsp-eq` and open a Pull Request to verify `Build iOS IPA` (`aarch64-apple-ios` staticlib + XcodeGen + `xcodebuild` + `Info.plist` checks) passes completely green on macOS CI.
