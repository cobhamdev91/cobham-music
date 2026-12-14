# Unified InnerTube Stream Resilience, PO-Token & BoltFFI Implementation Plan

## Phase 1: Worktree & Workspace Setup

- Create isolated git worktree at `.worktrees/stream-resilience-boltffi` on branch `feat/stream-resilience-boltffi`.
- Add `cobham-core` dependency to root `Cargo.toml` and register `crates/cobham-mobile-ffi` in `[workspace].members`. Keep app version unchanged at `0.6.0`.

## Phase 2: Unified InnerTube Protocol, Circuit Breaker & PO-Token Core (`crates/cobham-core`)

- Implement `crates/cobham-core/src/po_token.rs`: thread-safe `PoTokenStore`, validation, TTL expiry, `COBHAM_PO_TOKEN` / `COBHAM_VISITOR_DATA` env loading, optional local `COBHAM_POT_PROVIDER_URL` HTTP fetcher, and unit tests.
- Implement `crates/cobham-core/src/innertube_protocol.rs`: canonical client profiles (`VISIONOS`, `ANDROID_VR`, `IOS_PRODUCER`, `TV_EMBEDDED`, `WEB_REMIX`), sans-IO player request builder with optional `serviceIntegrityDimensions.poToken`, `is_original_audio_xtags`, `extract_loudness_db`, `select_audio_format_by_itag`, `append_po_token_to_url`, HLS manifest parsers, deterministic `ClientHealthTracker` circuit breaker, and thorough unit tests.
- Upgrade `crates/cobham-core/src/innertube_stream.rs` to use the multi-client waterfall (`VISIONOS` -> `ANDROID_VR` -> `IOS_PRODUCER` -> `TV_EMBEDDED`), `ClientHealthTracker`, `PoTokenStore`, and `acont=original` dubbed-track filtering.
- Upgrade `crates/cobham-core/src/hls_audio.rs` with mid-stream HTTP 403/410 segment refresh (`open_with_refresh`, `MAX_HLS_REFRESHES = 2`) and unit tests.
- Add `crates/cobham-core/src/mobile_facade.rs` consolidating shared mobile HTTP clients, locale/filter/quality helpers, `AudioStreamRegistry`, stream resolution, and PO-Token/health operations.

## Phase 3: Shared WebView PO-Token Bridge & Desktop Integration

- Add `assets/pot/pot-bridge.html` implementing the native WebView `BgUtils`/BotGuard minting bridge for Desktop (`wry`), iOS (`WKWebView`), and Android (`WebView`).
- Add `src/pot.rs` on Desktop to coordinate `cobham_core::po_token` hydration (env, local `bgutil` HTTP provider, and cached session token helpers).
- Refactor `src/innertube.rs`, `src/webmusic.rs`, and `src/backend.rs` to use `cobham_core::innertube_protocol` + `cobham_core::po_token`, adding `Source::AndroidVr` to the Desktop waterfall with health tracking.

## Phase 4: BoltFFI Unified Mobile Crate & Existing Bridge Hardening

- Implement `crates/cobham-mobile-ffi/{Cargo.toml,boltffi.toml,src/lib.rs}` using `boltffi = "0.32.1"` exposing typed records/enums/functions (EQ presets, SponsorBlock, Stream Resolver, PO-Token store, Stream Health diagnostics, HLS Audio Stream zero-copy PCM) and unit tests.
- Add `scripts/gen-mobile-ffi.sh` and verify Swift/Kotlin binding generation via `boltffi` CLI (if available or installed cleanly).
- Refactor `crates/cobham-ios-ffi/src/lib.rs` (adding `catch_unwind` panic guards + `cobham_set_po_token`, `cobham_stream_health`, `cobham_audio_stream_open_v2` via `mobile_facade`) and update `ios/CobhamMusic/Bridge/cobham_ffi.h`, `ios/CobhamMusic/Sources/CoreBridge.swift`, and `ios/CobhamMusic/Sources/PoTokenManager.swift`.
- Refactor `crates/cobham-android-jni/src/lib.rs` via `mobile_facade` + add `setPoToken` / `streamHealth`, and update `android/app/src/main/java/com/cobham/music/core/{NativeCore.kt,PoTokenManager.kt}`.

## Phase 5: Native Verification & Merge

- Run `cargo test --workspace`, `cargo clippy --workspace --all-targets` (where clean), and `cargo build --release --bin cobham-music` inside the worktree.
- Run `boltffi` codegen check for Swift & Kotlin bindings if `boltffi_cli` compiles cleanly.
- Commit cleanly on `feat/stream-resilience-boltffi`, merge into `main` with `--no-ff`, remove the worktree, and verify `cargo test --workspace` on `main`.
