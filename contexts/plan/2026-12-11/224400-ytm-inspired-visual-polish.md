# Visual polish inspired by ytm-rs

## Goal

Elevate Cobham Music's visual craft to match modern native music apps like ytm-rs while keeping the Spotify-style right Now Playing panel and adhering to AGENTS.md engineering standards.

## Key Visual Changes

- Real font weights: load system Noto Sans Regular, Medium, SemiBold, and Bold into dedicated font families instead of relying on egui's faux-bold.
- Ambient gradient backdrop (`src/ui/ambient.rs`): GPU vertex-colored gradient mesh tinted from the playing track's album art (or warm charcoal-slate when idle), fading smoothly into deep `#0b0b0d`.
- Borderless translucent surfaces: replace opaque grey boxes and heavy 1px borders with soft translucent fills (`rgba(255,255,255,0.06..0.12)`).
- Custom player bar: razor-thin full-width seek bar along the top edge (thickens with circular thumb on hover/drag), single-row 68px transport bar, custom slim volume slider, Autoplay moved to Queue / Up Next.
- Global top bar (`src/ui/panels/top_bar.rs`): back/refresh buttons, translucent pill search box accessible from any page, and top-right account/sign-in button.
- Slim sidebar: clean Home / Explore / Liked songs / Queue nav, subtle "Sign in to see your playlists" + compact pill button (or user playlists when signed in), Settings pinned to bottom.
- Home & Explore (`src/ui/pages/feed.rs`): remove the bulky sign-in banner; render song shelves as a dense 4-row multi-column Quick Picks grid with hover play overlays; render album/playlist carousels as borderless artwork cards with hover play badges.
- Right Now Playing panel: collapses while idle so Home fills the window, opens automatically once playback starts (when enabled and window width allows).
