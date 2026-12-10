//! The download queue. Rust owns the queue state; the UI only sends commands
//! and redraws from the `queue-updated` / `item-progress` events.

use crate::downloader;
use crate::proc;
use crate::progress::{Entry, Progress};
use crate::settings::{Preset, Settings};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::mem::DropGuard;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Give up retrying a "network" failure after this many attempts.
const MAX_RETRIES: u32 = 30;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Reading title/thumbnail or expanding a playlist.
    Fetching,
    Queued,
    Downloading,
    /// ffmpeg is merging or converting.
    Processing,
    Paused,
    /// Connection dropped; waiting before trying again.
    Retrying,
    Done,
    Error,
}

impl Status {
    pub fn is_running(self) -> bool {
        matches!(self, Status::Downloading | Status::Processing)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub url: String,
    /// `None` until metadata has been fetched.
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
    pub folder: String,
    pub preset: Preset,
    #[serde(default)]
    pub subtitles: bool,
    pub status: Status,
    #[serde(default)]
    pub percent: Option<f64>,
    #[serde(default)]
    pub downloaded: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    pub eta: Option<u64>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub filepath: Option<String>,
    #[serde(default)]
    pub attempt: u32,
    /// The error looks like a login wall on a site the browser extension can help with.
    #[serde(default)]
    pub login_hint: bool,
}

impl Item {
    fn new(url: String, folder: String, preset: Preset, subtitles: bool) -> Self {
        Self {
            id: new_id(),
            url,
            title: None,
            thumbnail: None,
            folder,
            preset,
            subtitles,
            status: Status::Fetching,
            percent: None,
            downloaded: None,
            total: None,
            speed: None,
            eta: None,
            error: None,
            filepath: None,
            attempt: 0,
            login_hint: false,
        }
    }

    fn set_error(&mut self, message: String) {
        self.login_hint =
            crate::sites::site_of(&self.url).is_some() && crate::progress::needs_login(&message);
        self.error = Some(message);
    }

    fn clear_live_stats(&mut self) {
        self.speed = None;
        self.eta = None;
    }
}

/// Small payload sent many times per second while downloading.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProgressEvent {
    id: String,
    status: Status,
    percent: Option<f64>,
    downloaded: Option<u64>,
    total: Option<u64>,
    speed: Option<f64>,
    eta: Option<u64>,
}

pub struct Paths {
    pub bin: PathBuf,
    pub tmp: PathBuf,
    queue_file: PathBuf,
    settings_file: PathBuf,
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

impl Paths {
    pub fn ytdlp(&self) -> PathBuf {
        self.bin.join(exe("yt-dlp"))
    }
    pub fn ffmpeg(&self) -> PathBuf {
        self.bin.join(exe("ffmpeg"))
    }
    pub fn ffprobe(&self) -> PathBuf {
        self.bin.join(exe("ffprobe"))
    }
}

/// One download that the scheduler handed to a worker.
pub struct Job {
    pub id: String,
    pub url: String,
    pub folder: String,
    pub preset: Preset,
    pub sub_langs: Option<String>,
    pub cancelled: Arc<AtomicBool>,
}

pub enum Outcome {
    Success,
    Cancelled,
    Failed { message: String, network: bool },
}

struct Running {
    pid: Option<u32>,
    cancelled: Arc<AtomicBool>,
}

struct Inner {
    items: Vec<Item>,
    settings: Settings,
    running: HashMap<String, Running>,
    fetching: HashSet<String>,
    /// yt-dlp or FFmpeg is being replaced; start nothing until it finishes.
    updating: bool,
}

/// Held while yt-dlp or FFmpeg is updated; see [`Core::begin_update`].
pub type UpdateGuard = DropGuard<Arc<Core>, fn(Arc<Core>)>;

/// How many metadata lookups may run at once.
const FETCH_SLOTS: usize = 3;

pub struct Core {
    pub app: AppHandle,
    pub paths: Paths,
    pub fetch_slots: tokio::sync::Semaphore,
    pub updates: crate::updater::Updater,
    /// Site logins sent by the browser extension.
    pub jar: crate::sites::Jar,
    pub bridge: crate::bridge::State,
    inner: Mutex<Inner>,
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Write to a temp file first so a crash never leaves a half-written file.
fn write_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&tmp, path)
}

impl Core {
    pub fn load(app: AppHandle) -> Result<Arc<Self>, String> {
        let data = match crate::portable::data_dir() {
            Some(dir) => dir,
            None => app.path().app_data_dir().map_err(|e| e.to_string())?,
        };
        let paths = Paths {
            bin: data.join("bin"),
            tmp: data.join("tmp"),
            queue_file: data.join("queue.json"),
            settings_file: data.join("settings.json"),
        };
        std::fs::create_dir_all(&paths.bin).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&paths.tmp).map_err(|e| e.to_string())?;

        let mut settings: Settings = read_json(&paths.settings_file).unwrap_or_default();
        if !Path::new(&settings.default_folder).is_dir() {
            settings.default_folder = app
                .path()
                .download_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        let fresh_token = settings.bridge_token.is_empty();
        let settings = settings.normalized();
        if fresh_token {
            // Keep the generated pairing token across restarts.
            let _ = write_json(&paths.settings_file, &settings);
        }

        // Anything interrupted when the app closed goes back to the queue and resumes.
        let mut items: Vec<Item> = read_json(&paths.queue_file).unwrap_or_default();
        for it in &mut items {
            if matches!(
                it.status,
                Status::Downloading | Status::Processing | Status::Retrying
            ) {
                it.status = Status::Queued;
                it.clear_live_stats();
            }
        }

        Ok(Arc::new(Self {
            app,
            paths,
            fetch_slots: tokio::sync::Semaphore::new(FETCH_SLOTS),
            updates: crate::updater::Updater::new(),
            jar: crate::sites::Jar::new(data.join("cookies")),
            bridge: crate::bridge::State::default(),
            inner: Mutex::new(Inner {
                items,
                settings,
                running: HashMap::new(),
                fetching: HashSet::new(),
                updating: false,
            }),
        }))
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Save the queue and tell the UI. Used for every change except progress ticks.
    fn commit(&self, inner: &Inner) {
        let _ = write_json(&self.paths.queue_file, &inner.items);
        let _ = self.app.emit("queue-updated", &inner.items);
    }

    pub fn path_file(&self, id: &str) -> PathBuf {
        self.paths.tmp.join(format!("{id}.path"))
    }

    pub fn binaries_ready(&self) -> bool {
        self.paths.ytdlp().is_file() && self.paths.ffmpeg().is_file() && self.paths.ffprobe().is_file()
    }

    /// Block new processes while yt-dlp or FFmpeg is replaced.
    /// Refuses while anything is downloading or fetching, because Windows locks the exe.
    /// Dropping the returned guard ends the update, even on an early return,
    /// panic or cancelled command, so the queue can never stay blocked.
    pub fn begin_update(self: &Arc<Self>) -> Result<UpdateGuard, String> {
        let mut g = self.lock();
        if !g.running.is_empty() || !g.fetching.is_empty() || g.updating {
            return Err("busy".into());
        }
        g.updating = true;
        Ok(DropGuard::new(self.clone(), |core| core.end_update()))
    }

    fn end_update(self: &Arc<Self>) {
        self.lock().updating = false;
        self.kick_fetches();
        self.schedule();
    }

    pub fn still_fetching(&self, id: &str) -> bool {
        self.lock()
            .items
            .iter()
            .any(|i| i.id == id && i.status == Status::Fetching)
    }

    pub fn forget_fetch(&self, id: &str) {
        self.lock().fetching.remove(id);
    }

    pub fn items(&self) -> Vec<Item> {
        self.lock().items.clone()
    }

    pub fn settings(&self) -> Settings {
        self.lock().settings.clone()
    }

    pub fn on_startup(self: &Arc<Self>) {
        self.kick_fetches();
        self.schedule();
    }

    /// Saves settings from the UI. The pairing token is kept: only
    /// [`Core::new_bridge_token`] changes it, so a stale copy in the UI cannot undo that.
    pub fn save_settings(self: &Arc<Self>, mut settings: Settings) -> Settings {
        settings.bridge_token = self.lock().settings.bridge_token.clone();
        self.store_settings(settings)
    }

    /// Replaces the pairing token; the extension must be paired again.
    pub fn new_bridge_token(self: &Arc<Self>) -> Settings {
        let mut settings = self.settings();
        settings.bridge_token = crate::settings::new_token();
        self.store_settings(settings)
    }

    fn store_settings(self: &Arc<Self>, settings: Settings) -> Settings {
        let settings = settings.normalized();
        {
            let mut g = self.lock();
            g.settings = settings.clone();
            let _ = write_json(&self.paths.settings_file, &g.settings);
        }
        if settings.bridge_enabled {
            crate::bridge::start(self.clone());
        }
        self.schedule();
        settings
    }

    pub fn add_urls(self: &Arc<Self>, urls: Vec<String>, folder: String, preset: Preset) {
        {
            let mut g = self.lock();
            // Remember the last folder and preset for next time.
            g.settings.default_folder = folder.clone();
            g.settings.preset = preset;
            let _ = write_json(&self.paths.settings_file, &g.settings);
            let subtitles = g.settings.subtitles;
            for url in urls {
                let url = url.trim();
                if !url.is_empty() {
                    g.items
                        .push(Item::new(url.to_string(), folder.clone(), preset, subtitles));
                }
            }
            self.commit(&g);
        }
        self.kick_fetches();
    }

    /// A link sent by the browser extension: queued with the current folder and preset.
    pub fn add_from_browser(self: &Arc<Self>, url: String) {
        let (folder, preset) = {
            let g = self.lock();
            (g.settings.default_folder.clone(), g.settings.preset)
        };
        self.add_urls(vec![url], folder, preset);
    }

    /// The cookie file for `url`: a private copy of the saved login of its
    /// site, made at `dest`, plus the browser's user agent.
    pub fn auth_for(&self, url: &str, dest: &Path) -> Option<(PathBuf, Option<String>)> {
        let (file, agent) = self.jar.for_url(url)?;
        crate::sites::private_copy(&file, dest).map(|copy| (copy, agent))
    }

    /// Start metadata lookups for every item still waiting for one.
    pub fn kick_fetches(self: &Arc<Self>) {
        if !self.binaries_ready() {
            return;
        }
        let todo: Vec<(String, String)> = {
            let mut g = self.lock();
            if g.updating {
                return;
            }
            let todo: Vec<(String, String)> = g
                .items
                .iter()
                .filter(|i| i.status == Status::Fetching && !g.fetching.contains(&i.id))
                .map(|i| (i.id.clone(), i.url.clone()))
                .collect();
            for (id, _) in &todo {
                g.fetching.insert(id.clone());
            }
            todo
        };
        for (id, url) in todo {
            tauri::async_runtime::spawn(downloader::fetch_info(self.clone(), id, url));
        }
    }

    /// Replace a `Fetching` placeholder with the real item, or with one item per playlist entry.
    pub fn apply_fetch(&self, id: &str, result: Result<Vec<Entry>, String>) {
        let mut g = self.lock();
        g.fetching.remove(id);
        let Some(idx) = g.items.iter().position(|i| i.id == id) else {
            return; // removed while fetching
        };
        if g.items[idx].status != Status::Fetching {
            return;
        }
        match result {
            Ok(entries) => {
                let base = g.items[idx].clone();
                let new_items: Vec<Item> = entries
                    .into_iter()
                    .enumerate()
                    .map(|(n, e)| {
                        let mut it = base.clone();
                        if n > 0 {
                            it.id = new_id();
                        }
                        it.url = e.url;
                        it.thumbnail = e.thumbnail;
                        it.error = None;
                        it.login_hint = false;
                        if e.nested {
                            // A channel tab or similar: look it up again to get its videos.
                            it.title = None;
                            it.status = Status::Fetching;
                        } else {
                            it.title = Some(e.title);
                            it.status = Status::Queued;
                        }
                        it
                    })
                    .collect();
                g.items.splice(idx..=idx, new_items);
            }
            Err(message) => {
                let it = &mut g.items[idx];
                it.status = Status::Error;
                it.set_error(message);
            }
        }
        self.commit(&g);
    }

    /// Start queued items, top of the list first, up to the concurrency limit.
    pub fn schedule(self: &Arc<Self>) {
        if !self.binaries_ready() {
            return;
        }
        let jobs = {
            let mut g = self.lock();
            if g.updating {
                return;
            }
            let max = g.settings.max_concurrent.clamp(1, 3) as usize;
            let sub_langs = g.settings.sub_langs.clone();
            let mut jobs = Vec::new();
            let Inner { items, running, .. } = &mut *g;
            // Two processes on the same URL and folder would write the same .part file.
            let mut busy: HashSet<(String, String)> = items
                .iter()
                .filter(|i| running.contains_key(&i.id))
                .map(|i| (i.url.clone(), i.folder.clone()))
                .collect();
            for it in items.iter_mut() {
                if running.len() >= max {
                    break;
                }
                // An item still in `running` has a process that has not exited yet.
                if it.status != Status::Queued || running.contains_key(&it.id) {
                    continue;
                }
                if !busy.insert((it.url.clone(), it.folder.clone())) {
                    continue; // starts after the duplicate finishes
                }
                it.status = Status::Downloading;
                it.error = None;
                it.clear_live_stats();
                let cancelled = Arc::new(AtomicBool::new(false));
                running.insert(
                    it.id.clone(),
                    Running {
                        pid: None,
                        cancelled: cancelled.clone(),
                    },
                );
                jobs.push(Job {
                    id: it.id.clone(),
                    url: it.url.clone(),
                    folder: it.folder.clone(),
                    preset: it.preset,
                    sub_langs: it.subtitles.then(|| sub_langs.clone()),
                    cancelled,
                });
            }
            if !jobs.is_empty() {
                self.commit(&g);
            }
            jobs
        };
        for job in jobs {
            tauri::async_runtime::spawn(downloader::run(self.clone(), job));
        }
    }

    pub fn set_pid(&self, id: &str, pid: u32) {
        if let Some(r) = self.lock().running.get_mut(id) {
            r.pid = Some(pid);
        }
    }

    pub fn on_progress(&self, id: &str, p: Progress) {
        let mut g = self.lock();
        let Some(it) = g.items.iter_mut().find(|i| i.id == id) else {
            return;
        };
        if !it.status.is_running() {
            return;
        }
        let was_processing = it.status == Status::Processing;
        it.status = Status::Downloading;
        if p.percent.is_some() {
            it.percent = p.percent;
        }
        it.downloaded = p.downloaded;
        it.total = p.total;
        it.speed = p.speed;
        it.eta = p.eta;
        let event = ProgressEvent {
            id: it.id.clone(),
            status: it.status,
            percent: it.percent,
            downloaded: it.downloaded,
            total: it.total,
            speed: it.speed,
            eta: it.eta,
        };
        if was_processing {
            self.commit(&g);
        } else {
            let _ = self.app.emit("item-progress", event);
        }
    }

    pub fn on_processing(&self, id: &str) {
        let mut g = self.lock();
        if let Some(it) = g.items.iter_mut().find(|i| i.id == id) {
            if it.status == Status::Downloading {
                it.status = Status::Processing;
                it.clear_live_stats();
            }
        }
        self.commit(&g);
    }

    /// Called by the worker when the yt-dlp process has exited.
    pub fn finish(self: &Arc<Self>, job: &Job, outcome: Outcome) {
        let mut notify: Option<(String, String)> = None;
        let mut retry_attempt: Option<u32> = None;
        {
            let mut g = self.lock();
            if g
                .running
                .get(&job.id)
                .is_some_and(|r| Arc::ptr_eq(&r.cancelled, &job.cancelled))
            {
                g.running.remove(&job.id);
            }
            let cancelled = job.cancelled.load(Ordering::SeqCst);
            let notify_on = g.settings.notify;
            let lang = g.settings.language.clone();
            let path_file = self.path_file(&job.id);
            if let Some(it) = g.items.iter_mut().find(|i| i.id == job.id) {
                // When paused or removed, the pause/remove code already set the status.
                if !cancelled && it.status.is_running() {
                    it.clear_live_stats();
                    match outcome {
                        Outcome::Success => {
                            it.status = Status::Done;
                            it.percent = Some(100.0);
                            it.error = None;
                            it.login_hint = false;
                            it.attempt = 0;
                            it.filepath = std::fs::read_to_string(&path_file).ok().and_then(|s| {
                                s.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string())
                            });
                            if notify_on {
                                let title = it.title.clone().unwrap_or_else(|| it.url.clone());
                                notify = Some((lang, title));
                            }
                        }
                        Outcome::Failed { message, network } => {
                            it.attempt += 1;
                            it.set_error(message);
                            if network && it.attempt <= MAX_RETRIES {
                                it.status = Status::Retrying;
                                retry_attempt = Some(it.attempt);
                            } else {
                                it.status = Status::Error;
                            }
                        }
                        Outcome::Cancelled => it.status = Status::Paused,
                    }
                }
            }
            let _ = std::fs::remove_file(&path_file);
            self.commit(&g);
        }

        if let Some((lang, title)) = notify {
            self.notify_done(&lang, &title);
        }
        if let Some(attempt) = retry_attempt {
            self.retry_later(job.id.clone(), attempt);
        }
        self.schedule();
    }

    fn retry_later(self: &Arc<Self>, id: String, attempt: u32) {
        let core = self.clone();
        tauri::async_runtime::spawn(async move {
            let secs = match attempt {
                1 => 5,
                2 => 15,
                _ => 60,
            };
            tokio::time::sleep(Duration::from_secs(secs)).await;
            {
                let mut g = core.lock();
                if let Some(it) = g.items.iter_mut().find(|i| i.id == id) {
                    // Skip if the user paused or restarted it in the meantime.
                    if it.status == Status::Retrying && it.attempt == attempt {
                        it.status = Status::Queued;
                    }
                }
                core.commit(&g);
            }
            core.schedule();
        });
    }

    fn notify_done(&self, lang: &str, title: &str) {
        use tauri_plugin_notification::NotificationExt;
        let heading = if lang == "en" {
            "Download complete"
        } else {
            "โหลดเสร็จแล้ว"
        };
        let _ = self
            .app
            .notification()
            .builder()
            .title(heading)
            .body(title)
            .show();
    }

    pub fn start(self: &Arc<Self>, ids: &[String]) {
        {
            let mut g = self.lock();
            for it in g.items.iter_mut().filter(|i| ids.contains(&i.id)) {
                if matches!(it.status, Status::Paused | Status::Error | Status::Retrying) {
                    // Items that never got metadata need to fetch it first.
                    it.status = if it.title.is_none() {
                        Status::Fetching
                    } else {
                        Status::Queued
                    };
                    it.error = None;
                    it.login_hint = false;
                    it.attempt = 0;
                }
            }
            self.commit(&g);
        }
        self.kick_fetches();
        self.schedule();
    }

    pub fn start_all(self: &Arc<Self>) {
        let ids: Vec<String> = self.lock().items.iter().map(|i| i.id.clone()).collect();
        self.start(&ids);
    }

    /// Pause the given items. Running processes are killed; the `.part` file stays for resume.
    pub fn pause(&self, ids: &[String]) {
        let pids = {
            let mut g = self.lock();
            let mut pids = Vec::new();
            let Inner { items, running, .. } = &mut *g;
            for it in items.iter_mut().filter(|i| ids.contains(&i.id)) {
                if matches!(
                    it.status,
                    Status::Fetching
                        | Status::Queued
                        | Status::Downloading
                        | Status::Processing
                        | Status::Retrying
                ) {
                    it.status = Status::Paused;
                    it.clear_live_stats();
                    if let Some(r) = running.get(&it.id) {
                        r.cancelled.store(true, Ordering::SeqCst);
                        pids.extend(r.pid);
                    }
                }
            }
            self.commit(&g);
            pids
        };
        for pid in pids {
            proc::kill_tree(pid);
        }
    }

    pub fn pause_all(&self) {
        let ids: Vec<String> = self.lock().items.iter().map(|i| i.id.clone()).collect();
        self.pause(&ids);
    }

    pub fn remove(self: &Arc<Self>, ids: &[String]) {
        let pids = {
            let mut g = self.lock();
            let mut pids = Vec::new();
            for id in ids {
                if let Some(r) = g.running.get(id) {
                    r.cancelled.store(true, Ordering::SeqCst);
                    pids.extend(r.pid);
                }
            }
            g.items.retain(|i| !ids.contains(&i.id));
            self.commit(&g);
            pids
        };
        for pid in pids {
            proc::kill_tree(pid);
        }
    }

    pub fn clear_finished(&self) {
        let mut g = self.lock();
        g.items.retain(|i| i.status != Status::Done);
        self.commit(&g);
    }

    /// Reorder to match `ids`. Items missing from `ids` keep their relative order at the end.
    pub fn reorder(self: &Arc<Self>, ids: &[String]) {
        {
            let mut g = self.lock();
            let pos: HashMap<&str, usize> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| (id.as_str(), i))
                .collect();
            g.items
                .sort_by_key(|it| pos.get(it.id.as_str()).copied().unwrap_or(usize::MAX));
            self.commit(&g);
        }
        self.schedule();
    }

    /// Stop every running process when the app exits. Interrupted items resume on next launch.
    pub fn shutdown(&self) {
        let pids: Vec<u32> = {
            let g = self.lock();
            let _ = write_json(&self.paths.queue_file, &g.items);
            g.running
                .values()
                .inspect(|r| r.cancelled.store(true, Ordering::SeqCst))
                .filter_map(|r| r.pid)
                .collect()
        };
        for pid in pids {
            proc::kill_tree(pid);
        }
    }
}
