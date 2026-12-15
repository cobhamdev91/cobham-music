# Unified Cross-Platform Themes & Seasonal/Occasion Atmosphere Plan

## Phase 1: SSOT Theme Catalog & Vietnamese Lunar Occasion Core (`crates/cobham-core`)

- Implement `crates/cobham-core/src/themes.rs` with 14 curated cross-platform theme presets (Dark, Glass, Artistic, OLED, Light), 8 accent presets (including `dynamic_cover`), appearance modes (`system`, `dark`, `light`), 4-locale names/blurbs, and unit tests.
- Implement `crates/cobham-core/src/occasions.rs` with the zero-dependency Hồ Ngọc Đức Vietnamese Lunar Calendar (UTC+7), full catalog of 15 occasions (Birthday, Tết, Hùng Kings, Mid-Autumn, New Year, Valentine, Women's Day 8/3 & 20/10, National Day 30/4 & 2/9, Halloween, Vietnamese Teachers' Day 20/11, Christmas, and 4 Seasons), deterministic priority resolver, particle specs, 4-locale greetings, and unit tests covering 2024–2030 lunar dates.
- Wire facade helpers into `crates/cobham-core/src/mobile_facade.rs` and export from `crates/cobham-core/src/lib.rs`.

## Phase 2: Mobile Bridges (`cobham-ios-ffi`, `cobham-android-jni`, `cobham-mobile-ffi`)

- Expose `cobham_theme_catalog`, `cobham_occasion_catalog`, and `cobham_active_occasion` in `crates/cobham-ios-ffi/src/lib.rs` and `ios/CobhamMusic/Bridge/cobham_ffi.h`.
- Expose `themeCatalog`, `occasionCatalog`, and `activeOccasion` in `crates/cobham-android-jni/src/lib.rs`.
- Expose typed BoltFFI `#[data]` records and `#[export]` functions in `crates/cobham-mobile-ffi/src/lib.rs`.
- Add unit tests across all three crates verifying serialization and occasion resolution.

## Phase 3: Native iOS SwiftUI Themes, Now Playing Styles & Seasonal Particles

- Upgrade `ios/CobhamMusic/Sources/{Theme.swift,Models.swift,CoreBridge.swift,L10n.swift,AudioPlayerManager.swift}` to load the 14 SSOT presets, support Light/Dark/System appearance, Dynamic Cover Accent, Now Playing style (`carousel`, `vinyl`, `fullbleed`, `lyrics_focus`), Seasonal Mode (`auto`/`manual`/`off`), Intensity, and local Birthday (`month`/`day`).
- Implement `ios/CobhamMusic/Sources/SeasonalAtmosphereOverlay.swift` (`TimelineView + Canvas` rendering all 12 particle shapes, respecting Reduce Motion & Low Power Mode).
- Upgrade `ContentView.swift`, `HomeView.swift` (dismissible occasion greeting banner), `NowPlayingSheet.swift` (Spinning Vinyl, Fullbleed, Lyric Glow styles + atmosphere overlay), and `SettingsView.swift` (visual theme cards, seasonal preview picker, intensity, birthday picker).

## Phase 4: Native Android Compose Themes, Now Playing Styles & Seasonal Particles

- Upgrade `android/app/src/main/java/com/cobham/music/core/{Theme.kt,Models.kt,NativeCore.kt,L10n.kt}` and `player/PlayerController.kt` to parity with iOS (14 SSOT presets, Light/Dark/System + dynamic status bar, Dynamic Cover Accent, Now Playing styles, Seasonal mode/manual preview, intensity, local birthday).
- Implement `android/app/src/main/java/com/cobham/music/ui/SeasonalAtmosphereOverlay.kt` (Compose `Canvas` particle engine honoring Power Save mode and lifecycle pause).
- Upgrade `MainActivity.kt`, `HomeScreen.kt` (dismissible occasion banner), `NowPlayingSheet.kt` (Spinning Vinyl, Fullbleed, Lyric Glow), and `SettingsScreen.kt` (visual theme preset carousel, appearance/accent/Now Playing pickers, seasonal effect picker, birthday picker).

## Phase 5: Desktop Seasonal Atmosphere & Settings Integration

- Implement `src/seasonal.rs` rendering all 12 particle kinds cleanly via `egui::Painter` driven by `cobham_core::occasions::resolve_active_occasion`.
- Wire persisted settings (`seasonal_mode`, `seasonal_effect`, `seasonal_intensity`, `birthday_mmdd`) into `src/ui/mod.rs`, `src/ui/pages.rs`, `src/ui/settings_file.rs`, and `locales/{en-US,vi-VN,zh-CN,zh-TW}/settings.ftl`.

## Phase 6: Verification & Merge

- Run `cargo fmt -p cobham-core -p cobham-ios-ffi -p cobham-android-jni -p cobham-mobile-ffi -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Commit cleanly on `feat/unified-themes-seasonal`, merge into `main` with `--no-ff`, clean up the worktree, and re-verify `cargo test --workspace` on `main`.
