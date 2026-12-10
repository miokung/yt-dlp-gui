# Builds the portable zip: the app exe plus yt-dlp and FFmpeg, no install needed.
# Run `npm run tauri build` first, then:  powershell -File scripts\build-portable.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content (Join-Path $root 'package.json') -Raw | ConvertFrom-Json).version
$release = Join-Path $root 'src-tauri\target\release'
$exe = Join-Path $release 'yt-dlp-gui.exe'
if (-not (Test-Path $exe)) { throw "Missing $exe. Run 'npm run tauri build' first." }

$name = "yt-dlp-GUI_${version}_x64-portable"
$out = Join-Path $release 'bundle\portable'
$stage = Join-Path $out 'yt-dlp-GUI'
$cache = Join-Path $out 'cache'
$zip = Join-Path $out "$name.zip"

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
if (Test-Path $zip) { Remove-Item $zip -Force }
$bin = Join-Path $stage 'data\bin'
New-Item -ItemType Directory -Force $bin, $cache | Out-Null

$ytdlp = Join-Path $cache 'yt-dlp.exe'
$ffzip = Join-Path $cache 'ffmpeg.zip'
$ffdir = Join-Path $cache 'ffmpeg'

Write-Host 'Downloading yt-dlp...'
Invoke-WebRequest 'https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe' -OutFile $ytdlp -UseBasicParsing
Write-Host 'Downloading FFmpeg...'
Invoke-WebRequest 'https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip' -OutFile $ffzip -UseBasicParsing
if (Test-Path $ffdir) { Remove-Item $ffdir -Recurse -Force }
Expand-Archive $ffzip -DestinationPath $ffdir
$ff = Get-ChildItem $ffdir -Directory | Select-Object -First 1

Copy-Item $exe (Join-Path $stage 'yt-dlp-GUI.exe')
Copy-Item $ytdlp $bin
Copy-Item (Join-Path $ff.FullName 'bin\ffmpeg.exe'), (Join-Path $ff.FullName 'bin\ffprobe.exe') $bin
Copy-Item (Join-Path $ff.FullName 'LICENSE.txt') (Join-Path $bin 'FFmpeg-LICENSE.txt')
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
# The browser extension, loaded with "Load unpacked" from Settings → Browser extension.
Copy-Item (Join-Path $root 'extension') (Join-Path $stage 'extension') -Recurse

# The marker file that switches the app to portable mode.
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $stage 'portable.txt'), @"
yt-dlp GUI $version - portable

Run yt-dlp-GUI.exe. Nothing is installed.
Settings, the queue, yt-dlp and FFmpeg are kept in the "data" folder next to it.
Keep this file: without it the app stores its data in %APPDATA% instead.
Put the folder somewhere you can write to (not Program Files).
Needs Windows 10 or 11 (64-bit) with the Microsoft Edge WebView2 Runtime.
"@, $utf8)

[IO.File]::WriteAllText((Join-Path $stage 'THIRD-PARTY-NOTICES.txt'), @"
This package includes unmodified third-party programs in data\bin:

yt-dlp (yt-dlp.exe)
  https://github.com/yt-dlp/yt-dlp
  The Unlicense. The Windows exe bundles other components under their own
  licenses; see the yt-dlp repository and its release notes for details.

FFmpeg (ffmpeg.exe, ffprobe.exe)
  https://ffmpeg.org/
  Built by https://github.com/yt-dlp/FFmpeg-Builds (win64-gpl), licensed under
  the GNU GPL version 3. License text: data\bin\FFmpeg-LICENSE.txt
  Source code and build scripts: https://github.com/yt-dlp/FFmpeg-Builds

yt-dlp GUI itself is MIT licensed (LICENSE.txt) and is not affiliated with
the yt-dlp or FFmpeg projects.
"@, $utf8)

Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash
Write-Host "$zip"
Write-Host ("{0:N1} MB  SHA-256 {1}" -f ((Get-Item $zip).Length / 1MB), $hash)
