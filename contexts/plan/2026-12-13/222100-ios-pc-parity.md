# Cobham Music v0.5.0 Native iOS Feature Parity Implementation Plan

## Core Discovery, Mutations, SponsorBlock, and Stream Updates

- Update `.gitignore` to ignore `/.worktrees` and add `sha2 = "0.10.9"` to `crates/cobham-core/Cargo.toml`.
- Add `crates/cobham-core/src/sponsorblock.rs` with privacy-preserving 4-hex SHA-256 prefix lookup, segment parsing, duration filtering (`fits`), and unit tests.
- Update `crates/cobham-core/src/eq.rs` to expose serializable `EqPresetInfo` definitions for the 8 selectable presets and `BAND_FREQS`.
- Update `crates/cobham-core/src/innertube_stream.rs` to retain `video_hls_url` on `ResolvedStream` when the master HLS playlist includes `#EXT-X-STREAM-INF:` video variants, plus unit tests.
- Extend `crates/cobham-core/src/api/parse.rs` and `mod.rs` with `gl` country support, 4-locale `hl` handling (`en`, `vi`, `zh-CN`, `zh-TW`), `Item.set_video_id`, `Page.save_id`, `ArtistPage.subscribed`, `MoodGroup` / `Mood` parsing, read APIs (`moods`, `mood_category`, `library_podcasts`, `uploads`), mutation APIs (`create_playlist`, `edit_playlist_meta`, `delete_playlist`, `add_to_playlist`, `remove_from_playlist`, `playlists_with_video`, `set_subscribed`, `save_collection`), and unit tests.

## C-ABI Bridge Extensions

- Export `cobham_home_v2`, `cobham_explore_v2`, `cobham_moods`, `cobham_mood_category`, `cobham_library_artists`, `cobham_library_podcasts`, `cobham_uploads`, `cobham_create_playlist`, `cobham_edit_playlist`, `cobham_delete_playlist`, `cobham_add_to_playlist`, `cobham_remove_from_playlist`, `cobham_playlists_with_video`, `cobham_set_subscribed`, `cobham_save_collection`, `cobham_sponsorblock`, and `cobham_eq_presets` in `crates/cobham-ios-ffi/src/lib.rs` with tests.
- Declare all new exports in `ios/CobhamMusic/Bridge/cobham_ffi.h`.

## Native SwiftUI UI and Audio Engine Upgrade

- Update `Models.swift`, `CoreBridge.swift`, `Theme.swift`, and `L10n.swift` for 4-language UI (`EN`, `VI`, `简体中文`, `繁體中文`), searchable Country/Language settings, reactive accent color presets, Mood groups, EQ/Pitch/SponsorBlock models, Download folders, and Keep Downloaded metadata.
- Create `ProAudioController.swift` (`AVAudioEngine` + `AVAudioPlayerNode` + `AVAudioUnitTimePitch` + `AVAudioUnitEQ`) and integrate EQ, Pitch/Transpose, Gapless/Queue pre-caching, SponsorBlock skip handling, fast `URLSession.download(for:)` + `TaskGroup` 4-way concurrent downloads, folder tagging, and auto-sync for Keep Downloaded collections in `AudioPlayerManager.swift`.
- Create `AudioEffectsSheets.swift` (EQ 6-band sliders + presets, Pitch/Transpose + Speed sheet, Lyrics Look customization, Playlist picker/creator sheet, Moods & Genres browser sheet) and `VideoPlayerView.swift` (`AVPlayerViewController` + Picture-in-Picture).
- Upgrade `HomeView.swift`, `LibraryView.swift`, `BrowsePageView.swift`, `DownloadsView.swift`, `NowPlayingSheet.swift`, `SearchView.swift`, and `SettingsView.swift` to wire all new capabilities cleanly within iOS 16+ Swift 5.9 APIs.

## Pull Request Validation, Release Packaging, and Merge

- Update `.github/workflows/build-ios.yml` to build `.ipa` on `pull_request` (skipping release publishing on PRs).
- Bump workspace + `cobham-app.json` + `installer/cobham-music.iss` to `0.5.0` and author bilingual release notes at `contexts/release/2026-12-13/<HHMMSS>-v0.5.0.md`.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, open PR to `main`, wait for Rust & Xcode iOS CI green, merge PR, clean up worktree, tag `v0.5.0`, and publish the release.
