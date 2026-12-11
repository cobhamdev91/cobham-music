# Home feed, Explore, and browser sign-in

## Goal

Start Cobham Music directly on a populated Home feed (works signed out and personalizes when signed in), add an Explore page, display user playlists in the sidebar, and provide an in-app Sign-in flow (one-click browser cookie import via `yt-dlp` plus manual cookie fallback) with visible account status and sign-out.

## API Extensions

- Pass the active locale (`en`/`vi`) as InnerTube `hl` so shelf titles and mood chips match the UI language.
- `Client::home(mood_params)` (`browse` `FEmusic_home`) and `Client::explore()` (`browse` `FEmusic_explore`) return `Feed { chips, shelves }`, parsing both `musicResponsiveListItemRenderer` song shelves and `musicTwoRowItemRenderer` card shelves.
- `Client::account()` (`account/account_menu`) parses `activeAccountHeaderRenderer` (`name`, `handle`, `avatar`).
- `Client::library_playlists()` (`browse` `FEmusic_liked_playlists`) parses user playlists for the sidebar.

## Sign-in Architecture (`src/auth.rs`)

- Detects installed browsers (Firefox, Cốc Cốc, Brave, Chrome, Chromium, Edge, Vivaldi, Opera) from standard user profile directories.
- Imports cookies via `yt-dlp --cookies-from-browser <spec> --cookies <private_tmp_file>` into a `0600` file inside the user cache directory with an RAII drop guard that deletes the file immediately after reading.
- Pure `parse_netscape_youtube_cookies` extracts only `.youtube.com` / `music.youtube.com` non-expired cookies and verifies `SAPISID` / `__Secure-3PAPISID` presence before saving.
- Signing out clears the saved cookie, browser `ytdlp_args`, cached account info, playlists and liked state.

## UI Additions

- Default landing page changes from Search to Home (unless `--search` CLI flag is passed).
- Sidebar adds Home, Explore, "Your playlists" (when signed in), and an Account / Sign-in footer.
- `src/ui/pages/feed.rs` renders mood chips, playable song shelves and horizontally scrollable card shelves.
- `src/ui/panels/sign_in_modal.rs` provides the in-app Sign-in modal (browser picker + manual cookie tab).
