# Unified Cross-Platform Themes & Seasonal/Occasion Atmosphere Engine Design

## Goal

Bring Desktop-grade theme variety (curated visual presets, Light/Dark/System appearance, Dynamic Cover Accent, glassmorphism, Spinning Vinyl, Fullbleed Cover, and Lyric Glow) to **iOS** and **Android**, and introduce a unified, low-power **Seasonal & Holiday Atmosphere Engine** across **Desktop, iOS, and Android** powered by a single pure-Rust source of truth (`crates/cobham-core`) with exact **Vietnamese Lunar Calendar (UTC+7)** support.

## Shared Theme Catalog (`crates/cobham-core/src/themes.rs`)

- **14 Curated Cross-Platform Theme Presets (`ThemePresetSpec`)**:
  - Signature & Minimal: `cobham_music`, `minimal_oled`, `spotify_bold`, `midnight_neon`
  - Glass & Dynamic: `apple_music`, `glassy_blur`, `material_you`
  - Artistic & Warm: `spinning_vinyl`, `cover_fullbleed`, `lyric_glow`, `sakura_velvet`, `golden_amber`
  - Light Modes: `daylight_clean`, `paper_pastel`
- Each preset declares structured tokens (`id`, `category`, `is_light`, `use_dynamic_cover_accent`, hex palette `bg_hex`/`surface_hex`/`surface_elevated_hex`/`accent_hex`/`gradient_start_hex`/`gradient_end_hex`, `now_playing_style` in `carousel | vinyl | fullbleed | lyrics_focus`, `glass_alpha`, `lyric_glow`, `card_radius`, and 4-locale localized names & blurbs in `en`, `vi`, `zh-Hans`, `zh-Hant`).
- Exposes 8 canonical accent presets (`dynamic_cover`, `crimson`, `ocean`, `emerald`, `amber`, `violet`, `sakura`, `gold`) and 3 appearance modes (`system`, `dark`, `light`).

## Vietnamese Lunar Calendar & Seasonal/Occasion Engine (`crates/cobham-core/src/occasions.rs`)

- **Zero-Dependency Vietnamese Lunar Calendar (Hồ Ngọc Đức Astronomical Algorithm, UTC+7)**:
  - Computes Julian Day Number, New Moon day, Sun Longitude, and Leap Month offset at UTC+7 so Vietnamese Lunar holidays (especially Tết Nguyên Đán and Trung Thu) are 100% accurate even in years where UTC+7 diverges by one day from UTC+8.
- **Deterministic Priority Resolution (`resolve_active_occasion`)**:
  1. **User Birthday** (`birthday`, optional local-only `month/day` preference): confetti burst + subtle greeting banner.
  2. **Vietnamese Lunar Holidays**: **Tết Nguyên Đán** (`tet`, 26/12 ÂL – 7/1 ÂL: yellow mai + pink peach blossoms, festive red-gold tint), **Giỗ Tổ Hùng Vương** (`hung_kings`, 10/3 ÂL), **Tết Trung Thu** (`mid_autumn`, 13–15/8 ÂL: warm floating lanterns & golden fireflies).
  3. **Vietnamese & International Solar Holidays**: **New Year** (`new_year`, 31/12–2/1: fireworks & confetti), **Valentine** (`valentine`, 14/2: soft floating hearts), **Women's Day** (`womens_day`, 8/3 & 20/10: rose petals), **National Holidays** (`national_day`, 30/4–1/5 & 2/9: golden starlight/fireworks), **Halloween** (`halloween`, 30–31/10: violet-amber fireflies), **Vietnamese Teachers' Day** (`teachers_day`, 19–20/11: warm golden sunflower petals + gratitude greeting), **Christmas** (`christmas`, 20–26/12: multi-depth snow + warm holiday bokeh).
  4. **Four Seasons Fallback**: **Spring** (`spring`, Feb–Apr: sakura petals), **Summer** (`summer`, May–Jul: shimmering ocean sunbeams/bokeh), **Autumn** (`autumn`, Aug–Oct: swirling maple/gold leaves), **Winter** (`winter`, Nov–Jan: soft layered snowflakes).
- **Three Control Modes & Battery Hygiene**:
  - Mode: `auto` (calendar-driven), `manual` (preview/pin any season or holiday year-round), or `off`.
  - Intensity: `subtle` (~16 particles), `medium` (~28 particles), `vivid` (~42 particles).
  - Automatically pauses or suppresses animations when OS Reduce Motion, Low Power Mode / Battery Saver, or Desktop `anim_speed == 0` is active; renders strictly non-interactive (`hitTesting = false`) behind controls and lyrics.

## Cross-Platform Bridge & Native Rendering

- **Shared Facade & Bridges**: `cobham_core::mobile_facade` exposes `theme_catalog()`, `occasion_catalog()`, and `resolve_active_occasion(...)` through `cobham-ios-ffi` (C-ABI), `cobham-android-jni` (JNI), and `cobham-mobile-ffi` (BoltFFI).
- **iOS (`SwiftUI`)**: Upgraded `Theme.swift`, `CoreBridge.swift`, `Models.swift`, `AudioPlayerManager.swift`, `ContentView.swift`, `NowPlayingSheet.swift`, `HomeView.swift`, `SettingsView.swift`, `L10n.swift`, plus new GPU `TimelineView + Canvas` `SeasonalAtmosphereOverlay.swift`.
- **Android (`Jetpack Compose`)**: Upgraded `Theme.kt`, `NativeCore.kt`, `Models.kt`, `PlayerController.kt`, `MainActivity.kt`, `HomeScreen.kt`, `NowPlayingSheet.kt`, `SettingsScreen.kt`, `L10n.kt`, plus new Compose `Canvas` `SeasonalAtmosphereOverlay.kt`.
- **Desktop (`egui`)**: New `src/seasonal.rs` (`egui::Painter` non-interactive background particle layer) wired into `src/ui/{mod.rs,pages.rs,settings_file.rs}` with persisted settings (`seasonal_mode`, `seasonal_effect`, `seasonal_intensity`, `birthday_mmdd`) and 4-locale Fluent translations (`locales/{en-US,vi-VN,zh-CN,zh-TW}/settings.ftl`).

## File Map

- Shared Core: `crates/cobham-core/src/{lib.rs,themes.rs,occasions.rs,mobile_facade.rs}`
- Mobile Bridges: `crates/cobham-ios-ffi/src/lib.rs`, `crates/cobham-android-jni/src/lib.rs`, `crates/cobham-mobile-ffi/src/lib.rs`
- iOS App: `ios/CobhamMusic/Bridge/cobham_ffi.h`, `ios/CobhamMusic/Sources/{Theme.swift,SeasonalAtmosphereOverlay.swift,Models.swift,CoreBridge.swift,AudioPlayerManager.swift,ContentView.swift,HomeView.swift,NowPlayingSheet.swift,SettingsView.swift,L10n.swift}`
- Android App: `android/app/src/main/java/com/cobham/music/{MainActivity.kt,core/{Theme.kt,Models.kt,NativeCore.kt,L10n.kt},player/PlayerController.kt,ui/{SeasonalAtmosphereOverlay.kt,HomeScreen.kt,NowPlayingSheet.kt,SettingsScreen.kt}}`
- Desktop App: `src/{main.rs,seasonal.rs,ui/{mod.rs,pages.rs,settings_file.rs}}`, `locales/{en-US,vi-VN,zh-CN,zh-TW}/settings.ftl`

## Decisions

- **Pure-Rust Hồ Ngọc Đức Algorithm (UTC+7) over External Lunar Crates**: Zero extra dependencies, exact Vietnamese timezone alignment for Tết & Trung Thu, and 100% deterministic unit tests across 2024–2030.
- **Native Canvas Particle Renderers per Platform over Heavy Lottie/Web Assets**: Keeps APK/IPA/Desktop binary sizes lean while achieving 60–120fps GPU-accelerated rendering, zero touch interference, and instant Low Power / Reduce Motion compliance.
- **Independent Theme Preset + Occasion Atmosphere Layers**: Users can enjoy Tết blossoms or Winter snow on top of any preset (including Pure OLED, Apple Music Glass, or Daylight Light) without forcing unwanted color changes.
