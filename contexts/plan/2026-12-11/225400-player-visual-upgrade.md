# Player visual upgrade and immersive Now Playing stage

## Goal

Upgrade Cobham Music's playback presentation across three layers: the bottom player bar, the Spotify-style right panel, and a new full-window immersive Now Playing stage inspired by ytm-rs.

## Upgrades

- Dual-tone cover palette (`src/ui/ambient.rs`): extract primary and secondary hues from opposite regions of the album cover to drive both the subtle app wash and a rich full-window gradient stage.
- Bottom player bar (`src/ui/panels/player_bar.rs` + `src/ui/widgets.rs`):
  - Floating timestamp tooltip above the cursor while hovering/dragging the top seek bar.
  - Animated buffering sweep on the top bar while a track is loading.
  - Subtle cover-art tint blended into the bar background.
  - Active indicator dots under Shuffle and Repeat buttons.
  - Clickable speaker mute/unmute (remembers previous volume).
  - Clickable album cover/title and far-right chevron (`^` / `v`) to open/close the full-window Now Playing stage.
- Right panel (`src/ui/panels/now_playing.rs`): soft shadow behind the cover art, Spotify-style text-over-banner "About the artist" card, ambient-tinted Lyrics preview card, and animated 3-bar equalizer indicator.
- Immersive full-window Now Playing stage (`src/ui/pages/now_playing_full.rs`): dual-tone cover backdrop, oversized shadowed album art on the left, large expressive Lyrics / Up next / Artist tabs on the right, collapsible via chevron or `Escape`.
