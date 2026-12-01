//! Portable mode: a `portable.txt` file next to the exe keeps every app file
//! (settings, queue, yt-dlp, ffmpeg, WebView2 profile) in `data\` beside it.

use std::path::PathBuf;
use std::sync::OnceLock;

const MARKER: &str = "portable.txt";

/// The portable data folder, or `None` for a normal install.
pub fn data_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(detect).clone()
}

fn detect() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let root = exe.parent()?;
    if !root.join(MARKER).is_file() {
        return None;
    }
    // A read-only location (for example Program Files) falls back to the
    // normal per-user folder instead of failing at startup.
    let data = root.join("data");
    std::fs::create_dir_all(&data).ok()?;
    let probe = data.join(".write-test");
    std::fs::write(&probe, b"").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(data)
}
