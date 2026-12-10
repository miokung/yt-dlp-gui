//! Downloads yt-dlp and ffmpeg into the app data folder on first run.
//! They live outside Program Files so `yt-dlp -U` can update itself.
//! The portable zip ships them already, so this step is skipped there.

use crate::queue::Core;
use futures_util::StreamExt;
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::Emitter;
use tokio::io::AsyncWriteExt;

const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
pub const FFMPEG_URL: &str =
    "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip";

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

/// HTTP client shared by first-run setup and the updater.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("yt-dlp-gui")
        .connect_timeout(Duration::from_secs(30))
        // Fail instead of hanging forever when the download stalls.
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

pub async fn install(core: Arc<Core>) -> Result<(), String> {
    let client = client()?;

    let ytdlp = core.paths.ytdlp();
    if !ytdlp.is_file() {
        download(&client, YTDLP_URL, &ytdlp, "yt-dlp", |done, total| {
            emit(&core, "yt-dlp", "download", done, total)
        })
        .await?;
    }

    if !core.paths.ffmpeg().is_file() || !core.paths.ffprobe().is_file() {
        let zip_path = core.paths.tmp.join("ffmpeg.zip");
        download(&client, FFMPEG_URL, &zip_path, "ffmpeg", |done, total| {
            emit(&core, "ffmpeg", "download", done, total)
        })
        .await?;
        emit(&core, "ffmpeg", "extract", 0, None);
        let bin = core.paths.bin.clone();
        let zp = zip_path.clone();
        tokio::task::spawn_blocking(move || extract_ffmpeg(&zp, &bin))
            .await
            .map_err(|e| e.to_string())??;
        let _ = std::fs::remove_file(&zip_path);
    }

    emit(&core, "all", "done", 0, None);
    core.kick_fetches();
    core.schedule();
    Ok(())
}

/// Streams `url` into `dest` through a temporary file, reporting progress
/// (bytes done, total) at most every 200 ms and once at the end.
pub async fn download(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    label: &str,
    on_progress: impl Fn(u64, Option<u64>),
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
    let mut done: u64 = 0;
    let mut last = Instant::now();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("{label}: {e}"))?;
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        if last.elapsed() > Duration::from_millis(200) {
            on_progress(done, total);
            last = Instant::now();
        }
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);
    on_progress(done, total);
    tokio::fs::rename(&part, dest)
        .await
        .map_err(|e| e.to_string())
}

/// Copies `bin/ffmpeg.exe` and `bin/ffprobe.exe` out of the release zip.
pub fn extract_ffmpeg(zip_path: &Path, bin: &Path) -> Result<(), String> {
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
