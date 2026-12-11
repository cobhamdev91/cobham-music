# Native v0.2.0 Upgrade Implementation Plan

## Core Rust Library Changes

- `src/queue.rs`: Implement Fisher-Yates shuffle deck, shuffle-aware `peek_next_index()` and `upcoming()`, `move_item(from, to)`, and unit tests covering no-repeat shuffle cycling, `insert_next` under shuffle, and item reordering.
- `src/session.rs` & `src/lib.rs`: Add `SessionSnapshot` atomic save/load under `COBHAM_DATA_DIR` / OS data dir with round-trip tests.
- `src/api/parse.rs` & `src/api/mod.rs`: Add continuation token extraction for `browse()`, `search_suggestions()`, `library_albums()`, `library_artists()`, and `history()`, with parser unit tests.
- `src/stream.rs` & `src/innertube_stream.rs`: Fix cross-platform `which()`, parse `loudnessDb` and compute `normalization_gain()`, add `resolve_ios_stream_with_cookie()` with anonymous fallback, and propagate `loudness_db` through `Track`.
- `src/lyrics.rs`: Add local disk cache (`load_cached` / `save_cached`) and `active_index_with_offset(pos, offset_ms)` with tests.
- `src/downloads.rs`: Cache index lookups in memory so `load_track()` avoids redundant full-directory rescans.

## Desktop Native Upgrades

- `src/auth.rs`: Add Windows and macOS browser profile detection alongside Linux paths.
- `src/config.rs`: Persist `normalize_volume: bool`, `playback_speed: f32`, and `lyric_offsets: HashMap<String, i32>`.
- `src/audio.rs` & `src/player.rs`: Add playback speed (`set_speed`), loudness gain normalization, sleep timer (`SleepTimerMode`), queue reordering (`move_item`), and session snapshot/restore helpers.
- `src/i18n/mod.rs`: Add bilingual EN/VI strings for sleep timer, playback speed, volume normalization, lyrics timing offset, search suggestions, and queue reorder tooltips.
- `src/ui/`: Wire new controls in `theme.rs` (macOS fonts), `pages/settings.rs`, `pages/queue.rs`, `pages/now_playing_full.rs`, `panels/now_playing.rs`, `panels/player_bar.rs`, `panels/top_bar.rs`, and `mod.rs`.

## Shared iOS FFI Bridge

- `crates/cobham-ios-ffi/Cargo.toml`: Sync version to `0.2.0`.
- `crates/cobham-ios-ffi/src/lib.rs` & `ios/CobhamMusic/Bridge/cobham_ffi.h`:
  - Introduce pooled `LazyLock<reqwest::blocking::Client>` reused across calls.
  - Export `cobham_resolve_stream_v2`, `cobham_search_suggestions`, `cobham_liked_songs`, `cobham_library_playlists`, `cobham_library_albums`, `cobham_history`, `cobham_account`, and `cobham_set_like`.
  - Add FFI unit tests for validation and error envelopes.

## Native iOS SwiftUI Client

- `ios/project.yml`: Add `WebKit.framework` and `AVKit.framework` dependencies and bump version to `0.2.0`.
- `ios/CobhamMusic/Sources/KeychainStore.swift`: Keychain wrapper + automatic `UserDefaults` cookie migration.
- `ios/CobhamMusic/Sources/GoogleSignInSheet.swift`: Native `WKWebView` YouTube Music sign-in flow extracting session cookies automatically.
- `ios/CobhamMusic/Sources/LibraryView.swift`: Dedicated Library tab (Account, Sign-in CTA, Liked Songs, Playlists, Saved Albums, History).
- `ios/CobhamMusic/Sources/Models.swift`, `CoreBridge.swift`, `L10n.swift`: Add models, FFI wrappers, and bilingual EN/VI copy for all new features.
- `ios/CobhamMusic/Sources/AudioPlayerManager.swift`: Add interruption & route-change observers, Fisher-Yates shuffle deck, next-track stream prefetch cache, session persistence, Like/Unlike sync, Sleep Timer, Playback Speed, Loudness Normalization, and per-track Lyrics Offset.
- `ios/CobhamMusic/Sources/ContentView.swift`, `NowPlayingSheet.swift`, `SearchView.swift`, `BrowsePageView.swift`, `SettingsView.swift`: Integrate 5-tab navigation, AirPlay `AVRoutePickerView`, Like button, Sleep Timer/Speed menu, Lyrics offset controls, queue `.onMove`, search suggestions + history, and batch offline downloads.

## Build, Verification, and IPA Delivery

- Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `cargo fmt --check`, and `cargo build --release`.
- Update `.github/workflows/build-ios.yml` regex version stamping, commit cleanly, push to `main`, monitor `Build iOS IPA` GitHub Actions workflow until green, and download + verify `CobhamMusic-iOS.ipa` locally for Impactor/SideStore installation.
