//! Parses yt-dlp output lines and classifies errors. Pure functions.

use crate::ytdlp_args::PROGRESS_PREFIX;
use serde_json::Value;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Progress {
    pub percent: Option<f64>,
    pub downloaded: Option<u64>,
    pub total: Option<u64>,
    /// Bytes per second.
    pub speed: Option<f64>,
    /// Seconds left.
    pub eta: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Progress(Progress),
    /// ffmpeg post-processing (merging, converting, embedding) started.
    Processing,
    Other,
}

fn as_u64(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64))
}

pub fn parse_line(line: &str) -> Line {
    let line = line.trim();
    if let Some(json) = line.strip_prefix(PROGRESS_PREFIX) {
        let Ok(v) = serde_json::from_str::<Value>(json) else {
            return Line::Other;
        };
        let downloaded = as_u64(&v["downloaded_bytes"]);
        let total = as_u64(&v["total_bytes"]).or_else(|| as_u64(&v["total_bytes_estimate"]));
        let percent = match (downloaded, total) {
            (Some(d), Some(t)) if t > 0 => Some(d as f64 / t as f64 * 100.0),
            _ => match (as_u64(&v["fragment_index"]), as_u64(&v["fragment_count"])) {
                (Some(i), Some(c)) if c > 0 => Some(i as f64 / c as f64 * 100.0),
                _ => None,
            },
        }
        .map(|p| p.clamp(0.0, 100.0));
        return Line::Progress(Progress {
            percent,
            downloaded,
            total,
            speed: v["speed"].as_f64(),
            eta: as_u64(&v["eta"]),
        });
    }
    const POST: [&str; 4] = ["[Merger]", "[ExtractAudio]", "[EmbedSubtitle]", "[Fixup"];
    if POST.iter().any(|p| line.starts_with(p)) {
        return Line::Processing;
    }
    Line::Other
}

/// One video found by `yt-dlp -J`.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    /// The entry is itself a playlist (e.g. a channel's Videos tab) and must be expanded again.
    pub nested: bool,
}

fn is_nested_playlist(e: &Value) -> bool {
    e["_type"] == "playlist" || e["ie_key"].as_str().is_some_and(|k| k.ends_with("Tab"))
}

fn thumbnail_of(v: &Value) -> Option<String> {
    v["thumbnail"].as_str().map(String::from).or_else(|| {
        v["thumbnails"]
            .as_array()
            .and_then(|a| a.last())
            .and_then(|t| t["url"].as_str())
            .map(String::from)
    })
}

/// Turns `yt-dlp -J --flat-playlist` output into one entry per video.
pub fn parse_info(original_url: &str, v: &Value) -> Result<Vec<Entry>, String> {
    if v["_type"] == "playlist" {
        let entries: Vec<Entry> = v["entries"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|e| {
                        let url = e["url"].as_str().or(e["webpage_url"].as_str())?.to_string();
                        let title = e["title"].as_str().map(String::from).unwrap_or_else(|| url.clone());
                        Some(Entry {
                            url,
                            title,
                            thumbnail: thumbnail_of(e),
                            nested: is_nested_playlist(e),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        if entries.is_empty() {
            return Err("Playlist is empty".into());
        }
        return Ok(entries);
    }
    Ok(vec![Entry {
        url: original_url.to_string(),
        title: v["title"].as_str().unwrap_or(original_url).to_string(),
        thumbnail: thumbnail_of(v),
        nested: false,
    }])
}

/// The text to classify: the `ERROR:` lines only, so an earlier harmless
/// warning (for example a timed-out retry) cannot make a permanent failure look
/// like a network one. Falls back to everything when yt-dlp printed no error.
pub fn error_text(stderr_lines: &[String]) -> String {
    let errors: Vec<&str> = stderr_lines
        .iter()
        .filter(|l| l.contains("ERROR:"))
        .map(String::as_str)
        .collect();
    if errors.is_empty() {
        stderr_lines.join("\n")
    } else {
        errors.join("\n")
    }
}

/// True when the failure looks like a dropped connection, so it is worth retrying later.
/// The site wants a logged-in browser (or blocked the request as a bot).
/// Retrying does not help; sending the link from the browser extension does.
pub fn needs_login(error_text: &str) -> bool {
    let s = error_text.to_lowercase();
    const LOGIN: [&str; 12] = [
        "login required",
        "log in",
        "login to",
        "logged-in",
        "sign in",
        "--cookies",
        "authentication",
        "rate-limit reached",
        "requested content is not available",
        "empty media response",
        "cookies are needed",
        "you need to log",
    ];
    LOGIN.iter().any(|p| s.contains(p))
}

pub fn is_network_error(error_text: &str) -> bool {
    if needs_login(error_text) {
        return false;
    }
    let s = error_text.to_lowercase();
    const PERMANENT: [&str; 8] = [
        "video unavailable",
        "private video",
        "unsupported url",
        "is not a valid url",
        "has been removed",
        "copyright",
        "members-only",
        "requested format is not available",
    ];
    if PERMANENT.iter().any(|p| s.contains(p)) {
        return false;
    }
    // HTTP 4xx means the request itself is wrong, except timeout and rate limit.
    if s.contains("http error 4") && !s.contains("http error 408") && !s.contains("http error 429")
    {
        return false;
    }
    const NETWORK: [&str; 16] = [
        "http error 429",
        "http error 408",
        "timed out",
        "timeout",
        "connection",
        "getaddrinfo",
        "name resolution",
        "temporary failure",
        "network is unreachable",
        "unable to download",
        "urlopen error",
        "incompleteread",
        "remote end closed",
        "http error 5",
        "winerror 10054",
        "errno 11001",
    ];
    NETWORK.iter().any(|p| s.contains(p))
}

/// Picks the most useful line from stderr to show the user.
pub fn error_summary(stderr_lines: &[String], exit_code: Option<i32>) -> String {
    stderr_lines
        .iter()
        .rev()
        .find(|l| l.contains("ERROR:"))
        .or_else(|| stderr_lines.iter().rev().find(|l| !l.trim().is_empty()))
        .map(|l| l.trim().trim_prefix("ERROR:").trim().to_string())
        .unwrap_or_else(|| match exit_code {
            Some(c) => format!("yt-dlp exited with code {c}"),
            None => "yt-dlp was stopped".into(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_progress_with_total() {
        let l = r#"PROGRESS {"status": "downloading", "downloaded_bytes": 500, "total_bytes": 1000, "speed": 250.5, "eta": 2}"#;
        let Line::Progress(p) = parse_line(l) else { panic!("not progress") };
        assert_eq!(p.percent, Some(50.0));
        assert_eq!(p.downloaded, Some(500));
        assert_eq!(p.total, Some(1000));
        assert_eq!(p.speed, Some(250.5));
        assert_eq!(p.eta, Some(2));
    }

    #[test]
    fn falls_back_to_estimate_and_fragments() {
        let est = r#"PROGRESS {"downloaded_bytes": 10, "total_bytes": null, "total_bytes_estimate": 40.0, "speed": null, "eta": null}"#;
        let Line::Progress(p) = parse_line(est) else { panic!() };
        assert_eq!(p.percent, Some(25.0));
        assert_eq!(p.speed, None);

        let frag = r#"PROGRESS {"downloaded_bytes": 10, "fragment_index": 3, "fragment_count": 4}"#;
        let Line::Progress(p) = parse_line(frag) else { panic!() };
        assert_eq!(p.percent, Some(75.0));
    }

    #[test]
    fn detects_post_processing_and_other() {
        assert_eq!(parse_line("[Merger] Merging formats into \"a.mp4\""), Line::Processing);
        assert_eq!(parse_line("[ExtractAudio] Destination: a.mp3"), Line::Processing);
        assert_eq!(parse_line("[youtube] abc: Downloading webpage"), Line::Other);
        assert_eq!(parse_line("PROGRESS not-json"), Line::Other);
    }

    #[test]
    fn classifies_errors() {
        assert!(is_network_error("ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>"));
        assert!(is_network_error("ERROR: [download] Got error: The read operation timed out"));
        assert!(!is_network_error("ERROR: [youtube] abc: Video unavailable"));
        assert!(!is_network_error("ERROR: Unsupported URL: https://example.com"));
        assert!(!is_network_error("ERROR: Unable to download webpage: HTTP Error 404: Not Found"));
        assert!(is_network_error("ERROR: Unable to download webpage: HTTP Error 429: Too Many Requests"));
        assert!(is_network_error("ERROR: Unable to download webpage: HTTP Error 503"));
    }

    #[test]
    fn spots_login_walls() {
        let ig = "ERROR: [Instagram] C1: Requested content is not available, rate-limit reached or login required. Use --cookies, --cookies-from-browser, --username and --password, --netrc-cmd, or --netrc (instagram) to provide account credentials";
        assert!(needs_login(ig));
        assert!(!is_network_error(ig));
        assert!(needs_login("ERROR: [twitter] 1: NSFW tweet requires authentication. Use --cookies"));
        assert!(needs_login("ERROR: [facebook] 1: This video is only available for registered users. Use --cookies"));
        assert!(!needs_login("ERROR: Unable to download webpage: HTTP Error 429: Too Many Requests"));
        assert!(!needs_login("ERROR: [youtube] abc: Video unavailable"));
    }

    #[test]
    fn warnings_do_not_count_as_the_error() {
        let lines = vec![
            "WARNING: [youtube] Read timed out, retrying".to_string(),
            "ERROR: [youtube] abc: Requested format is not available".to_string(),
        ];
        assert!(!is_network_error(&error_text(&lines)));
        let no_error = vec!["something connection reset".to_string()];
        assert!(is_network_error(&error_text(&no_error)));
    }

    #[test]
    fn marks_nested_playlists() {
        let v = serde_json::json!({
            "_type": "playlist",
            "entries": [
                {"url": "https://y/@c/videos", "ie_key": "YoutubeTab", "_type": "url"},
                {"url": "https://y/watch?v=1", "ie_key": "Youtube", "_type": "url"}
            ]
        });
        let e = parse_info("https://y/@c", &v).unwrap();
        assert!(e[0].nested);
        assert!(!e[1].nested);
    }

    #[test]
    fn parses_single_video_info() {
        let v = serde_json::json!({"_type": "video", "title": "เพลงไทย", "thumbnail": "https://i/t.jpg"});
        let e = parse_info("https://y/watch?v=1", &v).unwrap();
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].url, "https://y/watch?v=1");
        assert_eq!(e[0].title, "เพลงไทย");
        assert_eq!(e[0].thumbnail.as_deref(), Some("https://i/t.jpg"));
    }

    #[test]
    fn expands_playlist_and_skips_broken_entries() {
        let v = serde_json::json!({
            "_type": "playlist",
            "entries": [
                {"url": "https://y/1", "title": "One", "thumbnails": [{"url": "s"}, {"url": "l"}]},
                {"title": "no url"},
                {"url": "https://y/3"}
            ]
        });
        let e = parse_info("https://y/list", &v).unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].thumbnail.as_deref(), Some("l"));
        assert_eq!(e[1].title, "https://y/3");
        assert!(parse_info("x", &serde_json::json!({"_type": "playlist", "entries": []})).is_err());
    }

    #[test]
    fn summary_prefers_error_line() {
        let lines = vec![
            "WARNING: something".to_string(),
            "ERROR: [youtube] abc: Private video".to_string(),
            "".to_string(),
        ];
        assert_eq!(error_summary(&lines, Some(1)), "[youtube] abc: Private video");
        assert_eq!(error_summary(&[], Some(2)), "yt-dlp exited with code 2");
    }
}
