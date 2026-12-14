# Cobham Music Native Android Client (.apk) Implementation Plan

## Phase 1: Rust JNI Bridge (`crates/cobham-android-jni`)

- Add `crates/cobham-android-jni` to root workspace `Cargo.toml` with `jni = "0.21"`, `cobham-core`, `serde`, and `serde_json`.
- Implement `crates/cobham-android-jni/src/lib.rs` exposing `Java_com_cobham_music_core_NativeCore_*` methods for Home, Explore, Moods, Search, Suggestions, Browse, Radio, Library, Playlists CRUD, Likes, Subscriptions, Save Collection, Account, Track Details, Artist Page, Related, Lyric Translation, Stream Resolution, SponsorBlock, and 10-band EQ + Acoustic Spaces catalog, plus Rust unit tests.
- Verify `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Phase 2: Android Gradle Project, Core Bridge, and Playback/DSP Engine

- Create Gradle build files (`android/settings.gradle.kts`, `android/build.gradle.kts`, `android/gradle.properties`, `android/app/build.gradle.kts`, `android/app/proguard-rules.pro`, `android/app/src/main/AndroidManifest.xml`, app icons & launcher theme resources).
- Implement `NativeCore.kt`, `Models.kt`, `L10n.kt`, and `Theme.kt`.
- Implement `AudioDspController.kt` (Android 9+ `DynamicsProcessing` 10-band EQ + anti-clipping Limiter, API 26-27 `Equalizer` fallback, `EnvironmentalReverb` / `PresetReverb` for 10 Acoustic Spaces), `PlaybackService.kt` (`MediaSessionService`), and `PlayerController.kt` (queue, shuffle deck, repeat, prefetch, SponsorBlock auto-skip, offline downloads, sleep timer, persistence, and Google cookie storage).

## Phase 3: Native Jetpack Compose Material 3 UI

- Implement `MainActivity.kt` and root 5-tab navigation shell with docked `MiniPlayerBar`.
- Implement `HomeScreen.kt` (Home/Explore toggle, mood chips, horizontal cards, track rows, BrowsePage drill-down), `SearchScreen.kt` (filters + autocomplete), `LibraryScreen.kt` (in-app WebView Google Sign-In, Liked Songs, Playlists, Albums, Artists, History), `DownloadsScreen.kt` (offline tracks + progress), `SettingsScreen.kt` (language, region, quality, normalization, SponsorBlock, theme, account, updates).
- Implement `NowPlayingSheet.kt` (Audio/Video `PlayerView` toggle, synced lyrics + translation/romanization + offset, queue, actions) and `AudioEffectsSheet.kt` (live DSP badge, 10 Acoustic Spaces grid + Reverb Depth slider, 10-band EQ curve canvas + 18 categorized presets + Prevent Clipping + 10 sliders, Pitch Transpose & Speed).

## Phase 4: GitHub Actions Android CI & Verification

- Create `.github/workflows/build-android.yml` (`ubuntu-24.04`, `Swatinem/rust-cache@v2`, `gradle/actions/setup-gradle@v4`, `cargo-ndk` for `arm64-v8a` & `armeabi-v7a`, signed `CobhamMusic-Android.apk` + `.sha256`, PR artifact upload + release publish on `main`/tags).
- Push `feat/android-apk`, open Draft PR, watch `build-android.yml` to green, fix any Kotlin/Gradle/NDK issues until 100% green, and download the verified `CobhamMusic-Android.apk` to the workspace for device installation.
