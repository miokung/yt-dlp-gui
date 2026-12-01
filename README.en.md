# yt-dlp GUI

[ภาษาไทย](README.md) | **English**

A simple Windows app for downloading video and audio, powered by [yt-dlp](https://github.com/yt-dlp/yt-dlp).
Paste a link, add it to the queue, and wait. No command line needed.

> This is an unofficial GUI. It is not affiliated with the yt-dlp project.

## Features

- Paste many links at once (one per line)
- Choose the download folder; the app remembers the last one
- Simple quality presets: best video / 1080p / 720p / MP3 audio
- Download queue with **drag-and-drop reordering**, kept across restarts
- Start/pause each item, or everything at once
- **Resume where it left off** after a pause, a dropped connection, or closing the app
- Automatic retry when the connection drops
- Playlist links expand into one queue item per video
- Optional subtitles, embedded into the file (toggle and languages in Settings)
- Picks up copied links from the clipboard when you switch back to the app
- Windows notification when a download finishes, plus a button to open its folder
- Update yt-dlp from inside the app
- Thai / English interface

## Install

1. Download `yt-dlp-GUI_x.y.z_x64-setup.exe` from the [Releases](../../releases) page
2. Run the installer. If Windows warns you, see [Windows blocks the installer](#windows-blocks-the-installer) below
3. On first launch, click **Download** to fetch yt-dlp and FFmpeg (about 100 MB, once)

Requires Windows 10 or 11 (64-bit).

### Windows blocks the installer

The installer is not code-signed yet and has few downloads so far, so Windows SmartScreen
shows a blue "Windows protected your PC" screen the first time you run it.
The file is safe: all of its source is in this repo, and you can compare its SHA-256 with the Releases page.

Use any one of these:

- Click **More info**, then **Run anyway**
- Right-click the file → **Properties** → tick **Unblock** → **OK**, then run it again
- In PowerShell, run (change the file name to match the version you downloaded):

  ```powershell
  Unblock-File "$env:USERPROFILE\Downloads\yt-dlp-GUI_x.y.z_x64-setup.exe"
  ```

If the message says **Smart App Control** blocked the file and there is no Run anyway button,
that is a different feature. It cannot allow single files; you can only turn it off for the whole system,
and once it is off you cannot turn it back on without reinstalling Windows. We do not recommend turning it off for this app.

## Usage

1. Copy a video link and paste it into the box at the top
2. Pick a folder and a quality
3. Click **Add to queue**; downloading starts automatically
4. Drag the ⋮⋮ handle on the left of an item to reorder
5. Click ⏸ to pause and ▶ to resume from the same point

If a site stops working, try **Settings → Update yt-dlp** first. Video sites change often, and new yt-dlp releases usually fix it.

## Where the app keeps its files

`%APPDATA%\io.github.ytdlpgui\`

- `bin\` — yt-dlp.exe, ffmpeg.exe, ffprobe.exe
- `queue.json` — the download queue
- `settings.json` — settings

## Build from source

Requirements:

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 20 or newer
- Visual Studio Build Tools with the "Desktop development with C++" workload
- WebView2 (already included in Windows 10/11)

```powershell
npm install
npm run tauri dev      # run in development mode
npm run tauri build    # build the .exe installer
```

The installer is written to `src-tauri/target/release/bundle/nsis/`.

Run the Rust tests:

```powershell
cd src-tauri
cargo test
```

### Project layout

- `src/` — UI (React + TypeScript)
- `src-tauri/src/` — backend (Rust): queue, running yt-dlp, parsing progress, downloading yt-dlp/FFmpeg

The app does not modify or bundle yt-dlp's code. It runs `yt-dlp.exe` as a separate program and reads progress from its output.

## Credits

This app exists thanks to these open source projects:

- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — the heart of this app; every download is done by yt-dlp.
  Many thanks to the yt-dlp maintainers and contributors for their continuous work (license: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE))
- **[FFmpeg](https://ffmpeg.org/)** — merges video/audio and converts to MP3 (builds from [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds))
- **[Tauri](https://tauri.app/)** — desktop app framework
- **[dnd kit](https://dndkit.com/)** — drag-and-drop queue

yt-dlp and FFmpeg are not bundled with the installer. The app downloads them from their official GitHub releases on first launch.

## Notes

- You are responsible for respecting copyright and the terms of service of the sites you download from. Only download content you have the right to.
- Some live streams cannot be resumed.
- This version supports Windows only.

## License

[MIT](LICENSE)
