# Cobham Music

A lightweight native YouTube Music client written in Go, inspired by
[ytm-rs](https://github.com/cobhamdev91/ytm-rs). The UI is drawn with
[Gio](https://gioui.org) (immediate mode, no embedded browser).

## Features (MVP)

- Search songs, videos, albums, artists, playlists
- Open albums / artist pages / playlists, "Play all"
- Queue: play next, add to queue, jump, remove, clear
- Autoplay: when the queue ends, YouTube's "Up next" radio is appended
- Play / pause / previous / next, seek bar, volume
- Optional sign-in by pasting your browser cookie → Liked songs

## How it works

```
Gio UI ──► internal/ytm (InnerTube JSON API: search, browse, next)
       └─► internal/player
              yt-dlp -j  → audio stream URL (cached ~3 h, reused for seeking)
              ffmpeg     → decode to 48 kHz s16le PCM (seek = restart with -ss)
              oto        → sound card
```

## Requirements

- Go 1.24+
- `yt-dlp` and `ffmpeg` on `PATH` (yt-dlp works best with a JS runtime: deno or node)
- Linux build deps for Gio + oto. Fedora:

  ```sh
  sudo dnf install gcc pkg-config wayland-devel libX11-devel libxkbcommon-x11-devel \
      mesa-libGLES-devel mesa-libEGL-devel libXcursor-devel libXfixes-devel \
      vulkan-headers alsa-lib-devel
  ```

  Debian/Ubuntu:

  ```sh
  sudo apt install gcc pkg-config libwayland-dev libx11-dev libx11-xcb-dev \
      libxkbcommon-x11-dev libgles2-mesa-dev libegl1-mesa-dev libffi-dev \
      libxcursor-dev libvulkan-dev libasound2-dev
  ```

## Build & run

```sh
go build -o cobham-music . && ./cobham-music
# Windows (cross-compile, no cgo needed):
GOOS=windows go build -ldflags="-H windowsgui -s -w" -o dist/cobham-music.exe .
```

Debug CLI for the API layer:

```sh
go run ./cmd/ytmcli search "query" albums
go run ./cmd/ytmcli browse MPREb_xxx
go run ./cmd/ytmcli radio VIDEO_ID
```

## Signing in

Settings → paste the `Cookie` request header from a signed-in
music.youtube.com tab (DevTools › Network). It is saved to
`~/.config/cobham-music/config.json` with mode 0600.

## Roadmap

Library pages (playlists, albums, history), lyrics, MPRIS / media keys,
system tray, downloads, gapless/crossfade, themes.
