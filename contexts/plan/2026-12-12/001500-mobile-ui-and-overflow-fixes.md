# Mobile UI Redesign & Cross-Platform Content Overflow Fixes

## Goal

1. Redesign the native iOS SwiftUI app (`ios/CobhamMusic/Sources/`) into a polished mobile music player (Home/Explore with mood chips & Quick Picks, Browse album/artist/playlist pages, Search with filter chips, Downloads library, Settings with EN/VI localization, responsive NowPlayingSheet with dual-tone ambient backdrop, synced lyrics & Up Next queue, and overlap-free MiniPlayerBar).
2. Fix all content overflow and clipping edge cases across both iOS and Desktop (`egui`).

## Overflow Audit & Fixes

- **Desktop (`egui`)**:
  - `src/ui/panels/player_bar.rs`: clamp `left/mid/right` rects strictly within `full`, clip each zone, and adaptively hide/shrink time & volume slider when `right_w` narrows so controls never collide at `760px` width.
  - `src/ui/panels/now_playing.rs`: cap header label width before right-aligned Expand/Close icons so long titles never push buttons off-screen.
  - `src/ui/pages/feed.rs`: bound shelf title width next to `Play all` button so long titles truncate cleanly.
  - `src/ui/panels/top_bar.rs`: clamp search pill width cleanly so avatar never clips on narrow viewports.
  - `src/ui/panels/eq_modal.rs`: clamp modal size to viewport dimensions.
- **iOS (`SwiftUI`)**:
  - Replace hardcoded `.padding(.bottom, 54)` `ZStack` overlay (which overlapped the iOS Tab Bar on Face ID iPhones) with a deterministic `VStack(spacing: 0)` layout containing tab content, docked `MiniPlayerBar`, and custom safe-area bottom `MobileTabBar` — zero overlap on iPhone SE, Dynamic Island, iPad, portrait, and landscape, and zero hidden bottom rows in lists.
  - Replace hardcoded `280x280` artwork & `maxHeight: 320` lyrics in `NowPlayingSheet` with `GeometryReader`-driven responsive sizing + automatic 2-column landscape layout.
  - Wrap all `AsyncImage` views in `CoverArtwork` with `.clipped().clipShape(...).contentShape(...)` to prevent image layout bleed.
  - Enforce `.lineLimit(1).truncationMode(.tail)` + `.layoutPriority(1)` on title stacks and `.fixedSize(horizontal: true, vertical: false)` on durations/badges so long Vietnamese titles never push buttons off the trailing edge.
