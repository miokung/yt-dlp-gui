//! Process helpers: spawn without a console window, tie children to the app's
//! lifetime, and kill a whole process tree.

use std::path::Path;
use std::process::Stdio;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A tokio command that never flashes a console window and talks UTF-8.
pub fn command(program: &Path) -> tokio::process::Command {
    let mut c = tokio::process::Command::new(program);
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    // Own process group, so `kill_tree` can reach yt-dlp's children too.
    #[cfg(unix)]
    c.process_group(0);
    c.env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null())
        .kill_on_drop(true);
    c
}

/// Puts a freshly spawned child into a job object that Windows kills when this
/// app exits for any reason (crash, Task Manager, logoff). Grandchildren such as
/// yt-dlp's Python process and ffmpeg join the job automatically.
pub fn tie_to_app(child: &tokio::process::Child) {
    #[cfg(windows)]
    if let Some(handle) = child.raw_handle() {
        job::assign(handle);
    }
    #[cfg(not(windows))]
    let _ = child;
}

#[cfg(windows)]
mod job {
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    struct Job(*mut c_void);
    // The handle is only passed to thread-safe Win32 calls.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    static JOB: OnceLock<Option<Job>> = OnceLock::new();

    fn handle() -> Option<*mut c_void> {
        JOB.get_or_init(|| unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const c_void,
                std::mem::size_of_val(&info) as u32,
            );
            // The handle is never closed: the OS closes it when the app exits,
            // which is what triggers the kill.
            (ok != 0).then_some(Job(h))
        })
        .as_ref()
        .map(|j| j.0)
    }

    pub fn assign(process: *mut c_void) {
        if let Some(job) = handle() {
            unsafe {
                AssignProcessToJobObject(job, process);
            }
        }
    }
}

/// Kills the process and its children (yt-dlp starts ffmpeg as a child).
/// Blocking: call it outside async hot paths or accept a short wait.
pub fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        // A negative pid signals the whole group that `command` created.
        let signal = |sig| unsafe { libc::kill(-(pid as i32), sig) == 0 };
        // Ask first: yt-dlp unpacks itself into a temp folder of about 70 MB
        // and only removes it when it can exit by itself.
        signal(libc::SIGTERM);
        for _ in 0..40 {
            if !signal(0) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        signal(libc::SIGKILL);
    }
}

/// Free bytes available to the user on the drive that holds `path`.
/// A folder that does not exist yet is checked through its nearest existing parent.
pub fn free_space(path: &Path) -> Option<u64> {
    let dir = path.ancestors().find(|p| p.is_dir())?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        (ok != 0).then_some(free)
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        let ok = unsafe { libc::statvfs(path.as_ptr(), &mut stat) };
        (ok == 0).then_some(stat.f_bavail as u64 * stat.f_frsize as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_reads_existing_and_missing_folders() {
        let tmp = std::env::temp_dir();
        assert!(free_space(&tmp).is_some_and(|n| n > 0));
        assert!(free_space(&tmp.join("no-such-folder-yet").join("deeper")).is_some());
        assert!(free_space(Path::new("")).is_none());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn kill_tree_stops_grandchildren() {
        use tokio::io::AsyncReadExt;
        // The shell plays yt-dlp and `sleep` plays ffmpeg. Both hold stdout open,
        // so it reaches end of file only when both are gone.
        let mut child = command(Path::new("/bin/sh"))
            .args(["-c", "sleep 30 & echo ready; wait"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let mut ready = [0u8; 6];
        stdout.read_exact(&mut ready).await.unwrap();
        kill_tree(child.id().unwrap());
        let mut rest = Vec::new();
        let eof = stdout.read_to_end(&mut rest);
        assert!(tokio::time::timeout(std::time::Duration::from_secs(5), eof).await.is_ok());
    }
}
