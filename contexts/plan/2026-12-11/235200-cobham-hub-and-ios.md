# Cobham Hub Desktop Integration & Native iOS Architecture Plan

## Goal

1. Integrate the **Cobham Music** desktop app cleanly into **Cobham Hub** (`cobham-app.json`, `COBHAM_DATA_DIR`, `yt-dlp` shared sidecar, app icon, store descriptions/screenshots, and `.github/workflows/release-hub.yml`).
2. Establish the **Native iOS (SwiftUI + Rust FFI)** target alongside policies (`PRIVACY.md`, `TERMS.md`, `PrivacyInfo.xcprivacy`, `Info.plist`), **AltStore / SideStore** 1-tap source feed, and a `macos-latest` GitHub Actions workflow to build unsigned `.ipa` packages without needing a local Mac.

## Architecture

- **Desktop + Hub**:
  - `src/config.rs` & `src/downloads.rs`: prefer `COBHAM_DATA_DIR` when launched by Cobham Hub (`cobham-run`), falling back to standard OS config/data directories when launched standalone.
  - `cobham-app.json`: Schema v1 manifest (`id: "cobham-music"`, `version: "0.1.0"`, `sidecars: ["yt-dlp"]`, `icon: "build/appicon.png"`, `media_dir: "docs/cobham-hub"`).
  - `docs/cobham-hub/`: bilingual descriptions (`description.vi.md`, `description.en.md`), screenshots, and `screenshots.json`.
  - `.github/workflows/release-hub.yml`: builds Rust release binaries across Linux/Windows/macOS, archives `.tar.zst`, publishes to `cobhamdev91/cobham-releases`, and dispatches `catalog-update`.
- **Shared Core + Pure-Rust Stream Resolver**:
  - `src/innertube_stream.rs`: pure-HTTP YouTube `IOS` InnerTube `player` resolver returning direct AAC/MP4 audio stream URLs (`itag 140` / `139`) with zero `yt-dlp` subprocess — primary stream source on iOS and built-in fallback on desktop when `yt-dlp` is absent.
  - `src/lib.rs`: exposes core domain modules (`api`, `downloads`, `eq`, `error`, `i18n`, `innertube_stream`, `lyrics`, `queue`, `stream`) so desktop and iOS share one SSOT codebase.
  - `crates/cobham-ios-ffi`: `staticlib` C-ABI JSON bridge (`cobham_home`, `cobham_explore`, `cobham_search`, `cobham_browse`, `cobham_radio`, `cobham_track_details`, `cobham_resolve_stream`, `cobham_free_string`).
- **Native iOS (`ios/`) & Policies**:
  - `ios/project.yml` (XcodeGen), `ios/CobhamMusic/Bridge/{cobham_ffi.h,module.modulemap}`, `ios/CobhamMusic/Info.plist`, `ios/CobhamMusic/PrivacyInfo.xcprivacy`, SwiftUI views & `AVPlayer` + `MPNowPlayingInfoCenter` background audio manager.
  - `PRIVACY.md`, `TERMS.md`, `docs/ios/altstore-source.json`, `docs/ios/INSTALL.md`, `.github/workflows/build-ios.yml`.
