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
- **Immersive Fullscreen / Expanded Now Playing stage**:
  - Click the player bar cover/chevron (or press `F11` for OS fullscreen, `Esc` to exit) for a dual-tone cover-colored backdrop with oversized album art, **Lyrics**, **Up next**, and **About the artist** tabs
- **Time-synced running lyrics** (via LRCLIB with automatic YouTube Music fallback):
  - Auto-scrolls with the active line highlighted + progress bar; click any synced line to seek directly to that moment
- Spotify-style right **Now playing** panel (auto-hides when idle or on narrow windows):
  - **Now playing** tab: shadowed cover art, ambient-tinted live Lyrics preview card, Spotify-style overlaid "About the artist" banner, "Next in queue" preview
  - **Up next** tab: interactive queue with animated equalizer bars on the playing track
  - **Lyrics** tab: full synced/plain lyrics view
- Queue with shuffle, repeat (off / all / one), play next, add to queue, jump, remove, clear
- Autoplay radio when the queue ends, with next-song prefetching
- Upgraded player bar: full-width top seek strip with buffering shimmer and hover timestamp preview, centered controls with active dots, clickable mute/unmute + slim volume slider (saved between runs)
- **Real-time 6-band Parametric Equalizer**:
  - Live biquad DSP (`60 Hz`, `230 Hz`, `910 Hz`, `3.6 kHz`, `7.5 kHz`, `14 kHz`) with presets (`Flat`, `Bass Boost`, `Vocal`, `Electronic`, `Rock`, `Pop`, `Acoustic`, `Late Night`), live frequency-response curve, and instant zero-restart updates
- **Audio Quality & Offline Downloads**:
  - Choose `High`, `Medium`, or `Data saver` AAC stream quality in Settings
  - Save any playing track for offline listening (`~/.local/share/cobham-music/downloads/`) and manage/play it from the **Downloads** library with zero network latency
- **Mini Player mode** (`Ctrl+M` or player bar button):
  - Compact Always-On-Top floating window with dual-tone cover backdrop, live synced lyric line, top seek strip, and transport controls
- **Linux MPRIS2 & system media keys**:
  - Native pure-Rust D-Bus MPRIS2 (`org.mpris.MediaPlayer2.cobham_music`) integration for KDE Plasma / GNOME media widgets, lock-screen controls, and hardware Play/Pause/Next/Prev keys
- Bilingual UI: English and Vietnamese (`System default`, `English`, `Tiếng Việt` in Settings)
- Keyboard: `Space` play/pause · `←/→` seek 5 s · `Shift+←/→` previous/next · `Ctrl+F` search · `F11` fullscreen player · `Ctrl+M` mini player · `Esc` exit / collapse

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
cargo test --workspace   # unit tests for core, desktop, EQ DSP, offline store, and iOS FFI
```

## Cobham Hub (Desktop) & iOS (iPhone)

- **Cobham Hub integration:** [cobham-app.json](cobham-app.json) declares `id: "cobham-music"`, `sidecars: ["yt-dlp"]`, `icon: "build/appicon.png"`, and store metadata under `docs/cobham-hub/`. When launched by Cobham Hub (`cobham-run`), config and offline downloads live cleanly inside `$COBHAM_DATA_DIR`. Release via `.github/workflows/release-hub.yml` (publishes `.tar.zst` bundles to `cobhamdev91/cobham-releases` and dispatches `catalog-update`).
- **iOS (SwiftUI + Rust core):** `crates/cobham-ios-ffi` compiles the shared Rust core (with pure-Rust InnerTube `IOS` stream resolution — no `yt-dlp` needed) as a static library linked by the SwiftUI app in `ios/`. Built automatically as an unsigned `.ipa` via `.github/workflows/build-ios.yml` (`macos-latest`) for AltStore / SideStore installation (`docs/ios/altstore-source.json`, see [docs/ios/INSTALL.md](docs/ios/INSTALL.md)).
- **Privacy & Policy:** [PRIVACY.md](PRIVACY.md), [TERMS.md](TERMS.md), and Apple's iOS 17+ `ios/CobhamMusic/PrivacyInfo.xcprivacy`.

## Signing in

Click **Sign in** in the sidebar (or Home banner / Settings) to import your YouTube Music
session in one click from an installed browser, or paste the `Cookie` request header manually.
It is saved to `~/.config/cobham-music/config.json`, readable only by you (`0600`).

## Project layout

| Path | Role |
| --- | --- |
| `src/error.rs` | Structured domain errors |
| `src/i18n/` | Localization (`En` / `Vi`) and error translation |
| `src/auth.rs` | Browser detection & 1-click cookie import via `yt-dlp` |
| `src/lyrics.rs` | LRC parser & LRCLIB synced-lyrics fetcher |
| `src/api/` | InnerTube client and JSON parsing |
| `src/queue.rs` | Queue rules, repeat modes, deterministic shuffle |
| `src/player.rs` | Playback controller (`AudioOutput`, `TrackLoader`, `RadioSource`) |
| `src/stream.rs` | `yt-dlp` resolver and ranged downloader |
| `src/decode.rs` | `symphonia` AAC/DASH decoder |
| `src/eq.rs` | Real-time 6-band RBJ biquad equalizer DSP |
| `src/downloads.rs` | Local offline track store (`~/.local/share/cobham-music/downloads/`) |
| `src/mpris.rs` | Pure-Rust Linux MPRIS2 D-Bus media controls |
| `src/audio.rs` | `AudioOutput` trait and `rodio` thread |
| `src/ui/` | Minimal theme, presentational widgets, pages and panels |

The earlier Go/Gio prototype is kept at the `go-prototype` tag.
