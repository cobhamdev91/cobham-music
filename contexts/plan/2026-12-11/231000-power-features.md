# Power Features Plan: EQ, MPRIS Media Keys, Audio Quality & Offline Downloads, Mini Player

## Goal

Add the four high-impact desktop features inspired by `ytm-rs` (written from scratch for Cobham Music):

1. **6-band real-time parametric Equalizer** with presets and live frequency response preview.
2. **System media keys & MPRIS2** integration (KDE Plasma / GNOME media widget, lock-screen controls, hardware Play/Pause/Next/Prev keys).
3. **Audio quality selector & offline downloads** (High / Medium / Low AAC quality + local offline library that plays instantly without network).
4. **Compact Mini Player mode** (`AlwaysOnTop`, dual-tone cover backdrop, live lyric line, controls, one-click restore).

## Architecture

- `src/eq.rs`: `EqSettings` (`enabled`, `preset`, `bands: [f32; 6]`), `EqPreset`, RBJ biquad filter bank, `EqSource<S>` wrapping `AacSource` with atomic generation-based live updates and soft limiter, plus unit tests.
- `src/downloads.rs`: `DownloadStore` managing `~/.local/share/cobham-music/downloads/` (`index.json` + `<video_id>.m4a` with `is_valid_video_id` path-traversal guard), disk usage stats, plus unit tests.
- `src/stream.rs`: `AudioQuality` (`High`, `Medium`, `Low`) mapped to `yt-dlp` AAC format expressions; `StreamLoader` checks `DownloadStore` first before calling `yt-dlp`.
- `src/mpris.rs`: `MediaController` powered by `souvlaki` exposing `poll() -> Vec<MediaCommand>` and diffed `sync(&MediaSnapshot)` with graceful no-op fallback if D-Bus is unavailable.
- `src/audio.rs`: add `set_eq(&self, eq: EqSettings)` to `AudioOutput` + `Audio`, wiring shared `EqHandle` into `EqSource::new(AacSource::new(bytes)?, eq_handle)`.
- `src/config.rs`: persist `audio_quality: AudioQuality` and `eq: EqSettings`.
- `src/i18n/mod.rs`: full EN + VI copy for EQ presets/controls, Audio Quality, Offline Downloads, Mini Player.
- UI modules:
  - `src/ui/panels/eq_modal.rs`: sleek Equalizer modal/popover with master toggle, preset chips, frequency-response graph, 6 vertical dB sliders, Reset.
  - `src/ui/pages/downloads.rs`: offline library page (`Nav::Downloads`) with track count, disk usage, Play all, individual play/delete.
  - `src/ui/pages/mini_player.rs`: compact floating player (`360x156`, always-on-top, cover ambient backdrop, live lyric preview, controls, top seek strip).
  - `src/ui/pages/settings.rs`: Audio quality selector + button to open Equalizer.
  - `src/ui/panels/player_bar.rs`, `now_playing.rs`, `now_playing_full.rs`, `sidebar.rs`, `src/ui/mod.rs`: wire EQ button, Download/Saved toggle, Mini Player toggle (`Ctrl+M`), Downloads nav item, and MPRIS sync.

## Verification

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test` (existing 27 tests + new EQ DSP, AudioQuality, and DownloadStore unit tests)
- `cargo build --release`
- Live screenshot verification of EQ modal, Downloads / Settings, and Mini Player mode (`--mini`)
