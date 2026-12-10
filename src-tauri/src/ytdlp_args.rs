//! Builds yt-dlp command lines. Pure functions so they are easy to test.

use crate::settings::Preset;
use std::path::Path;

/// Marker printed in front of every progress line so we can tell it apart from other output.
pub const PROGRESS_PREFIX: &str = "PROGRESS ";

/// Everything that is not a letter or a digit, as a Python regex for yt-dlp.
/// `\w` covers letters and digits of every script but not the combining marks
/// that Thai vowels and tones, Japanese voiced kana and other scripts need,
/// so those ranges are listed. `\w` also matches `_`, which is removed too.
const NOT_LETTER_OR_DIGIT: &str = concat!(
    r"[^\w",
    r"\u0300-\u036F", // Latin accents
    r"\u0591-\u05C7\u0610-\u061A\u064B-\u065F\u0670", // Hebrew, Arabic
    r"\u0900-\u0DFF", // Indic scripts
    r"\u0E01-\u0E3A\u0E40-\u0E4E\u0E50-\u0E59", // Thai without its symbols
    r"\u0E80-\u0EFF\u1000-\u109F\u1780-\u17D3", // Lao, Myanmar, Khmer
    r"\u3099\u309A", // Japanese voiced marks
    r"]+|_+",
);

/// Output name: the title with symbols removed, then the id with symbols removed.
/// The id keeps two videos with the same title apart. A title made only of
/// symbols or emoji leaves just the id.
const FILE_NAME: &str = "%(file_title&{} |).150B%(file_id)s.%(ext)s";

/// A browser login for sites that need one, sent by the extension.
#[derive(Clone, Copy)]
pub struct Auth<'a> {
    pub cookies: &'a Path,
    pub user_agent: Option<&'a str>,
}

fn push_auth(a: &mut Vec<String>, auth: Option<Auth>) {
    if let Some(auth) = auth {
        a.push("--cookies".into());
        a.push(auth.cookies.to_string_lossy().into_owned());
        if let Some(agent) = auth.user_agent {
            a.push("--user-agent".into());
            a.push(agent.into());
        }
    }
}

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
    auth: Option<Auth>,
) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut push = |items: &[&str]| a.extend(items.iter().map(|s| s.to_string()));

    push(&["--ignore-config", "--no-playlist", "--continue", "--no-mtime"]);
    push(&["-P", folder, "-o", FILE_NAME, "--windows-filenames"]);
    // File names keep only letters and digits. Symbols and emoji in titles have
    // caused save errors on Windows. The title shown in the app is not changed.
    push(&["--parse-metadata", "title:(?s)(?P<file_title>.+)"]);
    push(&["--parse-metadata", "id:(?P<file_id>.+)"]);
    push(&["--replace-in-metadata", "file_title", NOT_LETTER_OR_DIGIT, " "]);
    push(&["--replace-in-metadata", "file_title", r"^\s+|\s+$", ""]);
    push(&["--replace-in-metadata", "file_title", r"\s+", " "]);
    push(&["--replace-in-metadata", "file_id", "[^0-9A-Za-z]+", ""]);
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
    // `res:N` means "the highest resolution up to N", so a 4K preset on a 1080p
    // video downloads 1080p. Above 1080p sites only have VP9 or AV1.
    const COMPAT: &str = "vcodec:h264,acodec:aac,ext:mp4:m4a";
    let sort = match preset {
        Preset::Best => Some(COMPAT.to_string()),
        Preset::P4320 => Some(format!("res:4320,{COMPAT}")),
        Preset::P2160 => Some(format!("res:2160,{COMPAT}")),
        Preset::P1440 => Some(format!("res:1440,{COMPAT}")),
        Preset::P1080 => Some(format!("res:1080,{COMPAT}")),
        Preset::P720 => Some(format!("res:720,{COMPAT}")),
        Preset::Mp3 => None,
    };
    match &sort {
        Some(sort) => push(&["-S", sort, "--merge-output-format", "mp4"]),
        None => push(&["-x", "--audio-format", "mp3", "--audio-quality", "0"]),
    }

    // Subtitles cannot be embedded into an mp3, so skip them for audio.
    if let (Some(langs), false) = (sub_langs, preset == Preset::Mp3) {
        push(&["--write-subs", "--sub-langs", langs, "--embed-subs"]);
    }

    push_auth(&mut a, auth);
    a.extend(["--".to_string(), url.to_string()]);
    a
}

/// Arguments for reading title/thumbnail and expanding playlists, without downloading.
pub fn info_args(url: &str, auth: Option<Auth>) -> Vec<String> {
    let mut a: Vec<String> = [
        "--ignore-config",
        "-J",
        "--flat-playlist",
        // A watch URL that also carries `&list=` means "this video", not the whole playlist.
        "--no-playlist",
        "--no-warnings",
        "--encoding",
        "utf-8",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    push_auth(&mut a, auth);
    a.extend(["--".to_string(), url.to_string()]);
    a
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
            None,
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
        assert!(has_pair(&args(Preset::P1440, None), "-S", "res:1440,vcodec:h264,acodec:aac,ext:mp4:m4a"));
        assert!(has_pair(&args(Preset::P2160, None), "-S", "res:2160,vcodec:h264,acodec:aac,ext:mp4:m4a"));
        assert!(has_pair(&args(Preset::P4320, None), "-S", "res:4320,vcodec:h264,acodec:aac,ext:mp4:m4a"));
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
    fn file_names_use_the_cleaned_title_and_id() {
        let a = args(Preset::Best, None);
        assert!(has_pair(&a, "-o", "%(file_title&{} |).150B%(file_id)s.%(ext)s"));
        let pos = |flag: &str, field: &str| {
            a.windows(2).position(|w| w[0] == flag && w[1].starts_with(field))
        };
        // The copies must exist before they are cleaned.
        assert!(pos("--parse-metadata", "title:") < pos("--replace-in-metadata", "file_title"));
        assert!(pos("--parse-metadata", "id:") < pos("--replace-in-metadata", "file_id"));
        assert!(NOT_LETTER_OR_DIGIT.starts_with(r"[^\w"));
        assert!(NOT_LETTER_OR_DIGIT.ends_with("]+|_+"));
    }

    #[test]
    fn info_args_end_with_url() {
        let a = info_args("https://example.com/p", None);
        assert!(a.contains(&"-J".to_string()));
        assert_eq!(a.last().unwrap(), "https://example.com/p");
        assert!(!a.contains(&"--cookies".to_string()));
    }

    #[test]
    fn browser_login_is_passed_before_the_url() {
        let cookies = PathBuf::from("C:\\tmp\\x.cookies");
        let auth = Auth {
            cookies: &cookies,
            user_agent: Some("UA/1"),
        };
        for a in [
            info_args("https://x.com/a/status/1", Some(auth)),
            download_args(
                "https://x.com/a/status/1",
                "C:\\Downloads",
                Preset::Best,
                None,
                &PathBuf::from("C:\\bin"),
                &PathBuf::from("C:\\tmp\\a.path"),
                Some(auth),
            ),
        ] {
            assert!(has_pair(&a, "--cookies", "C:\\tmp\\x.cookies"));
            assert!(has_pair(&a, "--user-agent", "UA/1"));
            assert_eq!(a[a.len() - 2], "--");
        }
    }
}
