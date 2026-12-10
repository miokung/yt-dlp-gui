//! Checks GitHub for new releases of the app, yt-dlp and FFmpeg, and installs them.
//!
//! - yt-dlp updates itself with `yt-dlp -U`.
//! - FFmpeg is downloaded again from yt-dlp/FFmpeg-Builds. That "latest" build is
//!   rebuilt every day, so it only counts as an update once it is
//!   [`FFMPEG_MAX_AGE_DAYS`] newer than the installed one.
//! - The app downloads the installer (or the portable zip) from this repo's
//!   latest release, checks it against the SHA-256 GitHub lists for the file,
//!   then installs it and restarts. Interrupted downloads resume after the restart.

use crate::binaries;
use crate::proc;
use crate::queue::Core;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::mem::DropGuard;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::Emitter;

/// Recent releases: the highest version is the update, and the notes of every
/// version newer than this one make the change log. Releases of this repo are
/// published as pre-releases, so only drafts are skipped.
const APP_RELEASES: &str = "https://api.github.com/repos/miokung/yt-dlp-gui/releases?per_page=30";
const YTDLP_RELEASES: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const FFMPEG_RELEASES: &str =
    "https://api.github.com/repos/yt-dlp/FFmpeg-Builds/releases/tags/latest";
const FFMPEG_ASSET: &str = "ffmpeg-master-latest-win64-gpl.zip";
/// Remembers which FFmpeg build is installed (the asset's `updated_at`).
const FFMPEG_STAMP: &str = "ffmpeg-build.txt";
const FFMPEG_MAX_AGE_DAYS: i64 = 30;

/// Automatic checks: first one shortly after launch, then every 6 hours.
const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// How often the background loop wakes up to see if there is work to do.
const TICK: Duration = Duration::from_secs(10 * 60);

/// What the UI shows. Sent with the `updates-changed` event.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub checking: bool,
    /// Unix seconds of the last successful check.
    pub last_checked: Option<u64>,
    pub error: Option<String>,
    /// What is being installed right now: "app", "yt-dlp" or "ffmpeg".
    pub busy: Option<&'static str>,
    pub app: AppStatus,
    pub ytdlp: LibStatus,
    pub ffmpeg: LibStatus,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub current: String,
    pub latest: Option<String>,
    pub available: bool,
    /// Release page with the change notes.
    pub page: Option<String>,
    /// Release notes of each version newer than this one, newest first.
    pub changelog: Vec<ReleaseNotes>,
    /// The new version is downloaded and verified; installing only needs a restart.
    pub ready: bool,
    pub portable: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseNotes {
    pub version: String,
    /// The release text as written on GitHub (Markdown).
    pub body: String,
    /// "YYYY-MM-DD".
    pub date: Option<String>,
    pub url: String,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct LibStatus {
    /// yt-dlp: its version. FFmpeg: the build date (YYYY-MM-DD).
    pub current: Option<String>,
    pub latest: Option<String>,
    pub available: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    target: &'static str,
    downloaded: u64,
    total: Option<u64>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize, Clone)]
struct Asset {
    name: String,
    browser_download_url: String,
    /// "sha256:<hex>", filled in by GitHub for every uploaded file.
    #[serde(default)]
    digest: Option<String>,
    #[serde(default)]
    updated_at: String,
}

#[derive(Default)]
struct State {
    status: Status,
    /// The release file for this install type (setup.exe or portable zip).
    app_asset: Option<Asset>,
    /// The downloaded and verified app update.
    app_file: Option<PathBuf>,
    /// `updated_at` of the newest FFmpeg build.
    ffmpeg_latest: Option<String>,
    last_check: Option<SystemTime>,
}

pub struct Updater {
    state: Mutex<State>,
}

impl Updater {
    pub fn new() -> Self {
        let mut state = State::default();
        state.status.app.current = env!("CARGO_PKG_VERSION").to_string();
        state.status.app.portable = crate::portable::data_dir().is_some();
        Self {
            state: Mutex::new(state),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn status(&self) -> Status {
        self.lock().status.clone()
    }
}

/// Change the state and tell the UI.
fn update<R>(core: &Core, f: impl FnOnce(&mut State) -> R) -> R {
    let (out, status) = {
        let mut g = core.updates.lock();
        let out = f(&mut g);
        (out, g.status.clone())
    };
    let _ = core.app.emit("updates-changed", status);
    out
}

type BusyGuard = DropGuard<Arc<Core>, fn(Arc<Core>)>;

/// Marks `what` as installing until the guard is dropped. Only one install at a time.
fn begin(core: &Arc<Core>, what: &'static str) -> Result<BusyGuard, String> {
    update(core, |s| {
        if s.status.busy.is_some() {
            return Err("busy".to_string());
        }
        s.status.busy = Some(what);
        s.status.error = None;
        Ok(())
    })?;
    Ok(DropGuard::new(core.clone(), |core| {
        update(&core, |s| s.status.busy = None)
    }))
}

fn progress(core: &Core, target: &'static str, downloaded: u64, total: Option<u64>) {
    let _ = core.app.emit(
        "update-progress",
        UpdateProgress {
            target,
            downloaded,
            total,
        },
    );
}

/// Reads the installed yt-dlp version and FFmpeg build date for the UI.
pub async fn refresh_installed(core: &Arc<Core>) {
    let ytdlp = ytdlp_version(core).await;
    let ffmpeg = ffmpeg_installed(core).map(|d| date_part(&d));
    update(core, |s| {
        s.status.ytdlp.current = ytdlp;
        s.status.ffmpeg.current = ffmpeg;
    });
}

/// Runs automatic checks and installs in the background for the app's lifetime.
pub fn spawn_loop(core: Arc<Core>) {
    tauri::async_runtime::spawn(async move {
        refresh_installed(&core).await;
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            let settings = core.settings();
            if settings.auto_check_updates {
                let due = core
                    .updates
                    .lock()
                    .last_check
                    .is_none_or(|t| t.elapsed().map_or(true, |e| e >= CHECK_EVERY));
                if due {
                    let _ = check(&core).await;
                }
                if settings.auto_update && core.binaries_ready() {
                    auto_install(&core).await;
                }
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

/// Installs what the last check found, without asking. yt-dlp and FFmpeg wait
/// for an idle queue (Windows locks an exe that is running); the app is only
/// downloaded, because installing it restarts the app.
async fn auto_install(core: &Arc<Core>) {
    let status = core.updates.status();
    if status.ytdlp.available {
        let _ = update_lib(core, "yt-dlp").await;
    }
    if status.ffmpeg.available {
        let _ = update_lib(core, "ffmpeg").await;
    }
    if status.app.available && !status.app.ready {
        let _ = download_app(core).await;
    }
}

async fn get_release(client: &reqwest::Client, url: &str) -> Result<Release, String> {
    get_json(client, url).await
}

async fn get_json<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
) -> Result<T, String> {
    let body = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&body).map_err(|e| e.to_string())
}

/// Asks GitHub for the newest versions and compares them with what is installed.
pub async fn check(core: &Arc<Core>) -> Result<Status, String> {
    let already = update(core, |s| std::mem::replace(&mut s.status.checking, true));
    if already {
        return Ok(core.updates.status());
    }
    let result = check_inner(core).await;
    Ok(update(core, |s| {
        s.status.checking = false;
        match result {
            Ok(()) => {
                s.last_check = Some(SystemTime::now());
                s.status.last_checked = Some(unix_now());
                s.status.error = None;
            }
            Err(e) => s.status.error = Some(e),
        }
        s.status.clone()
    }))
}

async fn check_inner(core: &Arc<Core>) -> Result<(), String> {
    let client = binaries::client()?;
    let (app, ytdlp, ffmpeg, ytdlp_current) = tokio::join!(
        get_json::<Vec<Release>>(&client, APP_RELEASES),
        get_release(&client, YTDLP_RELEASES),
        get_release(&client, FFMPEG_RELEASES),
        ytdlp_version(core),
    );
    let (app, ytdlp, ffmpeg) = (app?, ytdlp?, ffmpeg?);
    let mut published: Vec<Release> = app.into_iter().filter(|r| !r.draft).collect();
    published.sort_by(|a, b| version_order(&b.tag_name, &a.tag_name));
    let current = env!("CARGO_PKG_VERSION");
    let changelog: Vec<ReleaseNotes> = published
        .iter()
        .filter(|r| is_newer(&r.tag_name, current))
        .map(|r| ReleaseNotes {
            version: r.tag_name.trim_start_matches('v').to_string(),
            body: r.body.clone().unwrap_or_default().trim().to_string(),
            date: r.published_at.as_deref().map(date_part),
            url: r.html_url.clone(),
        })
        .collect();
    let app = published
        .into_iter()
        .next()
        .ok_or("no releases found for the app")?;
    let ffmpeg_current = ffmpeg_installed(core);

    update(core, |s| {
        let portable = s.status.app.portable;
        let latest = app.tag_name.trim_start_matches('v').to_string();
        let available = is_newer(&latest, &s.status.app.current);
        let suffix = if portable {
            "_x64-portable.zip"
        } else {
            "_x64-setup.exe"
        };
        let asset = app.assets.into_iter().find(|a| a.name.ends_with(suffix));
        // A different version than the one already downloaded starts over.
        if s.status.app.latest.as_deref() != Some(latest.as_str()) {
            s.app_file = None;
            s.status.app.ready = false;
        }
        s.app_asset = asset;
        s.status.app.latest = Some(latest);
        s.status.app.available = available;
        s.status.app.page = Some(app.html_url);
        s.status.app.changelog = changelog;

        let ytdlp_latest = ytdlp.tag_name.trim_start_matches('v').to_string();
        s.status.ytdlp.available = ytdlp_current
            .as_deref()
            .is_some_and(|cur| is_newer(&ytdlp_latest, cur));
        s.status.ytdlp.current = ytdlp_current;
        s.status.ytdlp.latest = Some(ytdlp_latest);

        let built = ffmpeg
            .assets
            .iter()
            .find(|a| a.name == FFMPEG_ASSET)
            .map(|a| a.updated_at.clone());
        s.status.ffmpeg.available = match (&built, &ffmpeg_current) {
            (Some(latest), Some(cur)) => match (days_of(latest), days_of(cur)) {
                (Some(l), Some(c)) => l - c >= FFMPEG_MAX_AGE_DAYS,
                _ => false,
            },
            _ => false,
        };
        s.status.ffmpeg.current = ffmpeg_current.map(|d| date_part(&d));
        s.status.ffmpeg.latest = built.as_deref().map(date_part);
        s.ffmpeg_latest = built;
    });
    Ok(())
}

async fn ytdlp_version(core: &Core) -> Option<String> {
    let exe = core.paths.ytdlp();
    if !exe.is_file() {
        return None;
    }
    let out = proc::command(&exe).arg("--version").output().await.ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// When the installed FFmpeg was built, as an ISO date-time. Installs made
/// before the updater existed have no stamp, so the file time stands in.
fn ffmpeg_installed(core: &Core) -> Option<String> {
    if let Ok(s) = std::fs::read_to_string(core.paths.bin.join(FFMPEG_STAMP)) {
        let s = s.trim();
        if days_of(s).is_some() {
            return Some(s.to_string());
        }
    }
    let modified = std::fs::metadata(core.paths.ffmpeg()).ok()?.modified().ok()?;
    let secs = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(iso_date((secs / 86_400) as i64))
}

/// Updates "yt-dlp" or "ffmpeg". Refuses while downloads run.
pub async fn update_lib(core: &Arc<Core>, target: &str) -> Result<Status, String> {
    let target: &'static str = match target {
        "yt-dlp" => "yt-dlp",
        "ffmpeg" => "ffmpeg",
        _ => return Err(format!("unknown update target: {target}")),
    };
    let _busy = begin(core, target)?;
    // Blocks new downloads and fails when any are running.
    let _queue = core.begin_update()?;
    let result = match target {
        "yt-dlp" => update_ytdlp(core).await,
        _ => update_ffmpeg(core).await,
    };
    if let Err(e) = &result {
        update(core, |s| s.status.error = Some(e.clone()));
    }
    result.map(|()| core.updates.status())
}

async fn update_ytdlp(core: &Arc<Core>) -> Result<(), String> {
    let out = proc::command(&core.paths.ytdlp())
        .args(["--ignore-config", "-U"])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    let version = ytdlp_version(core).await;
    update(core, |s| {
        let lib = &mut s.status.ytdlp;
        lib.available = match (&lib.latest, &version) {
            (Some(latest), Some(cur)) => is_newer(latest, cur),
            _ => false,
        };
        lib.current = version;
    });
    if out.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&out.stderr);
        let last = text.lines().rev().find(|l| !l.trim().is_empty());
        Err(last.unwrap_or("yt-dlp -U failed").trim().to_string())
    }
}

async fn update_ffmpeg(core: &Arc<Core>) -> Result<(), String> {
    let client = binaries::client()?;
    let zip_path = core.paths.tmp.join("ffmpeg-update.zip");
    binaries::download(
        &client,
        binaries::FFMPEG_URL,
        &zip_path,
        "ffmpeg",
        |done, total| progress(core, "ffmpeg", done, total),
    )
    .await?;
    let bin = core.paths.bin.clone();
    let zp = zip_path.clone();
    let extracted = tokio::task::spawn_blocking(move || binaries::extract_ffmpeg(&zp, &bin))
        .await
        .map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&zip_path);
    extracted??;

    let stamp = core
        .updates
        .lock()
        .ffmpeg_latest
        .clone()
        .unwrap_or_else(|| iso_date((unix_now() / 86_400) as i64));
    let _ = std::fs::write(core.paths.bin.join(FFMPEG_STAMP), &stamp);
    update(core, |s| {
        s.status.ffmpeg.current = Some(date_part(&stamp));
        s.status.ffmpeg.available = false;
    });
    Ok(())
}

/// Downloads the new app version and checks its SHA-256.
pub async fn download_app(core: &Arc<Core>) -> Result<Status, String> {
    let _busy = begin(core, "app")?;
    let result = download_app_inner(core).await;
    if let Err(e) = &result {
        update(core, |s| s.status.error = Some(e.clone()));
    }
    result.map(|()| core.updates.status())
}

async fn download_app_inner(core: &Arc<Core>) -> Result<(), String> {
    let (asset, available, ready) = {
        let g = core.updates.lock();
        (g.app_asset.clone(), g.status.app.available, g.status.app.ready)
    };
    if ready || !available {
        return Ok(());
    }
    let asset = asset.ok_or("the new release has no file for this install type")?;
    let expected = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase)
        .ok_or("the new release lists no SHA-256 for its file")?;
    // Release file names contain only letters, digits, '.', '_' and '-'.
    if !asset
        .name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err("unexpected release file name".into());
    }
    let dest = core.paths.tmp.join(&asset.name);
    let client = binaries::client()?;
    binaries::download(
        &client,
        &asset.browser_download_url,
        &dest,
        "app",
        |done, total| progress(core, "app", done, total),
    )
    .await?;
    let path = dest.clone();
    let actual = tokio::task::spawn_blocking(move || sha256_file(&path))
        .await
        .map_err(|e| e.to_string())??;
    if actual != expected {
        let _ = std::fs::remove_file(&dest);
        return Err("the downloaded file does not match its SHA-256; it was deleted".into());
    }
    update(core, |s| {
        s.app_file = Some(dest);
        s.status.app.ready = true;
    });
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Starts the downloaded update and closes the app. The installer restarts it.
pub fn install_app(core: &Arc<Core>) -> Result<(), String> {
    let file = core
        .updates
        .lock()
        .app_file
        .clone()
        .filter(|f| f.is_file())
        .ok_or("the update is not downloaded yet")?;
    if core.updates.status().app.portable {
        swap_portable_exe(&file)?;
    } else {
        run_installer(&file)?;
    }
    core.app.exit(0);
    Ok(())
}

/// Runs the NSIS installer in passive mode: a progress bar, no questions.
/// `/R` starts the app again as the normal user when it finishes, `/UPDATE`
/// keeps shortcuts and settings. ShellExecute shows the UAC prompt the
/// per-machine installer needs, and fails if the user declines it.
#[cfg(windows)]
fn run_installer(file: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let verb = wide("open".as_ref());
    let path = wide(file.as_os_str());
    let args = wide("/P /R /UPDATE".as_ref());
    let code = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            path.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Values above 32 mean success.
    if code > 32 {
        Ok(())
    } else {
        Err("the installer did not start (was the Windows permission prompt declined?)".into())
    }
}

#[cfg(not(windows))]
fn run_installer(_file: &Path) -> Result<(), String> {
    Err("installing updates is only supported on Windows".into())
}

/// Portable update: take the new exe out of the zip and swap it in. Windows
/// lets a running exe be renamed, so the old one moves aside to `.old` and is
/// deleted on the next launch. The data folder is not touched.
fn swap_portable_exe(zip_path: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new = exe.with_extension("new");
    let old = exe.with_extension("old");
    extract_app_exe(zip_path, &new)?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(e.to_string());
    }
    // The new copy waits for this one to exit before it starts, or the
    // single-instance check would hand it straight back to this window.
    std::process::Command::new(&exe)
        .args([WAIT_ARG, &std::process::id().to_string()])
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Copies `yt-dlp-GUI/yt-dlp-GUI.exe` out of the portable zip to `dest`.
fn extract_app_exe(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().replace('\\', "/");
        if name.rsplit('/').next() != Some("yt-dlp-GUI.exe") || name.matches('/').count() > 1 {
            continue;
        }
        let mut out = std::fs::File::create(dest).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        return Ok(());
    }
    Err("yt-dlp-GUI.exe not found in the downloaded zip".into())
}

const WAIT_ARG: &str = "--wait-for-pid";

/// Called first thing at startup: after a portable update, wait (up to 30 s)
/// for the old copy to close, then delete it.
pub fn after_restart() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pid) = args
        .iter()
        .position(|a| a == WAIT_ARG)
        .and_then(|i| args.get(i + 1))
        .and_then(|p| p.parse::<u32>().ok())
    {
        wait_for_exit(pid);
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("old"));
    }
}

#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    };
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, 30_000);
            CloseHandle(h);
        }
    }
}

#[cfg(not(windows))]
fn wait_for_exit(_pid: u32) {}

/// Removes installers left in the temp folder by an earlier update.
pub fn clean_temp(tmp: &Path) {
    let Ok(dir) = std::fs::read_dir(tmp) else {
        return;
    };
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("yt-dlp-GUI_") || name.starts_with("ffmpeg-update") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// The numbers of a version such as "v0.3.10" or yt-dlp's "2026.11.30".
fn version_parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .map_while(|p| p.parse().ok())
        .collect()
}

fn version_order(a: &str, b: &str) -> std::cmp::Ordering {
    version_parts(a).cmp(&version_parts(b))
}

/// `latest` is a higher version than `current`.
fn is_newer(latest: &str, current: &str) -> bool {
    let l = version_parts(latest);
    !l.is_empty() && l > version_parts(current)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn date_part(iso: &str) -> String {
    iso.get(..10).unwrap_or(iso).to_string()
}

/// Days since 1970-01-01 for an ISO date or date-time ("2026-12-09T03:04:05Z").
fn days_of(iso: &str) -> Option<i64> {
    let mut it = iso.get(..10)?.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's days_from_civil.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// "YYYY-MM-DD" for a day count since 1970-01-01 (civil_from_days).
fn iso_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.3.2", "0.3.1"));
        assert!(is_newer("v0.4.0", "0.3.10"));
        assert!(is_newer("0.3.10", "0.3.9"));
        assert!(!is_newer("0.3.1", "0.3.1"));
        assert!(!is_newer("0.3.0", "0.3.1"));
        assert!(is_newer("2026.12.01", "2026.11.30"));
        assert!(is_newer("2026.11.30.1", "2026.11.30"));
        assert!(!is_newer("garbage", "0.1.0"));
    }

    #[test]
    fn reads_github_release_list() {
        let json = r#"[
          {"tag_name":"v0.3.1","html_url":"https://x/v0.3.1","draft":false,"prerelease":true,
           "body":"notes","published_at":"2026-12-02T01:26:45Z",
           "assets":[{"name":"yt-dlp-GUI_0.3.1_x64-setup.exe","browser_download_url":"https://x/a",
                      "digest":"sha256:ab","updated_at":"2026-12-02T01:26:00Z"}]},
          {"tag_name":"v0.3.2","html_url":"https://x/v0.3.2","draft":true,"body":null,
           "published_at":null,"assets":[{"name":"f","browser_download_url":"https://x/b","digest":null}]}
        ]"#;
        let list: Vec<Release> = serde_json::from_str(json).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list[1].draft && list[1].body.is_none());
        assert_eq!(list[0].assets[0].digest.as_deref(), Some("sha256:ab"));
        assert_eq!(list[1].assets[0].updated_at, "");
        assert_eq!(version_order("v0.3.10", "v0.3.9"), std::cmp::Ordering::Greater);
    }

    #[test]
    fn converts_dates() {
        assert_eq!(days_of("1970-01-01"), Some(0));
        assert_eq!(days_of("2026-12-09T03:04:05Z"), Some(20_796));
        assert_eq!(iso_date(20_796), "2026-12-09");
        assert_eq!(iso_date(days_of("2024-02-29").unwrap()), "2024-02-29");
        assert_eq!(days_of("2026-13-01"), None);
        assert_eq!(days_of("nope"), None);
    }
}
