# Cobham Music

A lightweight native YouTube Music client written in Rust. The UI is drawn
with [egui](https://github.com/emilk/egui) and [Phosphor](https://phosphoricons.com/)
vector icons: no embedded browser, so it starts fast and stays light. Inspired by
[ytm-rs](https://github.com/cobhamdev91/ytm-rs), written from scratch.

## Features

- **Home & Explore feeds** loaded automatically on startup (mood filter chips, song mixes, trending, album/playlist carousels)
- **Sign in from browser** (1-click import from Firefox, Cốc Cốc, Brave, Chrome, Chromium, Edge, Vivaldi) or paste a cookie manually → personal mixes, **Your playlists** in the sidebar, account profile, Liked songs, and like/unlike
- Search songs, videos, albums, artists and playlists
- Open albums, artist pages and playlists; "Play all"
- Spotify-style right **Now playing** panel (auto-hides on narrow windows):
  - **Now playing** tab: large cover art, like button, "About the artist" card, "Next in queue" preview, lyrics preview
  - **Up next** tab: interactive queue
  - **Lyrics** tab: full song lyrics
- Queue with shuffle, repeat (off / all / one), play next, add to queue, jump, remove, clear
- Autoplay radio when the queue ends, with next-song prefetching
- Play/pause, previous/next, seek bar, volume (saved between runs)
- Optional sign-in with your browser cookie → Liked songs and like/unlike
- Bilingual UI: English and Vietnamese (`System default`, `English`, `Tiếng Việt` in Settings)
- Keyboard: `Space` play/pause · `←/→` seek 5 s · `Shift+←/→` previous/next · `Ctrl+F` search

## How it works

```
egui UI ──► api      InnerTube JSON API (search, browse, next, lyrics, like)
        ├─► i18n     English / Vietnamese strings + structured error translation
        └─► player   queue + prefetch cache + autoplay
                ├─► stream  yt-dlp → AAC/m4a URL → ranged download into memory
                └─► audio   own thread: rodio + symphonia decode → speakers
```

No ffmpeg needed: YouTube's AAC stream (format 140) is decoded in Rust.

## Requirements

- Rust (stable), `yt-dlp` on `PATH` (works best with a JS runtime: deno or node)
- Linux: ALSA headers (`sudo dnf install alsa-lib-devel` / `sudo apt install libasound2-dev`)

## Build & run

```sh
cargo run --release
cargo test        # unit tests for API parsing, queue, player, i18n, stream validation, input filter
```

## Signing in

Click **Sign in** in the sidebar (or Home banner / Settings) to import your YouTube Music
session in one click from an installed browser, or paste the `Cookie` request header manually.
It is saved to `~/.config/cobham-music/config.json`, readable only by you (`0600`).

## Project layout

| Path | Role |
| --- | --- |
| `src/error.rs` | Structured domain errors |
| `src/i18n/` | Localization (`En` / `Vi`) and error translation |
| `src/api/` | InnerTube client and JSON parsing |
| `src/queue.rs` | Queue rules, repeat modes, deterministic shuffle |
| `src/player.rs` | Playback controller (`AudioOutput`, `TrackLoader`, `RadioSource`) |
| `src/stream.rs` | `yt-dlp` resolver and ranged downloader |
| `src/decode.rs` | `symphonia` AAC/DASH decoder |
| `src/audio.rs` | `AudioOutput` trait and `rodio` thread |
| `src/ui/` | Minimal theme, presentational widgets, pages and panels |

The earlier Go/Gio prototype is kept at the `go-prototype` tag.
