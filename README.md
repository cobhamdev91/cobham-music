# Cobham Music

A lightweight native YouTube Music client written in Rust. The UI is drawn
with [egui](https://github.com/emilk/egui): no embedded browser, so it starts
fast and stays light. Inspired by
[ytm-rs](https://github.com/cobhamdev91/ytm-rs), but written from scratch.

## Features

- Search songs, videos, albums, artists and playlists
- Open albums, artist pages and playlists; "Play all"
- Queue: play next, add to queue, jump, remove, clear
- Autoplay: when the queue runs out, YouTube's "Up next" radio is appended
- The next song is prefetched, so skipping is instant
- Play/pause, previous/next, seek bar, volume (saved between runs)
- Optional sign-in with your browser cookie → Liked songs
- Keyboard: `Space` play/pause · `←/→` seek 5 s · `Shift+←/→` previous/next · `Ctrl+F` search

## How it works

```
egui UI ──► api      InnerTube JSON API (search, browse, next)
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
cargo test        # API parsing and queue rules
```

## Signing in

Settings → paste the `Cookie` request header from a signed-in
music.youtube.com tab (DevTools › Network). It is saved to
`~/.config/cobham-music/config.json`, readable only by you.

## Project layout

| Path | Role |
| --- | --- |
| `src/api/` | InnerTube client and JSON parsing |
| `src/queue.rs` | Queue rules (pure, unit-tested) |
| `src/player.rs` | Playback controller: queue, prefetch, autoplay |
| `src/stream.rs` | yt-dlp + download |
| `src/audio.rs` | Audio output thread |
| `src/ui/` | Window, pages, widgets, theme |

The earlier Go/Gio prototype is kept at the `go-prototype` tag.
