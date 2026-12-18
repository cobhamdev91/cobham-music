# Mobile Notifications & Home Screen Widgets Plan (Android & iOS)

Status: Planned (not yet implemented). Scope covers native **Android** and **iOS** notifications and widgets only; Desktop remains focused on the built-in Mini Player Pill/Card.

## Shared Mobile State & Notification Contract

- Define a lightweight, platform-local snapshot schema (`NowPlayingSnapshot`: `video_id`, `title`, `artist`, `artwork_path`, `is_playing`, `is_liked`, `duration_ms`, `position_ms`, `updated_at_ms`, `recent_tracks`) persisted atomically whenever playback state or favorites change.
- Add four-locale i18n keys (`en-US`, `vi-VN`, `zh-CN`, `zh-TW`) in `android/.../core/L10n.kt` and `ios/CobhamMusic/Sources/L10n.swift` for notification channels, widget placeholders, and settings toggles.
- Expose granular user preferences (media custom actions, download progress/completion notifications, sleep timer alerts, seasonal/birthday reminders) with opt-in defaults that respect OS notification permissions.

## Phase 1: Android Enhanced Media3 & Local Notifications

- Extend `android/app/src/main/java/com/cobham/music/player/PlaybackService.kt` with custom `MediaSession` `SessionCommand` buttons (Like/Unlike, Shuffle, Repeat) wired to `PlayerController`, rendered directly in the system Media3 notification and lock screen.
- Introduce `android/app/src/main/java/com/cobham/music/notifications/CobhamNotificationManager.kt` with dedicated notification channels:
  - `cobham_music_playback` (existing low-importance foreground channel).
  - `cobham_music_downloads` (silent progress bar during batch offline downloads + completion/failure summary).
  - `cobham_music_reminders` (optional sleep timer expiry, app update available, and local seasonal/birthday greetings via `WorkManager` / `AlarmManager`).
- Add notification preferences section in `android/app/src/main/java/com/cobham/music/ui/SettingsScreen.kt` with Android 13+ (`POST_NOTIFICATIONS`) permission status and deep-link to system notification settings.

## Phase 2: Android Home Screen Widgets

- Create `android/app/src/main/java/com/cobham/music/widget/` providing two widget sizes (Compact 4×1 / 4×2 transport bar and Medium 4×3 card with album art, Like toggle, Shuffle/Repeat, and tap-to-open Now Playing).
- Prefer lightweight `RemoteViews` `AppWidgetProvider` (or optional Jetpack Glance if APK size budget permits) backed by `PlaybackService` `PendingIntent` actions so widgets stay responsive across launchers without bloating APK size or breaking on OEM ROMs.
- Register widget receivers and XML metadata under `android/app/src/main/AndroidManifest.xml` and `android/app/src/main/res/xml/`, and push widget updates from `PlayerController` on track change, play/pause, and artwork cache ready.

## Phase 3: iOS Local Notifications & Live Activities (Dynamic Island)

- Introduce `ios/CobhamMusic/Sources/NotificationManager.swift` wrapping `UNUserNotificationCenter` for opt-in local notifications (offline download completion, sleep timer finished, local birthday/seasonal greetings, new release/update alerts) without requiring a remote APNs server.
- Add `ActivityKit` support (`CobhamMusicActivityAttributes` + Live Activity / Dynamic Island views) displaying active track artwork, title/artist, live playback progress timer, and interactive playback controls (`AppIntents`, iOS 17+) with graceful fallback to Lock Screen `MPNowPlayingInfoCenter` on iOS 16.
- Add notification & Live Activity toggles in `ios/CobhamMusic/Sources/SettingsView.swift`.

## Phase 4: iOS WidgetKit Extension & Sideloading Strategy

- Add a `CobhamMusicWidgets` `app-extension` target in `ios/project.yml` (XcodeGen) providing `systemSmall` (Now Playing cover + play/pause), `systemMedium` (Now Playing + transport controls or recently played shelf), and Lock Screen `accessoryRectangular` widgets.
- Share `NowPlayingSnapshot` and cached artwork via an App Group container (`group.com.cobham.music`) with a clean fallback path when built without App Groups.
- **Sideloading Constraint (AltStore / SideStore):** Adding an App Extension + App Group consumes extra App IDs under free Apple ID signing limits (10 App IDs / 7 days). Keep the widget extension target toggleable in XcodeGen/CI build profiles so standard sideload IPA builds remain installable on free accounts while signed developer/TestFlight builds include the full WidgetKit + Live Activity extension.

## Reference Repositories (Audited via WorkflowHub MCP Knowledge Graph)

- **Android:** `JoeBuildsThings/frost-music-player` (GPL-3.0, lean Kotlin/Compose/Media3 dual-size widgets), `FossifyOrg/Music-Player` (GPL-3.0, resilient customizable RemoteViews widgets), `Hassan-Ghasemzadeh/kotlin_music_player` (GPL-3.0, Jetpack Glance + Media3), `MetrolistGroup/Metrolist` & `maxrave-dev/SimpMusic` (GPL-3.0, Media3 custom notification actions).
- **iOS:** `muhittincamdali/iOS-Widget-Development-Kit` (MIT, SwiftUI WidgetKit + App Intents + ActivityKit helpers), `BLeeEZ/amperfy` (GPL-3.0, App Intents & playback state sync), `swingmx/ios` (AGPL-3.0 — architectural reference only for XcodeGen `project.yml` widget extension wiring; no code reuse).

