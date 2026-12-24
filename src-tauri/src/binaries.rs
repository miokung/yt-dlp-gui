//! Downloads yt-dlp and ffmpeg into the app data folder on first run.
//! They live outside Program Files so yt-dlp can be updated without
//! administrator rights.
//! The portable zip ships them already, so this step is skipped there.

use crate::queue::Core;
use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::Emitter;
use tokio::io::AsyncWriteExt;

const YTDLP_LATEST: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest";
#[cfg(not(target_os = "macos"))]
const YTDLP_FILE: &str = "yt-dlp.exe";
#[cfg(not(target_os = "macos"))]
const FFMPEG_URL: &str =
    "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip";

/// Universal binary (Apple Silicon and Intel).
#[cfg(target_os = "macos")]
const YTDLP_FILE: &str = "yt-dlp_macos";

/// yt-dlp/FFmpeg-Builds has no macOS build, so these come from a third party.
/// The release is pinned and each file is checked against its SHA-256.
#[cfg(target_os = "macos")]
const FFMPEG_BASE_URL: &str = "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1";
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const FFMPEG_FILES: [(&str, &str, &str); 2] = [
    (
        "ffmpeg",
        "ffmpeg-darwin-arm64.gz",
        "8923876afa8db5585022d7860ec7e589af192f441c56793971276d450ed3bbfa",
    ),
    (
        "ffprobe",
        "ffprobe-darwin-arm64.gz",
        "d986a8ec7b030899fe66a8a288ed809a3543338705a3ce178cfb85869c5d80be",
    ),
];
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const FFMPEG_FILES: [(&str, &str, &str); 2] = [
    (
        "ffmpeg",
        "ffmpeg-darwin-x64.gz",
        "929b375c1182d956c51f7ac25e0b2b0411fb01f6f407aa15c9758efeb4242106",
    ),
    (
        "ffprobe",
        "ffprobe-darwin-x64.gz",
        "d4da574d6e2e197bd259b47d69cf262df9e312af24ad960444f6d806d3d4c186",
    ),
];

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SetupProgress {
    /// "yt-dlp", "ffmpeg" or "all".
    file: &'static str,
    /// "download", "extract" or "done".
    phase: &'static str,
    downloaded: u64,
    total: Option<u64>,
}

fn emit(core: &Core, file: &'static str, phase: &'static str, downloaded: u64, total: Option<u64>) {
    let _ = core.app.emit(
        "setup-progress",
        SetupProgress {
            file,
            phase,
            downloaded,
            total,
        },
    );
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("yt-dlp-gui")
        .connect_timeout(Duration::from_secs(30))
        // Fail instead of hanging forever when the download stalls.
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

/// The newest yt-dlp version. `releases/latest` redirects to `releases/tag/<version>`,
/// which avoids the hourly limit of the GitHub API.
pub async fn latest_ytdlp() -> Result<String, String> {
    let resp = http_client()?
        .head(YTDLP_LATEST)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?;
    match resp.url().path().rsplit_once("/tag/") {
        Some((_, version)) => Ok(version.to_string()),
        None => Err(format!("Unexpected address: {}", resp.url())),
    }
}

/// Downloads the newest yt-dlp over the current one, checked against the
/// SHA-256 list of the same release.
pub async fn install_ytdlp(core: &Core) -> Result<(), String> {
    let client = http_client()?;
    let sums = client
        .get(format!("{YTDLP_LATEST}/download/SHA2-256SUMS"))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("yt-dlp: {e}"))?
        .text()
        .await
        .map_err(|e| format!("yt-dlp: {e}"))?;
    let sha256 = find_sum(&sums, YTDLP_FILE).ok_or("yt-dlp: checksum not found")?;
    let url = format!("{YTDLP_LATEST}/download/{YTDLP_FILE}");
    download(core, &client, &url, &core.paths.ytdlp(), "yt-dlp", Some(sha256)).await
}

/// Finds a file in `sha256sum` output: `<hash>  <file name>` per line.
fn find_sum<'a>(sums: &'a str, file: &str) -> Option<&'a str> {
    sums.lines()
        .filter_map(|l| l.split_once("  "))
        .find(|(_, name)| *name == file)
        .map(|(sum, _)| sum)
}

pub async fn install(core: Arc<Core>) -> Result<(), String> {
    if !core.paths.ytdlp().is_file() {
        install_ytdlp(&core).await?;
    }

    if !core.paths.ffmpeg().is_file() || !core.paths.ffprobe().is_file() {
        install_ffmpeg(&core, &http_client()?).await?;
    }

    emit(&core, "all", "done", 0, None);
    core.kick_fetches();
    core.schedule();
    Ok(())
}

#[cfg(not(target_os = "macos"))]
async fn install_ffmpeg(core: &Core, client: &reqwest::Client) -> Result<(), String> {
    let zip_path = core.paths.tmp.join("ffmpeg.zip");
    download(core, client, FFMPEG_URL, &zip_path, "ffmpeg", None).await?;
    emit(core, "ffmpeg", "extract", 0, None);
    let bin = core.paths.bin.clone();
    let zp = zip_path.clone();
    tokio::task::spawn_blocking(move || extract_ffmpeg(&zp, &bin))
        .await
        .map_err(|e| e.to_string())??;
    let _ = std::fs::remove_file(&zip_path);
    Ok(())
}

#[cfg(target_os = "macos")]
async fn install_ffmpeg(core: &Core, client: &reqwest::Client) -> Result<(), String> {
    for (name, file, sha256) in FFMPEG_FILES {
        let dest = core.paths.bin.join(name);
        if dest.is_file() {
            continue;
        }
        let gz_path = core.paths.tmp.join(file);
        let url = format!("{FFMPEG_BASE_URL}/{file}");
        download(core, client, &url, &gz_path, "ffmpeg", Some(sha256)).await?;
        emit(core, "ffmpeg", "extract", 0, None);
        let gz = gz_path.clone();
        let result = tokio::task::spawn_blocking(move || unpack_gz(&gz, &dest))
            .await
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&gz_path);
        result?;
    }
    Ok(())
}

/// Streams `url` to a temp file, then moves it to `dest`. With `sha256`, a file
/// that does not match is never moved.
async fn download(
    core: &Core,
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    label: &'static str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let part = dest.with_extension("download");
    let resp = client
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("{label}: {e}"))?;
    let total = resp.content_length();
    let mut file = tokio::fs::File::create(&part)
        .await
        .map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    let mut hasher = Sha256::new();
    let mut done: u64 = 0;
    let mut last = Instant::now();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("{label}: {e}"))?;
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
        hasher.update(&chunk);
        done += chunk.len() as u64;
        if last.elapsed() > Duration::from_millis(200) {
            emit(core, label, "download", done, total);
            last = Instant::now();
        }
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);
    if sha256.is_some_and(|sum| format!("{:x}", hasher.finalize()) != sum) {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{label}: the downloaded file does not match its checksum"));
    }
    #[cfg(unix)]
    make_executable(&part)?;
    emit(core, label, "download", done, total);
    tokio::fs::rename(&part, dest)
        .await
        .map_err(|e| e.to_string())
}

/// Downloads arrive without the execute bit. Set it before the file gets its
/// final name, so a program that exists can always be started.
#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())
}

/// Unpacks a gzipped program to `dest`.
#[cfg(target_os = "macos")]
fn unpack_gz(gz_path: &Path, dest: &Path) -> Result<(), String> {
    let gz = std::fs::File::open(gz_path).map_err(|e| e.to_string())?;
    let tmp = dest.with_extension("tmp");
    let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    std::io::copy(&mut flate2::read::GzDecoder::new(gz), &mut out).map_err(|e| e.to_string())?;
    drop(out);
    make_executable(&tmp)?;
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

/// Copies `bin/ffmpeg.exe` and `bin/ffprobe.exe` out of the release zip.
#[cfg(not(target_os = "macos"))]
fn extract_ffmpeg(zip_path: &Path, bin: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut found = 0;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let file_name = match name.rsplit('/').next() {
            Some(n @ ("ffmpeg.exe" | "ffprobe.exe")) if name.contains("/bin/") => n.to_string(),
            _ => continue,
        };
        let dest = bin.join(&file_name);
        let tmp = dest.with_extension("tmp");
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
        found += 1;
    }
    if found < 2 {
        return Err("ffmpeg.exe / ffprobe.exe not found in the downloaded archive".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_exact_file_in_the_checksum_list() {
        let sums = "aaa  yt-dlp\nbbb  yt-dlp.exe\nccc  yt-dlp_macos\nddd  yt-dlp_macos.zip\n";
        assert_eq!(find_sum(sums, "yt-dlp.exe"), Some("bbb"));
        assert_eq!(find_sum(sums, "yt-dlp_macos"), Some("ccc"));
        assert_eq!(find_sum(sums, "missing"), None);
    }
}
