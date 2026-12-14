# Cobham Music Native Android Client (.apk) Design

## Goal

Build a native Android YouTube Music client (`android/`, packaged as an installable signed `CobhamMusic-Android.apk`) that reuses 100% of the pure-Rust `crates/cobham-core` engine over JNI (`crates/cobham-android-jni`) and delivers feature parity with Cobham Music mobile across YouTube Music browsing, search, Google sign-in, background playback with MediaSession, offline `.m4a` downloads, synced/translated lyrics, SponsorBlock auto-skipping, Music Video playback, 10-band real-time Equalizer, and 10 Acoustic Space environments (Studio, Cozy Room, Lounge, Plate, Concert Hall, Grand Hall, Cathedral, Live Stadium, Karaoke Stage).

## Rust JNI Bridge (`crates/cobham-android-jni`)

- Exposes `crates/cobham-core` to Kotlin (`com.cobham.music.core.NativeCore`) via `jni = "0.21"`, compiled as `libcobham_android_jni.so` (`cdylib` + `rlib`) for `arm64-v8a` and `armeabi-v7a` using `cargo-ndk`.
- Returns UTF-8 JSON envelopes (`{"ok": ...}` or `{"error": "..."}`) identical to `crates/cobham-ios-ffi` so Kotlin data models mirror the shared contract verbatim.
- Pools global `reqwest::blocking::Client` instances (`API_HTTP` and `STREAM_HTTP`) via `LazyLock` for fast HTTP/2 connection reuse.
- Covers Home/Explore/Moods/Search/Suggestions/Browse/Radio, authenticated Library/Playlists CRUD/Likes/Subscriptions/Account, Track Details/Lyrics/Translation/Romanization/Artist/Related, `VISIONOS`/`IOS_PRODUCER` Stream Resolver, SponsorBlock, and the shared 10-band EQ + 10 Acoustic Spaces catalog (`eqPresets`).

## Native Android Playback and Hardware DSP Pipeline

- **Single-Engine Playback (`Media3 ExoPlayer` + `PlaybackService`)**:
  - Uses a single `ExoPlayer` instance hosted inside a Foreground `MediaSessionService` (`FOREGROUND_SERVICE_MEDIA_PLAYBACK`) with lock-screen / Bluetooth / headset controls, audio focus handling (`setAudioAttributes(..., true)`), and automatic pause on headphone unplug (`setHandleAudioBecomingNoisy(true)`).
  - Plays HLS `.m3u8` audio streams, Music Video HLS streams (`PlayerView`), progressive `.m4a` streams, and offline local `.m4a` files seamlessly with native speed (`0.5x..2.0x`) and semitone transposition (`pitch = 2^(semitones/12)` via `PlaybackParameters`).
- **Real-Time Hardware Audio DSP (`AudioDspController`)**:
  - Attaches directly to `exoPlayer.audioSessionId` whenever audio session becomes ready, ensuring 100% immediate audible DSP on online HLS streams, offline files, and videos from millisecond 0.
  - **API 28+ (`DynamicsProcessing`)**: 10-band Post-EQ (`31.25 Hz..16 kHz`, `-12..+12 dB`), automatic anti-clipping `inputGain` + soft Limiter stage, updated live with zero playback interruption.
  - **API 26–27 Fallback (`Equalizer`)**: maps the 10-band curve smoothly onto hardware EQ bands.
  - **Acoustic Spaces (`EnvironmentalReverb` + `PresetReverb` fallback)**: configures decay time, room level, HF decay ratio, reflections level, and density for all 10 spaces (`off`, `studio`, `room`, `lounge`, `plate`, `hall`, `grand_hall`, `cathedral`, `arena`, `karaoke`) scaled continuously by the user's Reverb Depth slider (`0..100%`).

## Native Jetpack Compose UI and Localization

- **Design System**: Material 3 dark Obsidian/Midnight/OLED palette with customizable Accent Themes matching iOS (`Cobham Rose`, `Ocean`, `Emerald`, `Amber`, `Violet`).
- **Navigation Shell**: 5-tab Bottom Bar (`Home`, `Search`, `Library`, `Downloads`, `Settings`), docked `MiniPlayerBar` with live synced lyric preview & transport buttons, and a fullscreen `NowPlayingSheet` (Audio/Video toggle, swipe/button transport, live synced lyrics with tap-to-seek, translation/romanization toggles, lyric offset, Queue sheet, Audio Effects DSP sheet, Sleep Timer, Download, Add to Playlist).
- **Google Sign-In**: In-app `WebView` sheet inspecting `CookieManager` for `SAPISID` / `__Secure-3PAPISID` on `music.youtube.com` and persisting credentials locally in app-private storage.
- **Four-Locale Support (`L10n.kt`)**: `Auto`, `English`, `Tiếng Việt`, `简体中文`, and `繁體中文`.

## CI Build and Distribution (`.github/workflows/build-android.yml`)

- Runs on `ubuntu-24.04` with `Swatinem/rust-cache@v2`, `gradle/actions/setup-gradle@v4`, `cargo-ndk` (`arm64-v8a` + `armeabi-v7a`, `thin` LTO), and `./gradlew assembleRelease`.
- Produces a properly v1+v2 signed, immediately installable `CobhamMusic-Android.apk` (using `ANDROID_KEYSTORE_BASE64` secret when configured, or a deterministic CI signing keystore fallback) plus `.sha256` checksum, uploading workflow artifacts on PRs and publishing to GitHub Releases (`android-latest` or `v*` tag) on `main`/tags.

## File Map

- Rust JNI: `Cargo.toml`, `crates/cobham-android-jni/{Cargo.toml,src/lib.rs}`.
- Android App: `android/{settings.gradle.kts,build.gradle.kts,gradle.properties,gradle/wrapper/*,app/build.gradle.kts,app/src/main/AndroidManifest.xml,app/src/main/res/**}` and Kotlin sources under `android/app/src/main/java/com/cobham/music/{core,player,ui}/`.
- CI: `.github/workflows/build-android.yml`.

## Decisions

- **`ExoPlayer` + `DynamicsProcessing` / `EnvironmentalReverb` over custom `AudioTrack` PCM loop**: Unlike iOS `AVPlayer`, Android `ExoPlayer` exposes `audioSessionId` across HLS `.m3u8`, progressive `.m4a`, offline files, and video streams, allowing hardware-accelerated decoding, native pitch/speed via `PlaybackParameters`, and immediate 10-band EQ + Limiter + Environmental Reverb with minimal battery draw and a strict single-player invariant.
- **Self-Contained Signed APK in CI**: Signing release APKs in CI guarantees every artifact downloaded from PRs or Releases installs directly on Android phones in one tap without requiring `adb` or manual `apksigner`.
