//! Builds yt-dlp command lines. Pure functions so they are easy to test.

use crate::settings::Preset;
use std::path::Path;

/// Marker printed in front of every progress line so we can tell it apart from other output.
pub const PROGRESS_PREFIX: &str = "PROGRESS ";

/// Arguments for downloading one video.
///
/// * `sub_langs` - `Some("th,en")` to download and embed subtitles, `None` to skip them.
/// * `path_file` - yt-dlp appends the final file path to this file when it is done.
pub fn download_args(
    url: &str,
    folder: &str,
    preset: Preset,
    sub_langs: Option<&str>,
    ffmpeg_dir: &Path,
    path_file: &Path,
) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut push = |items: &[&str]| a.extend(items.iter().map(|s| s.to_string()));

    push(&["--ignore-config", "--no-playlist", "--continue", "--no-mtime"]);
    push(&["-P", folder, "-o", "%(title).150B [%(id)s].%(ext)s", "--windows-filenames"]);
    // Short in-process retries with backoff. If they run out, yt-dlp exits and the
    // app's own retry restarts it, which also re-extracts expired media URLs.
    // The .part file lets every restart resume.
    push(&[
        "--retries",
        "10",
        "--fragment-retries",
        "10",
        "--retry-sleep",
        "exp=1:30",
        "--retry-sleep",
        "fragment:exp=1:30",
        "--socket-timeout",
        "30",
    ]);
    let ffmpeg_dir = ffmpeg_dir.to_string_lossy();
    let template = format!("download:{PROGRESS_PREFIX}%(progress)j");
    let path_file = path_file.to_string_lossy();
    push(&["--ffmpeg-location", &*ffmpeg_dir]);
    push(&[
        "--newline",
        "--progress-delta",
        "0.5",
        "--progress-template",
        template.as_str(),
        "--encoding",
        "utf-8",
    ]);
    push(&["--print-to-file", "after_move:%(filepath)s", &*path_file]);

    // H.264 + AAC plays everywhere; AV1 and Opus in mp4 fail on older players and TVs.
    // Other codecs are still used when a site has nothing else.
    match preset {
        Preset::Best => push(&["-S", "vcodec:h264,acodec:aac,ext:mp4:m4a", "--merge-output-format", "mp4"]),
        Preset::P1080 => push(&["-S", "res:1080,vcodec:h264,acodec:aac,ext:mp4:m4a", "--merge-output-format", "mp4"]),
        Preset::P720 => push(&["-S", "res:720,vcodec:h264,acodec:aac,ext:mp4:m4a", "--merge-output-format", "mp4"]),
        Preset::Mp3 => push(&["-x", "--audio-format", "mp3", "--audio-quality", "0"]),
    }

    // Subtitles cannot be embedded into an mp3, so skip them for audio.
    if let (Some(langs), false) = (sub_langs, preset == Preset::Mp3) {
        push(&["--write-subs", "--sub-langs", langs, "--embed-subs"]);
    }

    push(&["--", url]);
    a
}

/// Arguments for reading title/thumbnail and expanding playlists, without downloading.
pub fn info_args(url: &str) -> Vec<String> {
    [
        "--ignore-config",
        "-J",
        "--flat-playlist",
        // A watch URL that also carries `&list=` means "this video", not the whole playlist.
        "--no-playlist",
        "--no-warnings",
        "--encoding",
        "utf-8",
        "--",
        url,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn args(preset: Preset, subs: Option<&str>) -> Vec<String> {
        download_args(
            "https://example.com/v",
            "C:\\Downloads",
            preset,
            subs,
            &PathBuf::from("C:\\bin"),
            &PathBuf::from("C:\\tmp\\a.path"),
        )
    }

    fn has_pair(a: &[String], k: &str, v: &str) -> bool {
        a.windows(2).any(|w| w[0] == k && w[1] == v)
    }

    #[test]
    fn url_is_last_after_separator() {
        let a = args(Preset::Best, None);
        assert_eq!(a[a.len() - 2], "--");
        assert_eq!(a[a.len() - 1], "https://example.com/v");
    }

    #[test]
    fn resume_and_retry_flags_present() {
        let a = args(Preset::Best, None);
        assert!(a.contains(&"--continue".to_string()));
        assert!(has_pair(&a, "--retries", "10"));
        assert!(has_pair(&a, "--fragment-retries", "10"));
        assert!(has_pair(&a, "--retry-sleep", "fragment:exp=1:30"));
        assert!(has_pair(&a, "-P", "C:\\Downloads"));
        assert!(has_pair(&a, "--ffmpeg-location", "C:\\bin"));
    }

    #[test]
    fn presets_map_to_format_sort() {
        assert!(has_pair(&args(Preset::Best, None), "-S", "vcodec:h264,acodec:aac,ext:mp4:m4a"));
        assert!(has_pair(&args(Preset::P1080, None), "-S", "res:1080,vcodec:h264,acodec:aac,ext:mp4:m4a"));
        assert!(has_pair(&args(Preset::P720, None), "-S", "res:720,vcodec:h264,acodec:aac,ext:mp4:m4a"));
        let mp3 = args(Preset::Mp3, None);
        assert!(mp3.contains(&"-x".to_string()));
        assert!(has_pair(&mp3, "--audio-format", "mp3"));
    }

    #[test]
    fn subtitles_only_when_enabled_and_not_mp3() {
        assert!(!args(Preset::Best, None).contains(&"--write-subs".to_string()));
        let with = args(Preset::Best, Some("th,en"));
        assert!(has_pair(&with, "--sub-langs", "th,en"));
        assert!(with.contains(&"--embed-subs".to_string()));
        assert!(!args(Preset::Mp3, Some("th,en")).contains(&"--write-subs".to_string()));
    }

    #[test]
    fn info_args_end_with_url() {
        let a = info_args("https://example.com/p");
        assert!(a.contains(&"-J".to_string()));
        assert_eq!(a.last().unwrap(), "https://example.com/p");
    }
}
