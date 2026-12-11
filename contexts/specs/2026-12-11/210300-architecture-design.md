# Cobham Music architecture

## Goal

A lightweight native YouTube Music desktop client written in Rust from scratch (`ytm-rs` is only an inspiration; no code copied). Minimal dark theme with a Spotify-style right Now Playing panel and English/Vietnamese localization.

## Architecture and Stack

- UI: `eframe` / `egui` 0.33 (glow renderer), `egui-phosphor` vector icons, system Noto Sans for Vietnamese glyphs, lazy CJK font loading.
- Metadata: YouTube Music InnerTube JSON API (`WEB_REMIX`) over `reqwest` blocking + `rustls` (search, browse, radio, artist info, lyrics, like/unlike).
- Audio source: `yt-dlp` resolves format 140 (AAC/m4a) after validating the video ID; ranged HTTP download buffers tracks in memory with 403 retry.
- Decoding and output: `symphonia` (`AacSource` for DASH MP4) + `rodio` on a dedicated audio thread behind the `AudioOutput` trait.
- Localization & Errors: `src/error.rs` defines typed domain errors (`ApiError`, `StreamError`, `AudioError`, `PlayerError`); `src/i18n/` translates all UI copy and errors into English and Vietnamese with compile-time exhaustiveness.

## File Map

- `src/error.rs`: structured domain errors (`ApiError`, `StreamError`, `AudioError`, `PlayerError`, `AuthError`).
- `src/i18n/mod.rs`: SSOT for English/Vietnamese UI text, locale detection and error translation.
- `src/auth.rs`: browser detection and one-click YouTube cookie import via `yt-dlp --cookies-from-browser` into a `0600` private temp file (deleted on drop).
- `src/api/`: InnerTube client (`mod.rs`: home, explore, search, browse, radio, lyrics, artist, playlists, account, like) and JSON parsers (`parse.rs`).
- `src/queue.rs`: pure queue rules, repeat modes (`Off`, `All`, `One`), deterministic shuffle + history.
- `src/player.rs`: playback controller depending on `AudioOutput`, `TrackLoader`, and `RadioSource` traits.
- `src/stream.rs`: validated `yt-dlp` resolver and ranged audio downloader.
- `src/decode.rs`: `symphonia` AAC/DASH decoder implementing `rodio::Source`.
- `src/audio.rs`: `AudioOutput` trait and `rodio` audio thread.
- `src/config.rs`: `~/.config/cobham-music/config.json` (mode 0600), storing cookie, volume, playback modes, language, and right-panel state.
- `src/ui/`: `theme.rs` (SSOT for colors, Noto Sans Regular/SemiBold/Bold fonts, metrics), `ambient.rs` (cover-art color extraction and GPU gradient backdrop), `input_filter.rs` (`ImeDedup` for Wayland), `widgets.rs` (presentational components including custom top seek bar, slim volume slider, Quick Picks cells, borderless media cards), `pages/` (`feed`, `search`, `queue`, `settings`), `panels/` (`top_bar`, `sidebar`, `player_bar`, `now_playing`, `sign_in_modal`), `mod.rs` (`App` coordinator).

## Decisions

- `ImeDedup` in `raw_input_hook` drops redundant `Ime(Enabled)`/`Ime(Disabled)` events that caused ~180 fps idle redraws on KDE Wayland.
- `Player` depends on narrow capability traits (`AudioOutput`, `TrackLoader`, `RadioSource`) so queue progression, prefetching and error paths are unit-tested without audio hardware or network calls.
- Right panel ("Now playing", "Up next", "Lyrics") auto-hides below 1080 px window width without overwriting the saved preference.
