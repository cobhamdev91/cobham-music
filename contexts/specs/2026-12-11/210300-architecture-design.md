# Cobham Music architecture

## Goal

A native, low-memory YouTube Music desktop client in Rust, written from scratch (ytm-rs is only a reference for ideas, no code copied). License undecided.

## Stack

- UI: egui/eframe (glow renderer), immediate mode, no webview.
- Metadata: YouTube Music InnerTube JSON API (`WEB_REMIX` client) over reqwest blocking + rustls.
- Audio source: yt-dlp resolves the AAC/m4a stream (format 140); the whole file is downloaded into memory with ranged requests.
- Decoding and output: rodio with symphonia (aac + isomp4). No ffmpeg.

## Threading model

- UI thread owns `App` and `Player`; `Player::update()` runs every frame.
- Audio thread owns the rodio output stream (not `Send`) and receives commands over a channel; it publishes a `Status` snapshot tagged with the load id so stale status from a previous song is ignored.
- Short-lived worker threads do API calls and downloads, replying over channels and waking the UI with `request_repaint`.

## File Map

- `src/api/mod.rs`: client, SAPISIDHASH cookie auth, search/browse/radio/liked.
- `src/api/parse.rs`: tree-walk parsing of list rows and page headers.
- `src/queue.rs`: pure queue rules with unit tests.
- `src/player.rs`: queue + 6-song cache + next-song prefetch + autoplay radio.
- `src/stream.rs`: yt-dlp resolve and ranged download.
- `src/audio.rs`: audio thread.
- `src/ui/`: app shell, pages, widgets, theme (lazy CJK font loading).
- `src/config.rs`: `~/.config/cobham-music/config.json`, mode 0600.

## Decisions

- Rust replaces the Go/Gio prototype (tag `go-prototype`) to match ytm-rs's memory profile.
- AAC instead of Opus because symphonia has no Opus decoder; avoids ffmpeg.
- Whole-file download: songs are 2 to 5 MB, seeking becomes instant and simple.
- Noto Sans CJK (~30 MB) is loaded only when results contain CJK text.
