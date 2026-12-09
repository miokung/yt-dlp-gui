# yt-dlp GUI

[ภาษาไทย](README.md) | **English**

A simple Windows app for downloading video and audio, powered by [yt-dlp](https://github.com/yt-dlp/yt-dlp).
Paste a link, add it to the queue, and wait. No command line needed.

> This is an unofficial GUI. It is not affiliated with the yt-dlp project.

## Features

- Paste many links at once (one per line)
- Choose the download folder; the app remembers the last one
- Simple quality presets: best video / 8K / 4K / 2K / 1080p / 720p / MP3 audio (2K and above show a file size and free space warning)
- Download queue with **drag-and-drop reordering**, kept across restarts
- Start/pause each item, or everything at once
- **Resume where it left off** after a pause, a dropped connection, or closing the app
- Automatic retry when the connection drops
- Playlist links expand into one queue item per video
- Optional subtitles, embedded into the file (toggle and languages in Settings)
- Picks up copied links from the clipboard when you switch back to the app
- Windows notification when a download finishes, plus a button to open its folder
- Checks for updates by itself (at launch and every 6 hours). The app updates itself in one click and shows what's new from GitHub Releases
- Updates yt-dlp and FFmpeg by itself when nothing is downloading (can be turned off in the **Updates** window)
- Downloads videos and reels from **Facebook, Instagram, TikTok and X (Twitter)**. When a site wants a login or blocks bots, send the link from your browser with the extension instead ([see below](#facebook-instagram-tiktok-and-x))
- Thai / English interface

## Install

The [Releases](../../releases) page has two downloads. Both are 64-bit (x64).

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

## Usage

1. Copy a video link and paste it into the box at the top
2. Pick a folder and a quality
3. Click **Add to queue**; downloading starts automatically
4. Drag the ⋮⋮ handle on the left of an item to reorder
5. Click ⏸ to pause and ▶ to resume from the same point

If a site stops working, try **Updates → Update** on the yt-dlp row first. Video sites change often, and new yt-dlp releases usually fix it.

## Facebook, Instagram, TikTok and X

Paste post, video or reel links like any other site, for example `facebook.com/reel/...`, `instagram.com/reel/...`, `tiktok.com/@.../video/...`, `x.com/.../status/...`

If an item fails because the site wants a login or blocked the app as a bot (common with Instagram and non-public posts), send the link from your browser instead.
The extension sends the link together with your login (cookies) on that site, and the app downloads it. The app never opens a browser itself.

Install the extension (Chrome / Edge) once:

1. In the app, open **Settings → Browser extension** and click **Open extension folder**
2. In the browser, open `chrome://extensions` (Edge: `edge://extensions`) and turn on **Developer mode**
3. Click **Load unpacked** and pick the folder from step 1
4. Click the yt-dlp GUI icon in the browser toolbar and paste the **pairing code** from the app's settings

Use: open the video page on a site where you are logged in, click the extension icon → **Send to the app**, or right-click a link or video → **Download with yt-dlp GUI**

Security:

- The extension reads cookies of these 4 sites only, and sends only the cookies of the site the link is from. Links to other sites are sent as a plain URL
- It only talks to the app on this computer (`127.0.0.1:47813`) and needs the pairing code. Web pages cannot call the app
- The app keeps those logins in `cookies\` in its data folder and uses them only for links to the same site. Delete them in **Settings → Browser extension → Delete all**
- Cookies are your login: do not share the app's data folder

## Where the app keeps its files

- Installed: `%APPDATA%\io.github.ytdlpgui\`
- Portable: the `data\` folder next to `yt-dlp-GUI.exe`

Inside:

- `bin\` — yt-dlp.exe, ffmpeg.exe, ffprobe.exe
- `queue.json` — the download queue
- `settings.json` — settings
- `cookies\` — logins received from the browser extension (if you use it)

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

The app does not modify or bundle yt-dlp's code. It runs `yt-dlp.exe` as a separate program and reads progress from its output.

## Credits

This app exists thanks to these open source projects:

- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — the heart of this app; every download is done by yt-dlp.
  Many thanks to the yt-dlp maintainers and contributors for their continuous work (license: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE))
- **[FFmpeg](https://ffmpeg.org/)** — merges video/audio and converts to MP3 (builds from [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds))
- **[Tauri](https://tauri.app/)** — desktop app framework
- **[dnd kit](https://dndkit.com/)** — drag-and-drop queue

yt-dlp and FFmpeg are not bundled with the installer. The app downloads them from their official GitHub releases on first launch.
The portable zip includes the unmodified official files from both projects. This FFmpeg build is licensed under the GPL v3;
see `THIRD-PARTY-NOTICES.txt` in the zip for details and where to get the source.

## Notes

- You are responsible for respecting copyright and the terms of service of the sites you download from. Only download content you have the right to.
- Some live streams cannot be resumed.
- This version supports Windows only.

## License

[MIT](LICENSE)
