**Cobham Music** is a lightweight native YouTube Music desktop client built from scratch in **Rust** (`egui` + `symphonia` + `rodio`) with no embedded browser, keeping startup instant and memory/CPU usage minimal.

### Highlights
- **Home & Explore feeds**: instant discovery mixes, mood filters, trending shelves, and 1-click browser cookie sign-in (Linux, macOS, Windows) with full paginated playlists and Liked songs.
- **Time-synced running lyrics**: LRC lyrics from LRCLIB with YouTube Music fallback, local disk caching, per-track timing offset (`±0.2s`), and click-to-seek on any line.
- **Fullscreen Now Playing & Mini Player**: immersive dual-tone album-art backdrop (`F11`), Spotify-style right Now Playing panel, and Always-On-Top Mini Player (`Ctrl+M`).
- **6-band Parametric EQ & Playback Controls**: live RBJ biquad DSP with 8 presets, automatic `loudnessDb` volume normalization, `0.75x–2.0x` playback speed, and sleep timer.
- **Offline Downloads & Session Resume**: instant zero-network offline library inside Cobham Hub's managed data folder, Fisher-Yates shuffle with prefetch, automatic queue resume, and Linux MPRIS2 media keys.
