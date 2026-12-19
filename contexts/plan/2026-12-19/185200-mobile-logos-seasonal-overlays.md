# Mobile 10-Variant Cobham Music Logos & Live Seasonal Overlays Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver full Desktop v0.8.6 logo parity to native iOS (SwiftUI) and Android (Jetpack Compose): 10 supersampled Cobham Music app icon variants (preserving legacy launcher aliases/alternate icon names), real Android Adaptive Icons with dedicated Compose preview bitmaps, localized variant names across 4 languages, and a shared `CobhamBrandLogo` component with live 15-occasion seasonal overlays in Home, Settings, and About.

**Architecture:** A single reproducible Python/Pillow generator (`scripts/gen-mobile-icons.py`) renders all 10 variants at 4× supersampling using Desktop's 3 per-variant templates (charcoal 3-bar beveled, navy 4-bar neon, flat 3-bar Pearl & Sunset) and emits all iOS asset catalogs and Android adaptive/legacy/preview resources. Both native mobile apps expose reactive app icon state (`AudioPlayerManager.selectedAppIcon` on iOS, `PlayerController.appIconChoice` on Android) and render `CobhamBrandLogo` with an unclipped vector `Canvas` layer covering all 15 occasions from `src/seasonal.rs`.

**Tech Stack:** Python 3 + Pillow (asset generation & verification tests), Swift / SwiftUI (`ios/CobhamMusic`), Kotlin / Jetpack Compose / Android XML (`android/app`), GitHub Actions CI (`build-ios.yml`, `build-android.yml`).

**Spec:** `contexts/specs/2026-12-19/184700-mobile-logos-seasonal-overlays-design.md`

## Global Constraints

- Zero modifications to Desktop icon binaries (`assets/icon/*`, `build/appicon.png`, `site/badge/*`), Desktop Rust code (`src/*`), or Desktop release workflow (`release-hub.yml`).
- All 10 iOS `.appiconset` PNGs MUST be **1024×1024, 8-bit RGB, no alpha channel**; all 10 iOS `IconPreview_*` PNGs MUST be **180×180 RGB** (`3x` scale).
- All 10 Android launcher icons MUST provide `mipmap-anydpi-v26/ic_launcher*.xml` (`<adaptive-icon>`), 432×432 `drawable-nodpi/ic_launcher_{bg,fg}_*.png` (emblem within 66/108dp safe zone), 512×512 RGB `mipmap-xxxhdpi/ic_launcher*.png` legacy fallback, and 192×192 RGB `drawable-nodpi/icon_preview_*.png` for Compose `painterResource()`.
- Preserve backward compatibility for all 5 legacy OS identifiers (`default`→Cobham, `obsidian`→Graphite, `ocean`→Ocean, `emerald`→Emerald, `gold`→Amber) and add 5 new identifiers (`crimson`, `pearl`, `copper`, `aurora`, `sunset`).
- All 10 icon labels localized across `en`, `vi`, `zh-Hans`, `zh-Hant`; all 15 seasonal occasion IDs (`winter`, `christmas`, `tet`, `spring`, `summer`, `autumn`, `mid_autumn`, `halloween`, `valentine`, `womens_day`, `teachers_day`, `birthday`, `new_year`, `hung_kings`, `national_day`) supported in both SwiftUI and Compose overlays.
- Seasonal logo overlay MUST be hidden when `SeasonalMode == Off`, and MUST NOT clip accessories protruding beyond `[0, 1]` bounds (`christmas`, `halloween`, `birthday`, `autumn`, `winter`).

## Failure Modes & Edge Cases

- **iOS alpha rejection**: An `.appiconset` PNG saved in `RGBA` instead of `RGB` fails App Store / Xcode asset catalog validation — pinned by automated PIL mode assertion (`im.mode == "RGB"`) in Task 1.
- **Compose `AdaptiveIconDrawable` crash**: Passing `R.mipmap.ic_launcher*` (which resolves to `<adaptive-icon>` XML on API 26+) into Jetpack Compose `painterResource()` crashes at runtime — pinned by verifying `AppIconChoice.previewRes` exclusively references `R.drawable.icon_preview_*` in Task 3.
- **Android upgrade shortcut loss**: Renaming or deleting legacy `<activity-alias>` classes (`LauncherDefault`, `LauncherObsidian`, `LauncherOcean`, `LauncherEmerald`, `LauncherGold`) or enabling >1 default alias breaks launcher shortcuts — pinned by XML manifest validation in Task 3.
- **Unclipped seasonal accessories**: Hats (`christmas`, `halloween`, `birthday`) draw at negative `v` (`-0.18..0.0`) and `u > 1.0`; clipping the overlay canvas slices off hat tips/pom-poms — pinned by unclipped overlay structure checks in Tasks 2 & 3.
- **Unknown or `Off` occasion ID**: Passing `nil`/`null`, `""`, or an unknown occasion ID (or having `seasonalMode == .off`) must render the clean base logo with zero stray overlay shapes — pinned by fallback/guard checks in Tasks 2 & 3.

---

### Task 1: Asset Generator Script, 10 Mobile Icon Sets & Automated Asset Test Suite

**Files:**
- Create: `scripts/test_mobile_logos.py`
- Create: `scripts/gen-mobile-icons.py`
- Modify/Create: `ios/CobhamMusic/Resources/Assets.xcassets/AppIcon*.appiconset/*` (10 sets)
- Modify/Create: `ios/CobhamMusic/Resources/Assets.xcassets/IconPreview_*.imageset/*` (10 sets)
- Modify/Create: `android/app/src/main/res/mipmap-xxxhdpi/ic_launcher*.png` (10 files)
- Create: `android/app/src/main/res/mipmap-anydpi-v26/ic_launcher*.xml` (10 files)
- Create: `android/app/src/main/res/drawable-nodpi/ic_launcher_{bg,fg}_*.png` (20 files)
- Create: `android/app/src/main/res/drawable-nodpi/icon_preview_*.png` (10 files)

**Interfaces:**
- Produces:
  - 10 iOS `.appiconset` folders: `AppIcon`, `AppIconCrimson`, `AppIconPearl`, `AppIconCopper`, `AppIconEmerald`, `AppIconObsidian`, `AppIconGold`, `AppIconOcean`, `AppIconAurora`, `AppIconSunset`
  - 10 iOS preview imagesets: `IconPreview_{default,crimson,pearl,copper,emerald,obsidian,gold,ocean,aurora,sunset}`
  - 10 Android launcher mipmaps + adaptive XMLs + bg/fg layers + `icon_preview_{default,crimson,pearl,copper,emerald,obsidian,gold,ocean,aurora,sunset}.png`

- [ ] **Step 1: Write failing asset validation test (`scripts/test_mobile_logos.py` — `TestMobileIconAssets`)**
  Verify all 10 iOS `.appiconset` PNGs (1024×1024, RGB, valid `Contents.json`), all 10 iOS `IconPreview_*` PNGs (180×180, RGB, `3x` `Contents.json`), all 10 Android `mipmap-anydpi-v26/ic_launcher*.xml` (valid `<adaptive-icon>` pointing to existing `drawable-nodpi/ic_launcher_{bg,fg}_*.png`), all 10 `mipmap-xxxhdpi/ic_launcher*.png` (512×512 RGB), all 10 `drawable-nodpi/icon_preview_*.png` (192×192 RGB), and verify foreground safe-zone margins (transparent border outside safe zone on `ic_launcher_fg_*.png`).
- [ ] **Step 2: Run test to verify RED**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: FAIL (missing Crimson/Pearl/Copper/Aurora/Sunset assets, missing adaptive XMLs and preview drawables, legacy RGB/RGBA mismatches).
- [ ] **Step 3: Implement `scripts/gen-mobile-icons.py` and generate all mobile assets**
  Sample exact reference colors from `assets/icon/icon.png` and `assets/icon/variants/*.ico` to calibrate all 3 Desktop v0.8.6 templates (5 charcoal 3-bar beveled, 3 navy 4-bar neon glow, 2 flat 3-bar Pearl & Sunset), render at 4× supersampling, write all iOS and Android assets + `Contents.json` + adaptive XMLs, and generate a side-by-side contact sheet in scratch to visually inspect parity against Desktop's 10 logos.
- [ ] **Step 4: Run test to verify GREEN and visually inspect contact sheet**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: PASS (0 failures). Visually inspect contact sheet with `read_file`.
- [ ] **Step 5: Commit spec, plan, generator, tests, and generated mobile assets**
  Commit in worktree branch `feat/mobile-logos-seasonal`.

---

### Task 2: iOS 10-Variant App Icon Switcher, Localization & `CobhamBrandLogo` with 15 Seasonal Overlays

**Files:**
- Modify: `scripts/test_mobile_logos.py` (add `TestIosLogoIntegration`)
- Create: `ios/CobhamMusic/Sources/CobhamBrandLogo.swift`
- Modify: `ios/CobhamMusic/Sources/SpotifySyncView.swift` (`AppIconOption`, `AppIconPickerSection`)
- Modify: `ios/CobhamMusic/Sources/AudioPlayerManager.swift` (`@Published var selectedAppIcon`)
- Modify: `ios/CobhamMusic/Sources/L10n.swift` (`appIconSectionTitle`, `appIconName(_:)`)
- Modify: `ios/CobhamMusic/Sources/HomeView.swift` (replace `music.note` circle with `CobhamBrandLogo`)
- Modify: `ios/CobhamMusic/Sources/SettingsView.swift` (`AboutSettingsPage` brand hero header)
- Modify: `.github/workflows/build-ios.yml` (`"5 alternate app icons"` → `"10 alternate app icons"`)

**Interfaces:**
- Consumes: Task 1 iOS `AppIcon*` and `IconPreview_*` asset sets; existing `AudioPlayerManager.activeOccasion` & `seasonalMode`.
- Produces:
  - `enum AppIconOption: String, CaseIterable, Identifiable` (10 cases preserving legacy `alternateIconName` mappings)
  - `AudioPlayerManager.selectedAppIcon: AppIconOption` and `AudioPlayerManager.activeLogoOccasionId: String?`
  - `struct CobhamBrandLogo: View` (`option: AppIconOption`, `occasionId: String?`, `size: CGFloat`)
  - `struct SeasonalLogoOverlay: View` (`occasionId: String`, `size: CGFloat`) covering all 15 occasions
  - `L10n.appIconSectionTitle: String` and `L10n.appIconName(_ option: AppIconOption) -> String`

- [ ] **Step 1: Add failing iOS integration checks to `scripts/test_mobile_logos.py`**
  Assert `CobhamBrandLogo.swift` exists and handles all 15 occasion IDs with unclipped overlay rendering; `SpotifySyncView.swift` defines all 10 `AppIconOption` cases mapped to the exact 10 `.appiconset` and `IconPreview_*` names; `AudioPlayerManager.swift` publishes `selectedAppIcon`; `L10n.swift` localizes all 10 icon names across 4 locales; `HomeView.swift` and `SettingsView.swift` render `CobhamBrandLogo`; `build-ios.yml` reflects `"10 alternate app icons"`.
- [ ] **Step 2: Run test to verify RED**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: FAIL on `TestIosLogoIntegration`.
- [ ] **Step 3: Implement iOS `CobhamBrandLogo.swift`, 10-variant switcher, localization, Home/About placements, and CI description**
  Port all 15 vector overlays from `src/seasonal.rs:paint_logo_overlay` into SwiftUI `Canvas` inside `SeasonalLogoOverlay`, render unclipped over the squircle-clipped `Image(option.previewAssetName)`.
- [ ] **Step 4: Run test to verify GREEN**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: PASS.
- [ ] **Step 5: Commit iOS changes**

---

### Task 3: Android 10-Variant Adaptive Launcher Icons, Localization & `CobhamBrandLogo` with 15 Seasonal Overlays

**Files:**
- Modify: `scripts/test_mobile_logos.py` (add `TestAndroidLogoIntegration`)
- Create: `android/app/src/main/java/com/cobham/music/ui/CobhamBrandLogo.kt`
- Modify: `android/app/src/main/AndroidManifest.xml` (10 `<activity-alias>` entries: 1 enabled default + 9 disabled alternates)
- Modify: `android/app/src/main/java/com/cobham/music/core/AppIconManager.kt` (10-entry `AppIconChoice` using `R.drawable.icon_preview_*` + `labelKey`)
- Modify: `android/app/src/main/java/com/cobham/music/core/L10n.kt` (10 icon label keys across `en`, `vi`, `zh-Hans`, `zh-Hant` + `appIconName(choice, lang)`)
- Modify: `android/app/src/main/java/com/cobham/music/player/PlayerController.kt` (`appIconChoice: StateFlow<AppIconChoice>`, `setAppIcon(choice)`)
- Modify: `android/app/src/main/java/com/cobham/music/ui/HomeScreen.kt` (replace `MusicNote` circle with `CobhamBrandLogo`)
- Modify: `android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt` (live `CobhamBrandLogo` on App Icon row, scrollable 10-icon `AppIconPickerSheet`, brand hero card in Updates & About)

**Interfaces:**
- Consumes: Task 1 Android `mipmap-anydpi-v26/ic_launcher*.xml` and `drawable-nodpi/icon_preview_*.png`; existing `PlayerController.activeOccasionResult` & `seasonalMode`.
- Produces:
  - `enum class AppIconChoice(val id: String, val labelKey: String, val aliasClass: String, @DrawableRes val previewRes: Int)` (10 entries; legacy `id`s and `aliasClass`es preserved; `previewRes` strictly points to `R.drawable.icon_preview_*`)
  - `PlayerController.appIconChoice: StateFlow<AppIconChoice>` and `PlayerController.setAppIcon(choice: AppIconChoice)`
  - `@Composable fun CobhamBrandLogo(choice: AppIconChoice, occasionId: String?, size: Dp, modifier: Modifier = Modifier)` covering all 15 occasions unclipped
  - `L10n.appIconName(choice: AppIconChoice, lang: AppLanguage): String`

- [ ] **Step 1: Add failing Android integration checks to `scripts/test_mobile_logos.py`**
  Validate `AndroidManifest.xml` parses as XML, has exactly 10 `<activity-alias>` entries matching `AppIconManager.kt` (`LauncherDefault` enabled, 9 alternates disabled), each `android:icon`/`android:roundIcon` points to an existing mipmap; `AppIconManager.kt` uses `R.drawable.icon_preview_*` (never `R.mipmap.*`) for `previewRes`; `CobhamBrandLogo.kt` handles all 15 occasion IDs with unclipped drawing; `L10n.kt` defines all 10 icon label keys in all 4 languages; `HomeScreen.kt`, `SettingsScreen.kt`, and `PlayerController.kt` wire `CobhamBrandLogo` and `appIconChoice`.
- [ ] **Step 2: Run test to verify RED**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: FAIL on `TestAndroidLogoIntegration`.
- [ ] **Step 3: Implement Android manifest aliases, `AppIconManager.kt`, `L10n.kt`, `PlayerController.kt`, `CobhamBrandLogo.kt`, `HomeScreen.kt`, and `SettingsScreen.kt`**
  Port all 15 vector overlays from `src/seasonal.rs:paint_logo_overlay` into Jetpack Compose `Canvas` with `graphicsLayer { clip = false }`.
- [ ] **Step 4: Run full test suite to verify GREEN**
  Run: `python3 -m unittest scripts/test_mobile_logos.py -v`
  Expected: PASS (all asset, iOS, and Android checks green).
- [ ] **Step 5: Commit Android changes**

---

### Task 4: Whole-Branch Review, PR Creation, CI Verification (iOS & Android), Merge & Mobile Publish

- [ ] **Step 1: Dispatch fresh code reviewer on the whole worktree branch diff**
  Verify spec compliance, Swift/Kotlin compile safety (imports, types, API compatibility for iOS 16+ / Android API 26+), zero desktop edits, and all Failure Modes. Fix any Critical/Important findings via TDD.
- [ ] **Step 2: Push `feat/mobile-logos-seasonal` and open PR targeting `main`**
  Watch GitHub Actions `Build iOS IPA` and `Build Android APK` on the PR until both pass cleanly (fix any compiler/XcodeGen/Gradle issues if CI surfaces any).
- [ ] **Step 3: Merge PR into `main` and clean up worktree**
  Merge via `gh pr merge`, remove `.worktrees/feat-mobile-logos-seasonal`, pull latest `main`.
- [ ] **Step 4: Verify `main` triggers ONLY iOS (`ios-latest` + SideStore feed) and Android (`android-latest` + `android-version.json`) — NO Desktop release**
  Watch both `build-ios.yml` and `build-android.yml` runs on `main` complete with `success`, and verify `release-hub.yml` was NOT triggered.
