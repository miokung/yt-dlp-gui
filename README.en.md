# yt-dlp GUI

[ภาษาไทย](README.md) | **English**

A simple Windows and macOS app for downloading video and audio, powered by [yt-dlp](https://github.com/yt-dlp/yt-dlp).
Paste a link, add it to the queue, and wait. No command line needed.

> This is an unofficial GUI. It is not affiliated with the yt-dlp project.

## Features

- Paste many links at once (one per line)
- Choose the download folder; the app remembers the last one
- Simple quality presets: best video / 8K / 4K / 2K / 1080p / 720p / MP3 audio (2K and above show a file size and free space warning)
- Download queue with **drag-and-drop reordering**, kept across restarts
- Start/pause each item, or everything at once
- **Resume where it left off** after a pause, a dropped connection, or closing the app
- Optional **small file** mode that picks AV1/VP9 instead of H.264, without re-encoding (older devices may not play it; for H.265, convert the file yourself)
- Automatic retry when the connection drops
- Playlist links expand into one queue item per video
- Optional subtitles, embedded into the file (toggle and languages in Settings)
- Picks up copied links from the clipboard when you switch back to the app
- Notification when a download finishes, plus a button to open its folder
- Check for and install yt-dlp updates from inside the app
- Thai / English interface

## Install

On a Mac, see [macOS](#macos) below.

For Windows, the [Releases](../../releases) page has two downloads. Both are 64-bit (x64).

**Installer** — `yt-dlp-GUI_x.y.z_x64-setup.exe` (about 3 MB)

1. Run the installer. Windows asks for administrator rights because the app installs to `C:\Program Files\yt-dlp GUI`.
   If Windows warns you, see [Windows blocks the installer](#windows-blocks-the-installer) below
2. On first launch, click **Download** to fetch yt-dlp and FFmpeg (about 100 MB, once)

Versions before 0.2.0 installed per user. The new installer removes that copy for you; your queue and settings are kept.

**Portable** — `yt-dlp-GUI_x.y.z_x64-portable.zip` (about 155 MB)

1. Extract the zip anywhere you can write to, such as the Desktop or a USB drive (not Program Files)
2. Run `yt-dlp-GUI.exe`. yt-dlp and FFmpeg are included, so there is nothing to install or download

Everything is kept in the `data` folder next to the app. Do not delete `portable.txt`; the app uses it to know it is portable.

Requires Windows 10 or 11 (64-bit) with the Microsoft Edge WebView2 Runtime (included in Windows 11).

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

### macOS

Requires macOS 12 or newer. For now you need to build it yourself (see [Build from source](#build-from-source)).

1. Open the `.dmg` and drag the app to Applications
2. On first launch, click **Download** to fetch yt-dlp and FFmpeg (about 80 MB, once)

The app is not notarized by Apple. If you copy it to another Mac and macOS blocks it,
open **System Settings → Privacy & Security** and click **Open Anyway**.

## Usage

1. Copy a video link and paste it into the box at the top
2. Pick a folder and a quality
3. Click **Add to queue**; downloading starts automatically
4. Drag the ⋮⋮ handle on the left of an item to reorder
5. Click ⏸ to pause and ▶ to resume from the same point

If a site stops working, open **Settings** first and click **Update** if a new yt-dlp version is listed. Video sites change often, and new yt-dlp releases usually fix it.

## Where the app keeps its files

- Installed: `%APPDATA%\io.github.ytdlpgui\`
- Portable: the `data\` folder next to `yt-dlp-GUI.exe`
- macOS: `~/Library/Application Support/io.github.ytdlpgui/`

Inside:

- `bin\` — yt-dlp, ffmpeg, ffprobe
- `queue.json` — the download queue
- `settings.json` — settings

## Build from source

Requirements:

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 20 or newer
- Windows: Visual Studio Build Tools with the "Desktop development with C++" workload, and WebView2 (already included in Windows 10/11)
- macOS: Xcode 26 or newer (it builds the light/dark icon)

```powershell
npm install
npm run tauri dev      # run in development mode
npm run tauri build    # build the .exe installer or the .dmg
```

The installer is written to `src-tauri/target/release/bundle/nsis/` (Windows) or `bundle/dmg/` (macOS).
On macOS the app is built for the chip of the Mac you build on (Apple Silicon or Intel).

Build the portable zip (run it after `npm run tauri build`; the script downloads yt-dlp and FFmpeg and adds them):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

The zip is written to `src-tauri/target/release/bundle/portable/`.

Run the Rust tests:

```powershell
cd src-tauri
cargo test
```

### Project layout

- `src/` — UI (React + TypeScript)
- `src-tauri/src/` — backend (Rust): queue, running yt-dlp, parsing progress, downloading yt-dlp/FFmpeg

For every library and tool, its version and what it is for, see [docs/TECH.md](docs/TECH.md) (in Thai). Rust 1.100 or newer is required.

The app does not modify or bundle yt-dlp's code. It runs yt-dlp as a separate program and reads progress from its output.

## Credits

This app exists thanks to these open source projects:

- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — the heart of this app; every download is done by yt-dlp.
  Many thanks to the yt-dlp maintainers and contributors for their continuous work (license: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE))
- **[FFmpeg](https://ffmpeg.org/)** — merges video/audio and converts to MP3 (Windows builds from [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds), macOS builds from [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static))
- **[Tauri](https://tauri.app/)** — desktop app framework
- **[dnd kit](https://dndkit.com/)** — drag-and-drop queue

yt-dlp and FFmpeg are not bundled with the installer. The app downloads them from the GitHub releases of the projects above on first launch.
The portable zip includes the unmodified official files from both projects. This FFmpeg build is licensed under the GPL v3;
see `THIRD-PARTY-NOTICES.txt` in the zip for details and where to get the source.

## Notes

- You are responsible for respecting copyright and the terms of service of the sites you download from. Only download content you have the right to.
- Some live streams cannot be resumed.
- Supports Windows and macOS.

## License

[MIT](LICENSE)
