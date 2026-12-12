# Cobham Music

A full-featured native YouTube Music client written in **Rust**, combining the complete [`ytm-rs`](https://github.com/grapedjuice/ytm-rs) desktop engine (rebranded and localized for Cobham) with a decoupled pure-Rust mobile core (`crates/cobham-core`) and SwiftUI **iOS** app (`crates/cobham-ios-ffi` + `ios/`). Licensed under [GPL-3.0-only](LICENSE).

## Highlights

- **Home, Explore, Artist Pages, Related & Library**: personalized feeds, full artist pages, Related recommendations, scoped search, playlists, history, and liked music.
- **Karaoke Lyrics, Translation & Romanization**: word-by-word synced lyrics across multiple providers, automatic translation & romanization, and disk caching.
- **Theme Presets & GPU Shader Backdrops**: curated themes with animated OpenGL / WGPU backgrounds, Always-On-Top Mini Player, System Tray integration, and H.264 music video playback.
- **Audio & Casting**: EQ, audio effects, loudness normalization, **AirPlay 2** & **Chromecast**, song recognition, global media hotkeys, **Discord Rich Presence**, **Last.fm / ListenBrainz**, and **Listen Together (Jam)**.
- **Offline Downloads**: local tracks with embedded metadata, high-resolution artwork, and live download progress tracking.
- **20+ Languages**: built-in Fluent localization (`locales/en-US`, `locales/vi-VN`, and more).

## Workspace Layout

| Path | Role |
| --- | --- |
| `src/`, `assets/`, `locales/`, `vendor/` | Desktop `cobham-music` application (`ytm-rs`-based engine, rebranded for Cobham) |
| `crates/cobham-core/` | Pure-Rust YouTube Music core (`api`, `innertube_stream`, `stream`, `lyrics`, `translate`, `queue`, `downloads`, `i18n`) |
| `crates/cobham-ios-ffi/` | C-ABI static library bridge (`libcobham_ios_ffi.a`) for iOS |
| `ios/` | Native SwiftUI iOS client (`CobhamMusic`) |
| `docs/cobham-hub/`, `cobham-app.json` | Cobham Hub catalog manifest, store descriptions, and screenshots |

## Requirements (Linux Desktop)

On Debian / Ubuntu:

```sh
sudo apt-get install -y pkg-config libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev libdbus-1-dev
```

On Fedora:

```sh
sudo dnf install -y alsa-lib-devel gtk3-devel webkit2gtk4.1-devel libxdo-devel libayatana-appindicator-gtk3-devel dbus-devel perl-FindBin
```

## Build & Verify

```sh
cargo test -p cobham-core -p cobham-ios-ffi   # Core + iOS FFI unit tests (no GUI headers needed)
cargo test --workspace                       # Full workspace tests (requires desktop C dev headers on Linux)
cargo build --release --bin cobham-music     # Desktop release binary
```

## Cobham Hub (Desktop) & iOS (iPhone)

- **Cobham Hub:** [cobham-app.json](cobham-app.json) configures `id: "cobham-music"` and releases multi-platform `.tar.zst` bundles (`linux-amd64`, `windows-amd64`, `darwin-arm64`, `darwin-amd64`) via `.github/workflows/release-hub.yml`.
- **iOS:** Built via `.github/workflows/build-ios.yml` (`macos-latest`) into `CobhamMusic-iOS.ipa` with automatic updates via [altstore-source.json](docs/ios/altstore-source.json).
- **Privacy & Terms:** [PRIVACY.md](PRIVACY.md), [TERMS.md](TERMS.md), and `ios/CobhamMusic/PrivacyInfo.xcprivacy`.
