# Cobham Music architecture

## Goal

A lightweight native YouTube Music desktop client written in Rust from scratch (`ytm-rs` is only an inspiration; no code copied). Minimal dark theme with a Spotify-style right Now Playing panel and English/Vietnamese localization.

## Architecture and Stack

- UI: `eframe` / `egui` 0.33 (glow renderer), `egui-phosphor` vector icons, system Noto Sans for Vietnamese glyphs, lazy CJK font loading.
- Metadata: YouTube Music InnerTube JSON API (`WEB_REMIX`) over `reqwest` blocking + `rustls` (search, browse, radio, artist info, plain lyrics fallback, like/unlike), plus LRCLIB (`lrclib.net/api/search`) for time-synced LRC lyrics.
- Audio source: `yt-dlp` resolves format 140 (AAC/m4a) after validating the video ID; ranged HTTP download buffers tracks in memory with 403 retry.
- Decoding and output: `symphonia` (`AacSource` for DASH MP4) + `rodio` on a dedicated audio thread behind the `AudioOutput` trait.
- Localization & Errors: `src/error.rs` defines typed domain errors (`ApiError`, `StreamError`, `AudioError`, `PlayerError`); `src/i18n/` translates all UI copy and errors into English and Vietnamese with compile-time exhaustiveness.

## File Map

- `src/error.rs`: structured domain errors (`ApiError`, `StreamError`, `AudioError`, `PlayerError`, `AuthError`).
- `src/i18n/mod.rs`: SSOT for English/Vietnamese UI text, locale detection and error translation.
- `src/auth.rs`: browser detection and one-click YouTube cookie import via `yt-dlp --cookies-from-browser` into a `0600` private temp file (deleted on drop).
- `src/lyrics.rs`: LRC parser, LRCLIB synced-lyrics client with duration matching, active-line tracking and preview helper.
- `src/api/`: InnerTube client (`mod.rs`: home, explore, search, browse, radio, synced+fallback lyrics, artist, playlists, account, like) and JSON parsers (`parse.rs`).
- `src/queue.rs`: pure queue rules, repeat modes (`Off`, `All`, `One`), deterministic shuffle + history.
- `src/player.rs`: playback controller depending on `AudioOutput`, `TrackLoader`, and `RadioSource` traits.
- `src/stream.rs`: validated `yt-dlp` resolver with selectable `AudioQuality` (`High`, `Medium`, `Low`), ranged downloader, and automatic fallback to `innertube_stream` when `yt-dlp` is absent.
- `src/innertube_stream.rs`: pure-Rust HTTPS YouTube InnerTube `IOS` client player resolver returning direct AAC/MP4 stream URLs without `yt-dlp` (primary stream engine for iOS, fallback on desktop).
- `src/lib.rs`: shared core library (`default-features = false` compiles cleanly with zero desktop/GUI crates).
- `crates/cobham-ios-ffi/`: C-ABI JSON `staticlib` bridging the shared Rust core into SwiftUI (`ios/CobhamMusic/`).
- `cobham-app.json`, `build/appicon.png`, `docs/cobham-hub/`, `.github/workflows/release-hub.yml`: Cobham Hub desktop packaging, `yt-dlp` sidecar declaration, `$COBHAM_DATA_DIR` support, and automated catalog publishing.
- `ios/`, `PRIVACY.md`, `TERMS.md`, `docs/ios/altstore-source.json`, `.github/workflows/build-ios.yml`: SwiftUI iOS client (`AVAudioSession` background playback, `MPNowPlayingInfoCenter`, synced lyrics, offline downloads), Apple Privacy Manifest (`PrivacyInfo.xcprivacy`), and AltStore/SideStore CI packaging.
- `src/downloads.rs`: local offline `.m4a` store + `index.json` manifest with video-ID path-traversal validation; consulted before network streaming.
- `src/decode.rs`: `symphonia` AAC/DASH decoder implementing `rodio::Source`.
- `src/eq.rs`: real-time 6-band RBJ biquad equalizer (`EqSource<S>`) with atomic generation live updates, presets, soft limiter and response-curve evaluator.
- `src/mpris.rs`: pure-Rust `zbus` MPRIS2 D-Bus server (`org.mpris.MediaPlayer2.cobham_music`) for desktop media widgets & hardware media keys on Linux.
- `src/audio.rs`: `AudioOutput` trait and `rodio` audio thread wiring `EqSource<AacSource>`.
- `src/config.rs`: `~/.config/cobham-music/config.json` (mode 0600), storing cookie, volume, playback modes, audio quality, equalizer settings, language, and right-panel state.
- `src/ui/`: `theme.rs`, `ambient.rs`, `input_filter.rs`, `widgets.rs`, `pages/` (`feed`, `search`, `downloads`, `queue`, `settings`, `now_playing_full`, `mini_player`), `panels/` (`top_bar`, `sidebar`, `player_bar`, `now_playing`, `sign_in_modal`, `eq_modal`), `mod.rs` (`App` coordinator).

## Decisions

- `ImeDedup` in `raw_input_hook` drops redundant `Ime(Enabled)`/`Ime(Disabled)` events that caused ~180 fps idle redraws on KDE Wayland.
- `Player` depends on narrow capability traits (`AudioOutput`, `TrackLoader`, `RadioSource`) so queue progression, prefetching and error paths are unit-tested without audio hardware or network calls.
- Right panel ("Now playing", "Up next", "Lyrics") auto-hides when idle or below 1080 px window width without overwriting the saved preference.
- Synced lyrics come from LRCLIB (matched by title, artist and closest duration, with noisy `(Official MV)`/`(feat. ...)` tags stripped) and fall back seamlessly to YouTube Music plain lyrics when unavailable.
