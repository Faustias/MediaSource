# MediaSource

**MediaSource** is a lightweight, portable desktop Hub & Launcher built with **Rust + Tauri v2** for all your media overlays and real-time social watch/listen apps.

## Included & Planned Services

- **TikTok Scroller & DoomScroll PiP** (`Available`) - Zero-lag TikTok collection viewer with borderless Rust PiP, Lock & Dynamic Opacity, Grid View, Photo Carousels, and TikTok Account sync.
- **YouTube PiP & Feed** (`Coming Soon`) - Borderless YouTube PiP overlay with embedded feed, search, Lock mode, and global hotkeys.
- **Watch Together** (`Coming Soon`) - Real-time synchronized movies & TV series watch parties with a friend.
- **Listen Together** (`Coming Soon`) - Real-time synchronized music listening with a friend and shared queue.

## Features

- **Portable Architecture** - Stores installed services in a local `apps/` folder next to `MediaSource.exe` and automatically detects an existing sibling `../TikTokScroller` installation.
- **First-Run Welcome Installer** - Greets new users and lets them install available services with one click.
- **Built-in Updater & Environment Manager** - Check for updates across services, install/update Node.js & yt-dlp via `winget`, and open app folders directly.
- **Custom Dark Titlebar** - Frameless Windows 11 rounded-corner dark UI with EN / RU language switcher.

## Building

Push to GitHub and GitHub Actions (`.github/workflows/build.yml`) will automatically build `MediaSource.exe` and publish it to Releases, or build locally with Rust installed:

```bat
cd src-tauri
cargo build --release
```
