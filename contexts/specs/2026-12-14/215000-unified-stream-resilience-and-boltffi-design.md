# Unified InnerTube Stream Resilience, PO-Token Architecture & BoltFFI Mobile Bridge Design

## Goal

Unify YouTube InnerTube stream resolution, 403/1 MiB cutoff resilience, and PO-Token (`BgUtils`) support across **Desktop (Rust)**, **iOS (SwiftUI)**, and **Android (Kotlin/Compose)** inside a single authoritative `crates/cobham-core` SSOT layer, while introducing a zero-copy **`boltffi`** mobile bridge (`crates/cobham-mobile-ffi`) and eliminating duplicated FFI/JNI boilerplate across `cobham-ios-ffi` and `cobham-android-jni`.

## Unified InnerTube Stream Resilience (`crates/cobham-core`)

- **Sans-IO Protocol Layer (`crates/cobham-core/src/innertube_protocol.rs`)**:
  - Centralizes canonical InnerTube client profiles (`VISIONOS`, `ANDROID_VR`, `IOS_PRODUCER`, `TVHTML5_SIMPLY_EMBEDDED_PLAYER`, `WEB_REMIX`), JSON player request construction, header generation, `xtags` protobuf original-track detection (`acont=original`), `loudnessDb` extraction, format selection, HLS playlist parsing, and `&pot=` URL attachment.
  - Kept strictly transport-agnostic (no async/blocking HTTP coupling) so Desktop (`tokio` + `reqwest`) and Mobile (`reqwest::blocking`) share one single source of truth with deterministic unit tests.
- **Client Waterfall and Session Circuit Breaker (`ClientHealthTracker`)**:
  - Orders fallback candidates cleanly: `VISIONOS` (HLS preferred on networks experiencing 1 MiB progressive cutoffs) -> `ANDROID_VR` (unciphered Opus/AAC, no PO-Token required) -> `IOS_PRODUCER` (Made for Kids / Apple fallback) -> `TV_EMBEDDED`.
  - Records per-client HTTP 403 / 1 MiB cutoff / transient network failures with bounded cooldown windows (15 minutes for 403/cutoff, 2-strike 5-minute cooldown for transient errors) and instant recovery on success.
  - Always falls back to cooled-down clients as a last resort if every healthy client fails, preventing total playback lockout.
- **Mid-Stream 403 Self-Healing (`crates/cobham-core/src/hls_audio.rs`)**:
  - `HlsAudioStream` supports an optional playlist refresh callback (`open_with_refresh`, up to `MAX_HLS_REFRESHES = 2`) so HTTP 403/410 segment expirations mid-track re-resolve fresh segment URLs and resume seamlessly at the current segment index.

## Cross-Platform PO-Token Architecture (`crates/cobham-core/src/po_token.rs`)

- **Shared PO-Token Store (`PoTokenStore`)**:
  - Thread-safe TTL-bounded cache storing `(po_token, visitor_data, minted_at, ttl)` with strict validation (URL-safe non-empty token, length <= 2048).
  - Supports environment overrides (`COBHAM_PO_TOKEN`, `COBHAM_VISITOR_DATA`) and optional local `bgutil-ytdlp-pot-provider` HTTP endpoint (`COBHAM_POT_PROVIDER_URL`, e.g. `http://127.0.0.1:4416/get_pot`) so both self-hosted providers and native WebView minters plug into the exact same contract.
- **Native WebView `BgUtils` Minter Contract (`assets/pot/pot-bridge.html`)**:
  - Single shared HTML/JS bridge asset loaded on demand by each platform's existing native WebView (`wry` on Desktop, `WKWebView` on iOS, `android.webkit.WebView` on Android) to execute BotGuard attestation inside a genuine browser DOM without bundling Node.js or spawning `yt-dlp`.
  - Posts minted `{ poToken, visitorData, ttlSecs }` back through the platform bridge (`window.ipc.postMessage`, `window.webkit.messageHandlers.cobhamPot`, `window.CobhamPot.onToken`) and closes the hidden WebView immediately after caching.

## Desktop Integration (`src/innertube.rs`, `src/backend.rs`, `src/pot.rs`)

- Links the root `cobham-music` binary crate directly to `cobham-core = { path = "crates/cobham-core" }` (native Rust calls, zero FFI overhead).
- Refactors `src/innertube.rs` to delegate client definitions, request building, `is_original` `xtags` parsing, loudness extraction, and PO-Token injection to `cobham_core::innertube_protocol` and `cobham_core::po_token`.
- Adds `Source::AndroidVr` to `src/backend.rs` as a high-reliability pure-Rust fallback before `IosProducer` and `YtDlp`, and wires `src/pot.rs` to hydrate PO-Tokens from env / local `bgutil` provider or cached WebView mints.

## Unified Mobile Facade & BoltFFI Bridge (`crates/cobham-mobile-ffi`)

- **Shared Mobile Facade (`crates/cobham-core/src/mobile_facade.rs`)**:
  - Consolidates shared HTTP pools (`API_HTTP`, `STREAM_HTTP`), locale normalization (`normalize_hl`), filter/quality parsing, stream resolution, EQ catalog, SponsorBlock, PO-Token ingestion, and HLS audio stream slot management (`AudioStreamRegistry`) into one authoritative module.
  - Eliminates duplicated boilerplate across `cobham-ios-ffi`, `cobham-android-jni`, and `cobham-mobile-ffi`, and adds `catch_unwind` panic guards to `cobham-ios-ffi` so Rust panics never cross `extern "C"`.
- **BoltFFI Bridge (`crates/cobham-mobile-ffi`)**:
  - Built on `boltffi = "0.32.1"` (`#[boltffi::data]`, `#[boltffi::export]`) with `boltffi.toml` targeting both Apple Swift (`XCFramework`) and Android Kotlin (`JNI`), exposing type-safe models (no JSON round-trip), PO-Token/stream-health controls, EQ/SponsorBlock, stream resolver, and zero-copy PCM `Vec<f32>` streaming.
  - Follows the Strangler Pattern: `cobham-mobile-ffi` ships alongside the existing `cobham-ios-ffi` and `cobham-android-jni` crates (both upgraded with shared `mobile_facade`, PO-Token hooks, and panic safety) so iOS and Android CI remain 100% green while native apps transition cleanly to generated BoltFFI bindings.

## File Map

- Shared Core: `crates/cobham-core/src/{lib.rs,innertube_protocol.rs,po_token.rs,innertube_stream.rs,hls_audio.rs,mobile_facade.rs}`
- Shared PO-Token WebView Bridge: `assets/pot/pot-bridge.html`
- Desktop Integration: `Cargo.toml`, `src/{main.rs,innertube.rs,backend.rs,webmusic.rs,pot.rs}`
- BoltFFI Unified Mobile Crate: `crates/cobham-mobile-ffi/{Cargo.toml,boltffi.toml,src/lib.rs}`, `scripts/gen-mobile-ffi.sh`
- Upgraded Existing Mobile Bridges & Clients: `crates/cobham-ios-ffi/src/lib.rs`, `crates/cobham-android-jni/src/lib.rs`, `ios/CobhamMusic/Bridge/cobham_ffi.h`, `ios/CobhamMusic/Sources/{CoreBridge.swift,PoTokenManager.swift}`, `android/app/src/main/java/com/cobham/music/core/{NativeCore.kt,PoTokenManager.kt}`

## Decisions

- **Sans-IO Protocol Core over Async-Only or Blocking-Only**: Desktop runs `tokio` + async `reqwest`, while mobile FFI runs synchronous `reqwest::blocking` on worker threads. Keeping protocol construction, format selection, circuit breaking, and PO-Token caching sans-IO lets all three platforms share identical behavior without dragging `tokio` into iOS/Android binary size.
- **Native WebView PO-Token Minter over QuickJS BotGuard**: Google BotGuard checks DOM/WebGL/Canvas environment invariants that headless QuickJS fails. Reusing each platform's built-in WebView (`wry`, `WKWebView`, Android `WebView`) passes genuine browser attestation with zero Node.js dependency.
- **Strangler Rollout for BoltFFI**: Keeping `cobham-ios-ffi` and `cobham-android-jni` operational on top of `cobham_core::mobile_facade` while introducing `crates/cobham-mobile-ffi` guarantees zero CI regression for `build-ios.yml` and `build-android.yml` while proving BoltFFI compilation, unit tests, and Swift/Kotlin codegen end-to-end.
