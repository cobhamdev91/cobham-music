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
- `src/stream.rs`: validated `yt-dlp` resolver and ranged audio downloader.
- `src/decode.rs`: `symphonia` AAC/DASH decoder implementing `rodio::Source`.
- `src/audio.rs`: `AudioOutput` trait and `rodio` audio thread.
- `src/config.rs`: `~/.config/cobham-music/config.json` (mode 0600), storing cookie, volume, playback modes, language, and right-panel state.
- `src/ui/`: `theme.rs` (SSOT for colors, Noto Sans Regular/SemiBold/Bold fonts, metrics), `ambient.rs` (dual-tone `AmbientPalette` extraction and GPU backdrops for both browse and immersive Now Playing views), `input_filter.rs` (`ImeDedup` for Wayland), `widgets.rs` (presentational components: top seek bar with shimmer & hover timestamp tooltip, slim volume slider, equalizer bars, shadowed covers, overlaid artist banner, shared click-to-seek synced lyrics view, Quick Picks cells, borderless media cards), `pages/` (`feed`, `search`, `queue`, `settings`, `now_playing_full`), `panels/` (`top_bar`, `sidebar`, `player_bar`, `now_playing`, `sign_in_modal`), `mod.rs` (`App` coordinator).

## Decisions

- `ImeDedup` in `raw_input_hook` drops redundant `Ime(Enabled)`/`Ime(Disabled)` events that caused ~180 fps idle redraws on KDE Wayland.
- `Player` depends on narrow capability traits (`AudioOutput`, `TrackLoader`, `RadioSource`) so queue progression, prefetching and error paths are unit-tested without audio hardware or network calls.
- Right panel ("Now playing", "Up next", "Lyrics") auto-hides when idle or below 1080 px window width without overwriting the saved preference.
- Synced lyrics come from LRCLIB (matched by title, artist and closest duration, with noisy `(Official MV)`/`(feat. ...)` tags stripped) and fall back seamlessly to YouTube Music plain lyrics when unavailable.
