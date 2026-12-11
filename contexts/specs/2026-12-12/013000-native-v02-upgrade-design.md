# Native Core, Desktop, and iOS v0.2.0 Upgrade Design

## Goals and Scope

Upgrade Cobham Music from the v0.1.0 MVP to v0.2.0 across its shared Rust core, native egui desktop client, and native SwiftUI iOS client, closing the highest-ROI engineering and product gaps identified against `ytm-rs` while strengthening Cobham Music's cross-platform iOS + Cobham Hub architecture.

## Shared Rust Core Architecture

- **Fisher-Yates Shuffle Deck (`src/queue.rs`)**: Replace stateless random selection with a deterministic pre-shuffled play order (`order: Vec<usize>`, `order_pos: usize`) regenerated when shuffle activates or queue membership changes. This guarantees zero repeats per cycle, makes `peek_next_index()` and `upcoming()` accurate during shuffle (enabling prefetching), preserves `insert_next()` semantics, and adds `move_item(from, to)` for queue reordering.
- **Session Persistence (`src/session.rs`)**: Atomically persist and restore `{ items, current_index, position_secs, context_title }` in `session.json` inside `COBHAM_DATA_DIR` or the OS local data directory so desktop restarts resume the queue paused at the last timestamp.
- **InnerTube API Parity (`src/api/mod.rs`, `src/api/parse.rs`)**:
  - Follow InnerTube `nextContinuationData` tokens in `browse()` (bounded to prevent runaway pagination) so playlists and Liked Songs exceeding 100 tracks load completely.
  - Add `search_suggestions(query)` (`music/get_search_suggestions`), `library_albums()` (`FEmusic_liked_albums`), `library_artists()` (`FEmusic_library_corpus_track_artists`), and `history()` (`FEmusic_history`).
- **Stream Resolution, Loudness Normalization, and Cross-Platform Lookup (`src/stream.rs`, `src/innertube_stream.rs`)**:
  - Replace Unix-only `:` PATH splitting in `which()` with `std::env::split_paths` and Windows executable suffix probing.
  - Extract `playerConfig.audioConfig.loudnessDb` from InnerTube `player` responses and compute a safe normalization gain targeting `-14.0 dB` (clamped to `-12 dB .. +6 dB`).
  - Support optional cookie-authenticated InnerTube stream resolution (`resolve_ios_stream_with_cookie`) with automatic anonymous fallback if YouTube rejects authenticated requests on the `VISIONOS` client profile.
- **Lyrics Disk Cache and Timing Offset (`src/lyrics.rs`)**:
  - Cache fetched `LyricsData` on disk keyed by validated `video_id` so replays and offline listening display synced lyrics with zero network latency.
  - Support per-track millisecond timing offset (`offset_ms`) in `active_index_with_offset(pos, offset_ms)`.
- **Offline Store In-Memory Index (`src/downloads.rs`)**:
  - Avoid re-parsing `index.json` and statting every `.m4a` file during `load_track()` by maintaining a lightweight synchronized index lookup.

## Desktop Native Audio and UI Architecture

- **Gapless Preload, Speed, and Loudness (`src/audio.rs`, `src/player.rs`, `src/config.rs`)**:
  - Extend `AudioOutput` with `set_speed(f32)` and loudness-adjusted playback gain while keeping `EqSource` soft-limiting active.
  - Support Sleep Timer countdown (`Off`, `15m`, `30m`, `45m`, `60m`, `EndOfTrack`) and session restore on startup.
- **Cross-Platform Browser Detection (`src/auth.rs`)**:
  - Detect installed browsers (Firefox, Chrome, Brave, Edge, Vivaldi, Chromium, Cốc Cốc) across Linux, macOS (`~/Library/Application Support`), and Windows (`%LOCALAPPDATA%` / `%APPDATA%`).
- **Desktop Typography and Controls (`src/ui/`)**:
  - Add macOS SemiBold/Bold/CJK font fallbacks in `src/ui/theme.rs`.
  - Add live search suggestions dropdown, queue move up/down controls, playback speed & sleep timer popovers, volume normalization toggle in Settings, and per-track lyric timing offset controls (`-0.2s` / `Reset` / `+0.2s`).

## Shared iOS FFI Bridge

- **Pooled HTTP Client (`crates/cobham-ios-ffi/src/lib.rs`)**: Share a `LazyLock<reqwest::blocking::Client>` across FFI calls to preserve TLS sessions and HTTP/2 connection pooling on mobile networks.
- **Expanded C-ABI Surface (`ios/CobhamMusic/Bridge/cobham_ffi.h`)**:
  - Retain existing symbols for backward compatibility.
  - Add `cobham_resolve_stream_v2`, `cobham_search_suggestions`, `cobham_liked_songs`, `cobham_library_playlists`, `cobham_library_albums`, `cobham_history`, `cobham_account`, and `cobham_set_like`.

## Native iOS SwiftUI Client

- **Keychain Cookie Vault (`KeychainStore.swift`)**: Store the YouTube Music cookie in iOS Keychain (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`) and automatically migrate any legacy `UserDefaults` cookie on launch.
- **Embedded Google Sign-In (`GoogleSignInSheet.swift`)**: Present a native `WKWebView` sheet pointed at `https://music.youtube.com`, inspect `WKHTTPCookieStore` for `SAPISID` / `__Secure-3PAPISID`, save to Keychain, and refresh account/library state automatically.
- **Library Tab (`LibraryView.swift`)**: Add a dedicated 5th tab (`Home`, `Search`, `Library`, `Downloads`, `Settings`) providing Account status, Liked Songs, Your Playlists, Saved Albums, and Listening History.
- **Playback Reliability and Controls (`AudioPlayerManager.swift`, `NowPlayingSheet.swift`)**:
  - Handle `AVAudioSession.interruptionNotification` and `routeChangeNotification` (auto-pause on headphone disconnect, resume after transient interruption when appropriate).
  - Prefetch next track's `ResolvedStream` into a short-lived cache (15 min TTL) using a Fisher-Yates shuffle deck so track transitions stay fast even with the screen locked.
  - Add Session Resume, optimistic Like/Unlike sync, Sleep Timer, Playback Speed, Loudness Normalization, per-track Lyrics Offset, AirPlay `AVRoutePickerView`, Queue drag-to-reorder (`.onMove`), Search autocomplete + history, and batch playlist/album offline download.

## Packaging and Release Decisions

- Bump workspace and iOS bundle version from `0.1.0` to `0.2.0` across `Cargo.toml`, `crates/cobham-ios-ffi/Cargo.toml`, `cobham-app.json`, and `ios/project.yml`.
- Harden `.github/workflows/build-ios.yml` to replace version strings via regex rather than literal `"0.1.0"` substitution, and produce an unsigned `CobhamMusic-iOS.ipa` compatible with Impactor, Sideloadly, AltStore, and SideStore.
