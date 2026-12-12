**Cobham Music** is a lightweight native YouTube Music desktop client built from scratch in **Rust** (`egui` + `symphonia` + `rodio`) with no embedded browser, keeping startup instant and memory/CPU usage minimal.

### Highlights
- **Home & Explore feeds**: instant discovery mixes, mood filters, trending shelves, and 1-click browser cookie sign-in (Linux, macOS, Windows) with full paginated playlists and Liked songs.
- **Synced Lyrics, Translation & Romanization**: LRC lyrics from LRCLIB with YouTube Music fallback, cached multi-language translations & romanization, per-track timing offset (`±0.2s`), and click-to-seek on any line.
- **Artist Pages, Related & Mini Player**: rich artist profiles (Top songs, discography shelves, biography, Related tracks), immersive Now Playing (`F11`), and a resizable Always-On-Top Mini Player (`Ctrl+M`).
- **6-band Parametric EQ & Playback Controls**: live RBJ biquad DSP with 8 presets, automatic `loudnessDb` volume normalization, `0.75x–2.0x` playback speed, and sleep timer.
- **Live Offline Downloads & Session Resume**: real-time download progress (`%`, MB, cancel/retry), zero-network offline library inside Cobham Hub's managed data folder, Fisher-Yates shuffle with prefetch, automatic queue resume, and Linux MPRIS2 media keys.
