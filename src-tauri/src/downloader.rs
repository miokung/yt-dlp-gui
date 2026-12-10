//! Runs yt-dlp processes: metadata lookups and downloads.

use crate::progress::{self, Entry, Line};
use crate::proc;
use crate::queue::{Core, Job, Outcome};
use crate::ytdlp_args;
use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

const FETCH_TIMEOUT: Duration = Duration::from_secs(180);

pub async fn fetch_info(core: Arc<Core>, id: String, url: String) {
    // Limit parallel lookups so pasting 50 links does not start 50 yt-dlp processes.
    let _permit = core.fetch_slots.acquire().await;
    if !core.still_fetching(&id) {
        core.forget_fetch(&id); // paused or removed while waiting for a slot
        return;
    }
    let cookies = core.paths.tmp.join(format!("{id}.info.cookies"));
    let result = fetch(&core, &url, &cookies).await;
    let _ = std::fs::remove_file(&cookies);
    core.apply_fetch(&id, result);
    // Nested playlists (channel tabs) came back as new `Fetching` items.
    core.kick_fetches();
    core.schedule();
}

async fn fetch(core: &Core, url: &str, cookies: &Path) -> Result<Vec<Entry>, String> {
    let auth = core.auth_for(url, cookies);
    let auth = auth.as_ref().map(|(file, agent)| ytdlp_args::Auth {
        cookies: file,
        user_agent: agent.as_deref(),
    });
    let mut cmd = proc::command(&core.paths.ytdlp());
    cmd.args(ytdlp_args::info_args(url, auth))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = cmd.spawn().map_err(|e| format!("Cannot start yt-dlp: {e}"))?;
    proc::tie_to_app(&child);
    let pid = child.id();
    let output = match tokio::time::timeout(FETCH_TIMEOUT, child.wait_with_output()).await {
        Ok(result) => result.map_err(|e| e.to_string())?,
        Err(_) => {
            // kill_on_drop only stops the launcher, so kill the whole tree.
            if let Some(pid) = pid {
                kill(pid).await;
            }
            return Err("Timed out while reading video info".into());
        }
    };
    if !output.status.success() {
        let lines: Vec<String> = String::from_utf8_lossy(&output.stderr)
            .lines()
            .map(String::from)
            .collect();
        return Err(progress::error_summary(&lines, output.status.code()));
    }
    let v: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Unexpected output from yt-dlp: {e}"))?;
    progress::parse_info(url, &v)
}

pub async fn run(core: Arc<Core>, job: Job) {
    let cookies = core.paths.tmp.join(format!("{}.cookies", job.id));
    let outcome = download(&core, &job, &cookies).await;
    let _ = std::fs::remove_file(&cookies);
    core.finish(&job, outcome);
}

async fn kill(pid: u32) {
    let _ = tokio::task::spawn_blocking(move || proc::kill_tree(pid)).await;
}

/// Reads lines as raw bytes so non-UTF-8 output never stops the reader.
async fn collect_tail<R: AsyncRead + Unpin>(reader: R, keep: usize) -> Vec<String> {
    let mut reader = BufReader::new(reader);
    let mut tail = VecDeque::with_capacity(keep);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if tail.len() == keep {
                    tail.pop_front();
                }
                tail.push_back(String::from_utf8_lossy(&buf).trim_end().to_string());
            }
        }
    }
    tail.into()
}

async fn download(core: &Arc<Core>, job: &Job, cookies: &Path) -> Outcome {
    let path_file = core.path_file(&job.id);
    let _ = std::fs::remove_file(&path_file);
    let auth = core.auth_for(&job.url, cookies);
    let auth = auth.as_ref().map(|(file, agent)| ytdlp_args::Auth {
        cookies: file,
        user_agent: agent.as_deref(),
    });
    let args = ytdlp_args::download_args(
        &job.url,
        &job.folder,
        job.preset,
        job.sub_langs.as_deref(),
        &core.paths.bin,
        &path_file,
        auth,
    );

    let mut child = match proc::command(&core.paths.ytdlp())
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return Outcome::Failed {
                message: format!("Cannot start yt-dlp: {e}"),
                network: false,
            }
        }
    };

    proc::tie_to_app(&child);
    // Register the pid first, then check the flag: a pause that raced us is never lost.
    if let Some(pid) = child.id() {
        core.set_pid(&job.id, pid);
        if job.cancelled.load(Ordering::SeqCst) {
            kill(pid).await;
        }
    }

    let stderr_task = child.stderr.take().map(|e| tokio::spawn(collect_tail(e, 40)));
    if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => match progress::parse_line(&String::from_utf8_lossy(&buf)) {
                    Line::Progress(p) => core.on_progress(&job.id, p),
                    Line::Processing => core.on_processing(&job.id),
                    Line::Other => {}
                },
            }
        }
    }

    let status = child.wait().await;
    let err_lines = match stderr_task {
        Some(t) => t.await.unwrap_or_default(),
        None => Vec::new(),
    };

    if job.cancelled.load(Ordering::SeqCst) {
        return Outcome::Cancelled;
    }
    match status {
        Ok(s) if s.success() => Outcome::Success,
        Ok(s) => Outcome::Failed {
            message: progress::error_summary(&err_lines, s.code()),
            network: progress::is_network_error(&progress::error_text(&err_lines)),
        },
        Err(e) => Outcome::Failed {
            message: e.to_string(),
            network: false,
        },
    }
}
