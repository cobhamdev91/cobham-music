# Mobile 10-Variant Cobham Music Logos & Live Seasonal Logo Overlays Design

## Goal & Scope

Bring full visual parity with Desktop v0.8.6 (`9b7cc0f`) to both native mobile clients (**iOS** SwiftUI and **Android** Jetpack Compose):

- Replace all legacy music-note icons on iOS and Android with the unified **10-variant Cobham Music `C` + soundwave emblem** family (*Cobham, Crimson, Pearl, Copper, Emerald, Graphite, Amber, Ocean, Aurora, Sunset*).
- Add a shared **in-app brand logo component** (`CobhamBrandLogo`) on both platforms that reflects the user's currently selected app icon variant and renders **live vector seasonal accessories for all 15 occasions** (matching `src/seasonal.rs` and reacting immediately to `SeasonalMode` `Auto` / `Manual` / `Off` and pinned occasions).
- Surface `CobhamBrandLogo` in **Home header**, **Settings › App Icon** (picker grid + Android settings row badge), and **About** (iOS `AboutSettingsPage` hero header and Android Settings Updates & About header card).
- Localize all 10 icon variant names across all 4 mobile languages (`en`, `vi`, `zh-Hans`, `zh-Hant`) matching Desktop Fluent locales, and update `.github/workflows/build-ios.yml` release metadata from `"5 alternate app icons"` to `"10 alternate app icons"`.

Non-goals:
- Do not modify Desktop icon binaries (`assets/icon/*`, `build/appicon.png`, `site/badge/*`) or Desktop Rust code.
- Do not dynamically change the OS Home Screen / Launcher icon for seasonal overlays (iOS requires an OS confirmation alert on every `setAlternateIconName` call, and Android toggling `<activity-alias>` kills/refreshes launcher shortcuts). Seasonal accessories apply exclusively to in-app brand logos, while the Home Screen icon reflects the user's chosen variant among the 10 options.
- Do not introduce new third-party Swift/Kotlin packages; use native SwiftUI `Canvas` and Jetpack Compose `Canvas`.

## Asset Generation Pipeline & Approaches

### Approaches Considered

1. **Approach A — Native 1024×1024 4×-supersampled Python generator (`scripts/gen-mobile-icons.py`) *(Selected)***:
   - Procedurally renders all 10 variants at 4× supersampling, faithfully replicating Desktop v0.8.6's **3 per-variant visual templates** *(builder call — ensures 1:1 visual parity with Desktop)*:
     - **5 charcoal 3-bar beveled variants** (`Cobham`, `Crimson`, `Copper`, `Graphite`, `Amber`): thick `C` + 3 soundwave bars with subtle inner specular bevel and radial ambient glow on dark charcoal.
     - **3 deep-navy 4-bar neon variants** (`Emerald`, `Ocean`, `Aurora`): slimmer `C` + 4 soundwave bars with vivid multi-stop gradient and soft neon halo on deep midnight navy.
     - **2 flat 3-bar variants** (`Pearl`, `Sunset`): unbeveled 3-bar emblems (`Pearl` coral-red with subtle drop shadow on `#F5F5F7`; `Sunset` crisp white on a full-bleed magenta-orange-violet diagonal gradient).
   - Outputs **1024×1024 full-bleed opaque RGB** for iOS `.appiconset`, **180×180 opaque RGB** for iOS `IconPreview_*`, **Android Adaptive Icon layers** (`mipmap-anydpi-v26/ic_launcher*.xml` + 432×432 foreground/background layers + 512×512 legacy fallback `mipmap-xxxhdpi/ic_launcher*.png`), and **192×192 `drawable-nodpi/icon_preview_*.png`** for Jetpack Compose in-app previews.
   - Visually verified side-by-side against Desktop's 10 icons to guarantee color, proportion, glow, and contrast fidelity.
   - Trade-off: requires calibrating all three templates against Desktop icons, but yields razor-sharp native assets on both iOS Retina/iPad and modern Android launchers with seamless full-bleed backgrounds and a single maintainable source script.

2. **Approach B — Extract & upscale from Desktop `.ico` files (256×256)**:
   - Extracts the 256×256 RGBA squircle frame from `assets/icon/variants/*.ico`, fills transparent corners, and upscales 4× to 1024×1024.
   - Rejected: 4× upscaling softens edges on Retina displays, and corner fill cannot cleanly reconstruct the diagonal gradient of `Sunset`.

### Platform Asset Constraints

- **iOS (`ios/CobhamMusic/Resources/Assets.xcassets/`)**:
  - Every `AppIcon*.appiconset` PNG MUST be **1024×1024, 8-bit RGB, no alpha channel** (Apple rejects or black-fills alpha in app icons and applies the system squircle mask automatically).
  - Emblem occupies ~68–72% of canvas width (centered with the same visual weight as Desktop `icon.png`).
  - Each variant also gets a corresponding `IconPreview_<id>.imageset/preview.png` (180×180, scale `3x`) for crisp in-app rendering without decoding 1024px textures in grids.
  - `ios/project.yml` already sets `ASSETCATALOG_COMPILER_INCLUDE_ALL_APPICON_ASSETS: YES`, so Xcode automatically compiles all 10 `.appiconset` folders into the bundle.
- **Android (`android/app/src/main/res/`) *(builder call: real Adaptive Icons + dedicated Compose preview drawables)***:
  - Because `minSdk = 26`, ship proper `<adaptive-icon>` XMLs in `mipmap-anydpi-v26/ic_launcher*.xml` referencing a 432×432 full-bleed `drawable-nodpi/ic_launcher_bg_*.png` background layer and a 432×432 transparent `drawable-nodpi/ic_launcher_fg_*.png` foreground layer (with the emblem sized inside the official 66/108dp ≈ 61% adaptive safe zone so Pixel/AOSP/One UI circular, squircle, and teardrop launchers render edge-to-edge with zero legacy white-disc framing).
  - Keep 512×512 full-bleed opaque RGB PNGs in `mipmap-xxxhdpi/ic_launcher*.png` as legacy/fallback launcher bitmaps.
  - Ship separate 192×192 opaque RGB bitmaps in `drawable-nodpi/icon_preview_*.png` for `AppIconChoice.previewRes` so Jetpack Compose `painterResource()` renders crisp thumbnails without crashing on `AdaptiveIconDrawable` XMLs.

## 10-Variant Catalog & Backward Compatibility

Existing mobile installs may currently have one of the 5 legacy icons active (`default`, `obsidian`, `ocean`, `emerald`, `gold`). Removing those Android `<activity-alias>` classes or iOS alternate icon asset names would break pinned Home Screen shortcuts on upgrade. Therefore, all 5 legacy OS identifiers are **preserved and mapped 1:1** to their closest new variant, while 5 new identifiers are added:

| Order | Logical ID | EN Label | VI Label | zh-Hans | zh-Hant | iOS `.appiconset` (`alternateIconName`) | iOS Preview Asset | Android `<activity-alias>` | Android Mipmap |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `classic` | Cobham | Cobham | Cobham | Cobham | `AppIcon` (`nil`) | `IconPreview_default` | `.LauncherDefault` (`enabled="true"`) | `ic_launcher` |
| 2 | `crimson` | Crimson | Đỏ thẫm | 绯红 | 緋紅 | `AppIconCrimson` | `IconPreview_crimson` | `.LauncherCrimson` | `ic_launcher_crimson` |
| 3 | `pearl` | Pearl | Ngọc trai | 珍珠白 | 珍珠白 | `AppIconPearl` | `IconPreview_pearl` | `.LauncherPearl` | `ic_launcher_pearl` |
| 4 | `copper` | Copper | Đồng ấm | 暖铜 | 暖銅 | `AppIconCopper` | `IconPreview_copper` | `.LauncherCopper` | `ic_launcher_copper` |
| 5 | `emerald` | Emerald | Ngọc lục | 翡翠 | 翡翠 | `AppIconEmerald` | `IconPreview_emerald` | `.LauncherEmerald` | `ic_launcher_emerald` |
| 6 | `graphite` | Graphite | Titan | 石墨钛 | 石墨鈦 | `AppIconObsidian` | `IconPreview_obsidian` | `.LauncherObsidian` | `ic_launcher_obsidian` |
| 7 | `amber` | Amber | Hổ phách | 琥珀 | 琥珀 | `AppIconGold` | `IconPreview_gold` | `.LauncherGold` | `ic_launcher_gold` |
| 8 | `ocean` | Ocean | Đại dương | 海洋 | 海洋 | `AppIconOcean` | `IconPreview_ocean` | `.LauncherOcean` | `ic_launcher_ocean` |
| 9 | `aurora` | Aurora | Cực quang | 极光 | 極光 | `AppIconAurora` | `IconPreview_aurora` | `.LauncherAurora` | `ic_launcher_aurora` |
| 10 | `sunset` | Sunset | Hoàng hôn | 日落 | 日落 | `AppIconSunset` | `IconPreview_sunset` | `.LauncherSunset` | `ic_launcher_sunset` |

Migration details:
- **Android (`AppIconManager.kt`)**: `AppIconChoice.current(context)` reads `app_icon_choice` from `cobham_music_prefs` and continues matching legacy saved values `"default"` → `COBHAM`, `"obsidian"` → `GRAPHITE`, `"ocean"` → `OCEAN`, `"emerald"` → `EMERALD`, `"gold"` → `AMBER` seamlessly (keeping their `id` strings identical: `"default"`, `"obsidian"`, `"ocean"`, `"emerald"`, `"gold"`, plus new `"crimson"`, `"pearl"`, `"copper"`, `"aurora"`, `"sunset"`).
- **iOS (`AppIconOption`)**: `UIApplication.shared.alternateIconName` continues returning `nil`, `"AppIconObsidian"`, `"AppIconOcean"`, `"AppIconEmerald"`, `"AppIconGold"` for upgraded installs, which map directly to `.cobham`, `.graphite`, `.ocean`, `.emerald`, `.amber`.

## In-App Brand Logo & Live Seasonal Overlays

### Reactive App Icon State

- **iOS**: Add `@Published var selectedAppIcon: AppIconOption` to `AudioPlayerManager` (initialized from `AppIconOption.current`, updated on successful `UIApplication.shared.setAlternateIconName`).
- **Android**: Add `StateFlow<AppIconChoice> appIconChoice` to `PlayerController` (initialized from `AppIconChoice.current(context)`, updated inside `setAppIcon(choice)` which invokes `AppIconChoice.apply(context, choice)`).
- Any screen displaying `CobhamBrandLogo` observes both the selected app icon and the active seasonal occasion (`player.activeOccasion?.id` when `player.seasonalMode != .off` on iOS; `activeOccasionResult.occasion?.id` when `seasonalMode != SeasonalModeOption.OFF` on Android).

### Shared `CobhamBrandLogo` Component

Create dedicated, self-contained UI components:
- **iOS**: `ios/CobhamMusic/Sources/CobhamBrandLogo.swift` (`struct CobhamBrandLogo: View` + `struct SeasonalLogoOverlay: View`)
- **Android**: `android/app/src/main/java/com/cobham/music/ui/CobhamBrandLogo.kt` (`@Composable fun CobhamBrandLogo(...)` + `DrawScope.drawSeasonalLogoOverlay(...)`)

Visual behavior:
- Renders the chosen icon preview (`Image(option.previewAssetName)` on iOS; `painterResource(choice.previewRes)` on Android) clipped to a continuous squircle / `RoundedCornerShape(size * 0.24f)` with a subtle border (`Color.white.opacity(0.14)`).
- Overlays the seasonal vector accessory **unclipped** on top (using `ZStack` without clipping the outer frame on iOS, and `Canvas` with `clip = false` / `graphicsLayer { clip = false }` on Android) so hats/blossoms perched at `v < 0` or `u > 1` (e.g., Santa hat, witch hat, party hat, snow cap) extend naturally past the top-right rim exactly as on Desktop `src/seasonal.rs`.
- Implements all **15 occasion IDs** from `cobham_core::occasions` using the exact normalized `(u, v)` coordinates and RGB colors from `src/seasonal.rs:paint_logo_overlay`:
  1. `winter` — fluffy snow cap along top rim + icy 4-point sparkle
  2. `christmas` — tilted red Santa hat with bent tail, fluffy white fur brim, and pom-pom
  3. `tet` — golden 5-petal hoa mai + pink hoa đào blossoms
  4. `spring` — dual soft pink sakura blossoms
  5. `summer` — glowing golden sun with 8 rays
  6. `autumn` — 12-point crimson/amber maple leaf
  7. `mid_autumn` — glowing golden crescent moon + tiny star sparkle
  8. `halloween` — tilted purple witch hat with amber band & yellow buckle
  9. `valentine` — glowing rose-pink heart
  10. `womens_day` — pink rose blossom with green leaf
  11. `teachers_day` — golden sunflower with dark brown center
  12. `birthday` — tilted pink party hat with yellow stripe, pom-pom, and confetti dots
  13. `new_year` — dual golden/orange firework sparkles
  14. `hung_kings` — warm amber halo + golden sparkle
  15. `national_day` — crimson disc + 5-point gold star

### UI Placements

1. **Home Header**:
   - **iOS** (`HomeView.swift`): replace the `Circle` + `music.note` SF Symbol next to `Cobham Music` with `CobhamBrandLogo(option: player.selectedAppIcon, occasionId: activeOccasionId, size: 30)`.
   - **Android** (`HomeScreen.kt`): replace the `CircleShape` + `Icons.Rounded.MusicNote` box next to `Cobham Music` with `CobhamBrandLogo(choice = appIconChoice, occasionId = activeOccasionId, size = 32.dp)`.
2. **Settings › App Icon**:
   - **iOS** (`SpotifySyncView.swift` / `AppIconPickerSection`): upgrade the 3-column grid to show all **10 variants** with localized names (`l10n.appIconName(option)`), rendering each tile via `CobhamBrandLogo(option: option, occasionId: activeOccasionId, size: 58)` so the user previews live seasonal accessories right inside the picker (matching Desktop). Move or keep `AppIconOption` & `AppIconPickerSection` cleanly organized.
   - **Android** (`SettingsScreen.kt`): show a live `CobhamBrandLogo` thumbnail (28dp) on the Settings › App Icon row instead of a generic `Icons.Rounded.Apps` badge, and upgrade `AppIconPickerSheet` (scrollable 3-column grid in a `ModalBottomSheet`) to display all **10 variants** with localized names (`L10n.appIconName(choice, lang)`) and live seasonal overlay previews.
3. **About**:
   - **iOS** (`SettingsView.swift` `AboutSettingsPage`): add a centered brand hero header (`CobhamBrandLogo` at 72pt + `"Cobham Music"` + `"vX.Y.Z (build N)"`) at the top of the About page.
   - **Android** (`SettingsScreen.kt` Updates & About section): add a compact brand card row (`CobhamBrandLogo` at 48dp + `"Cobham Music"` + version/engine subtitle) at the top of the Updates & About card.

## File Map & Builder Responsibilities

- **Generator Script (new)**: `scripts/gen-mobile-icons.py` — reproducible Python/Pillow generator producing all iOS assets (10 × 1024px `.appiconset` + 10 × 180px `IconPreview_*` + `Contents.json`), all Android assets (10 × `mipmap-anydpi-v26/ic_launcher*.xml`, 10 × `drawable-nodpi/ic_launcher_bg_*.png`, 10 × `drawable-nodpi/ic_launcher_fg_*.png`, 10 × `mipmap-xxxhdpi/ic_launcher*.png`, 10 × `drawable-nodpi/icon_preview_*.png`), and a side-by-side verification contact sheet against Desktop icons.
- **iOS Assets**:
  - Update existing: `AppIcon.appiconset/AppIcon-1024.png`, `AppIcon{Obsidian,Ocean,Emerald,Gold}.appiconset/icon.png`, `IconPreview_{default,obsidian,ocean,emerald,gold}.imageset/preview.png`.
  - Add new: `AppIcon{Crimson,Pearl,Copper,Aurora,Sunset}.appiconset/{Contents.json,icon.png}`, `IconPreview_{crimson,pearl,copper,aurora,sunset}.imageset/{Contents.json,preview.png}`.
- **iOS Sources**:
  - New: `ios/CobhamMusic/Sources/CobhamBrandLogo.swift`
  - Update: `ios/CobhamMusic/Sources/SpotifySyncView.swift` (10-case `AppIconOption`, localized `AppIconPickerSection` using `CobhamBrandLogo` & `player.selectedAppIcon`), `ios/CobhamMusic/Sources/AudioPlayerManager.swift` (`@Published var selectedAppIcon`), `ios/CobhamMusic/Sources/HomeView.swift`, `ios/CobhamMusic/Sources/SettingsView.swift` (`AboutSettingsPage`), `ios/CobhamMusic/Sources/L10n.swift` (localized names for all 10 icons + `"App Icon"` section title in 4 languages).
- **Android Resources & Manifest**:
  - Update/add: `mipmap-xxxhdpi/ic_launcher*.png` (10 legacy fallbacks), `mipmap-anydpi-v26/ic_launcher*.xml` (10 adaptive icon descriptors), `drawable-nodpi/ic_launcher_{bg,fg}_*.png` (10 adaptive background/foreground pairs), and `drawable-nodpi/icon_preview_*.png` (10 in-app preview bitmaps referenced by `AppIconChoice.previewRes`).
  - Update: `android/app/src/main/AndroidManifest.xml` (add 5 `<activity-alias>` declarations for Crimson, Pearl, Copper, Aurora, Sunset).
- **Android Sources**:
  - New: `android/app/src/main/java/com/cobham/music/ui/CobhamBrandLogo.kt`
  - Update: `android/app/src/main/java/com/cobham/music/core/AppIconManager.kt`, `android/app/src/main/java/com/cobham/music/core/L10n.kt`, `android/app/src/main/java/com/cobham/music/player/PlayerController.kt`, `android/app/src/main/java/com/cobham/music/ui/HomeScreen.kt`, `android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt`.
- **CI Metadata**:
  - Update `.github/workflows/build-ios.yml` (`"5 alternate app icons"` → `"10 alternate app icons"`).

Left to builder:
- Exact padding, stroke widths, and corner-radius tuning in `CobhamBrandLogo` to harmonize with surrounding SwiftUI/Compose typography.
- Verification approach on this Linux host: run `scripts/gen-mobile-icons.py` and visually inspect side-by-side contact sheets against Desktop icons, validate all PNG specs (dimensions, RGB mode, zero alpha on iOS app icons), verify Android compilation (`./gradlew :app:compileDebugKotlin` / `assembleDebug` if Android SDK is installed, or Kotlin syntax/manifest checks), and verify iOS Swift syntax / `project.yml` & `Contents.json` JSON validity.

