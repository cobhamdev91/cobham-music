# Minimal redesign with Now Playing panel

## Goal

Bring Cobham Music in line with the engineering standards in AGENTS.md and implement the approved "Minimal" mockup with a Spotify-style right panel (Now playing / Up next / Lyrics), after fixing the constant-repaint CPU bug.

## Repaint Bug

On KDE Wayland the compositor sends `Ime(Disabled)` every frame while a text field exists; egui treats any event as a reason to repaint immediately, so the UI redrew at ~180 fps (12–25% CPU of one core). Fix: an input filter in `raw_input_hook` drops IME enable/disable events that do not change the IME state. Pure function, unit-tested.

## Standards Mapping

- SSOT: user-facing copy in `src/i18n/` (typed `Text` enum, exhaustive `match` per language, so a missing translation fails to compile); colors and layout metrics in `src/ui/theme.rs`; InnerTube constants stay in `src/api/`.
- i18n: English and Vietnamese; language in Settings, default from the system locale. Core layers return structured errors (`ApiError`, `PlayError`) that the UI translates.
- SOLID / testability: `Player` depends on two narrow traits (`AudioOutput`, `TrackSource`) so queue advance, autoplay and error paths are unit-tested with fakes.
- Feature slices under `src/ui/`: `pages/` (search, library, queue, settings), `panels/` (sidebar, player bar, now playing), `widgets/` (presentational only, no player or API access).
- Errors: no silently ignored results; failures are logged or shown.

## UI Design

- Minimal dark theme (#111 background, soft coral accent), vector icons from Phosphor (egui icon font), Noto Sans from the system for Vietnamese.
- Right panel: resizable, toggled from the player bar, remembered in config, auto-hidden below ~1100 px window width. Tabs: Now playing (large cover, like, artist card, next in queue, lyrics preview), Up next (queue), Lyrics (full text).
- Player bar: shuffle, repeat (off/all/one), like, panel toggle, volume.
- Song rows: track number, equalizer mark on the playing row.

## Data Needed

- Artist id on items (from byline runs), artist card from `browse(artist_id)` header.
- Lyrics: `next` → lyrics tab browse id → `browse` → description shelf.
- Like: `like/like` and `like/removelike` (signed-in only).

## Out of Scope (next iteration)

Home page shelves and "Your playlists" sidebar section (need carousel parsing and sign-in flows); Glass theme option; timed lyrics.
