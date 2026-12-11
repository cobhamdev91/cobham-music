**Cobham Music** is a lightweight native YouTube Music desktop client built from scratch in **Rust** (`egui` + `symphonia` + `rodio`) with no embedded browser, keeping startup instant and memory/CPU usage minimal.

### Highlights
- **Home & Explore feeds**: instant discovery mixes, mood filters, trending shelves, and 1-click browser cookie sign-in for personal playlists and Liked songs.
- **Time-synced running lyrics**: LRC lyrics from LRCLIB with automatic YouTube Music fallback, live active-line highlight, and click-to-seek on any line.
- **Fullscreen Now Playing & Mini Player**: immersive dual-tone album-art backdrop (`F11`), Spotify-style right Now Playing panel, and Always-On-Top Mini Player (`Ctrl+M`).
- **Real-time 6-band Parametric Equalizer**: live RBJ biquad DSP with 8 presets, frequency-response graph, and zero-restart updates.
- **Audio Quality, Offline Downloads & MPRIS2**: selectable AAC quality tiers, instant zero-network offline library stored inside Cobham Hub's managed data folder, and native Linux MPRIS2 media-key integration.
