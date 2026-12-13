# Cobham Music v0.5.0 Native iOS Feature Parity Design

## Goal

Bring the native SwiftUI iOS client (`CobhamMusic`) and shared Rust core (`cobham-core`, `cobham-ios-ffi`) to feature parity with the desktop client across YouTube Music library/account interactions, real-time audio processing, Music Video playback with Picture-in-Picture, smart offline downloads, SponsorBlock segment skipping, and four-language localization.

## Shared Core and FFI Architecture

All YouTube Music API logic, SponsorBlock lookups, equalizer definitions, and stream selection live in pure Rust inside `crates/cobham-core` and are exposed over C ABI in `crates/cobham-ios-ffi` returning UTF-8 JSON envelopes (`{"ok": ...}` or `{"error": ...}`):

- **Locale and Region Support (`crates/cobham-core/src/api/mod.rs`)**:
  - Support four display/data locales (`en`, `vi`, `zh-CN`, `zh-TW`) and optional content country (`gl` such as `US`, `VN`, `JP`, `KR`, `GB`, `TW`, `CN`, `SG`) in InnerTube `context.client`.
  - Keep existing FFI entrypoints (`cobham_home`, `cobham_explore`, etc.) backward compatible and add `cobham_home_v2` / `cobham_explore_v2` with explicit `gl` region parameters.
- **Discovery and Library Mutations (`crates/cobham-core/src/api/mod.rs`, `parse.rs`)**:
  - Read endpoints: `moods`, `mood_category`, `library_artists`, `library_podcasts`, `uploads`.
  - Write endpoints: `create_playlist`, `edit_playlist_meta`, `delete_playlist`, `add_to_playlist`, `remove_from_playlist`, `playlists_with_video`, `set_subscribed`, `save_collection` (resolving an album's `OLAK...` playlist ID when an `MPRE...` album ID is provided).
  - Additive fields (`#[serde(default)]`): `Item.set_video_id` for playlist entry deletion, `Page.save_id` for saving albums/playlists, and `ArtistPage.subscribed` for artist subscription status.
- **SponsorBlock Privacy Lookup (`crates/cobham-core/src/sponsorblock.rs`)**:
  - Hash `video_id` with SHA-256 and send only the first four hex digits to `https://sponsor.ajay.app/api/skipSegments/{prefix}`, filtering `music_offtopic`, `sponsor`, `selfpromo`, and `interaction` `skip` segments.
- **Audio + Video Stream Discovery (`crates/cobham-core/src/innertube_stream.rs`)**:
  - Preserve the master HLS playlist as `video_hls_url: Option<String>` when `#EXT-X-STREAM-INF:` indicates video variants alongside audio-only `hls_url`.
- **Equalizer Presets (`crates/cobham-core/src/eq.rs`)**:
  - Export `cobham_eq_presets` so iOS uses the exact desktop 6-band frequencies (`[60, 230, 910, 3600, 7500, 14000]` Hz) and preset curves (`Flat`, `BassBoost`, `Vocal`, `Electronic`, `Rock`, `Pop`, `Acoustic`, `LateNight`).

## Native iOS Audio Engine and Playback

`AudioPlayerManager` delegates playback through two coordinated native pipelines in `ios/CobhamMusic/Sources/`:

- **Standard Remote Stream Path (`AVQueuePlayer` / `AVPlayer`)**:
  - Instant startup on HLS `.m3u8` streams when EQ is off and pitch transpose is `0` semitones, with automatic pre-queuing of the next track (`prefetchNext`) for seamless transitions.
- **Pro DSP Path (`ProAudioController` via `AVAudioEngine`)**:
  - Pipeline: `AVAudioPlayerNode -> AVAudioUnitTimePitch -> AVAudioUnitEQ(6 bands) -> mainMixerNode`.
  - Activates automatically for downloaded offline `.m4a` tracks and for streamed tracks cached locally via buffered chunk download whenever **Equalizer** (`enabled`) or **Transpose** (`-12..+12` semitones) is active.
  - Exposes real-time EQ band gain adjustments, preset switching, independent playback rate (`0.5x..2.0x`), pitch shifting (`pitch = semitones * 100`), and sample-accurate elapsed seek/position updates without interrupting playback.
- **SponsorBlock Auto-Skip & Video MV with Picture-in-Picture**:
  - Fetch SponsorBlock segments concurrently with `trackDetails`; when enabled and playback crosses a matching segment, seek cleanly past `segment.end` and show a brief status pill.
  - When `videoHlsUrl` is present, `NowPlayingSheet` offers a Video toggle rendering an `AVPlayerViewController` wrapper with native iOS Picture-in-Picture (`allowsPictureInPicturePlayback = true`, `canStartPictureInPictureAutomaticallyFromInline = true`).

## Smart Downloads, Library UI, and Localization

- **High-Throughput Chunked Offline Downloads**:
  - Replace byte-by-byte stream iteration in `AudioPlayerManager` with buffered `URLSession` download tasks (`download(for:)`) and parallel `TaskGroup` execution (up to 4 concurrent tracks).
  - Organize downloads in `DownloadsView` with folder grouping (`folderId`, `folderName` by Album/Playlist), instant search filtering, batch deletion, and a **Keep Downloaded** list that auto-syncs missing tracks when a kept collection opens or refreshes.
- **UI Localization and Dynamic Theme**:
  - Expand `AppLanguage` in `L10n.swift` to `Auto`, `English`, `Tiếng Việt`, `简体中文`, and `繁體中文`, plus searchable **Content Country** (`gl`) and **Song Info Language** pickers in `SettingsView`.
  - Make `AppTheme` reactive to user-selected **Accent Theme** presets and **Lyrics Look** options (font size scale, center/left alignment, translation & romanization toggles).

## File Map

- Core & FFI: `crates/cobham-core/Cargo.toml`, `crates/cobham-core/src/lib.rs`, `crates/cobham-core/src/eq.rs`, `crates/cobham-core/src/sponsorblock.rs`, `crates/cobham-core/src/innertube_stream.rs`, `crates/cobham-core/src/api/{mod.rs,parse.rs}`, `crates/cobham-ios-ffi/src/lib.rs`, `ios/CobhamMusic/Bridge/cobham_ffi.h`.
- Native iOS: `ios/CobhamMusic/Sources/{Models.swift,L10n.swift,Theme.swift,CoreBridge.swift,ProAudioController.swift,AudioPlayerManager.swift,HomeView.swift,LibraryView.swift,BrowsePageView.swift,DownloadsView.swift,NowPlayingSheet.swift,SettingsView.swift,AudioEffectsSheets.swift,VideoPlayerView.swift,SearchView.swift}`.
- CI & Release: `.github/workflows/build-ios.yml`, `contexts/release/2026-12-13/<HHMMSS>-v0.5.0.md`, `Cargo.toml`, `cobham-app.json`.

## Decisions

- **Pure `AVAudioEngine` DSP over `MTAudioProcessingTap`**: Using `AVAudioPlayerNode -> AVAudioUnitTimePitch -> AVAudioUnitEQ` on offline `.m4a` and auto-cached `.m4a` files avoids fragile C pointer lifetime bugs in Swift 5.9 while supporting both 6-band parametric EQ and independent semitone transposition on iOS 16+.
- **PR Xcode CI Verification**: Running `build-ios` on `pull_request` events (with `.ipa` publishing gated to `main` pushes and `v*` tags) ensures SwiftUI compilation and `xcodegen`/`xcodebuild` pass before merging to `main`.
