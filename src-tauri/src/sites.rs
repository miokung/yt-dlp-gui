//! Sites that often need the user's browser login (Facebook, Instagram, TikTok, X)
//! and the cookie files yt-dlp reads for them.
//!
//! The browser extension sends the cookies of one of these sites together with
//! a link. They are saved per site in `data/cookies/<site>.txt` and only ever
//! passed to yt-dlp for links of that same site.

use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Site {
    Facebook,
    Instagram,
    TikTok,
    X,
}

impl Site {
    pub const ALL: [Site; 4] = [Site::Facebook, Site::Instagram, Site::TikTok, Site::X];

    pub fn key(self) -> &'static str {
        match self {
            Site::Facebook => "facebook",
            Site::Instagram => "instagram",
            Site::TikTok => "tiktok",
            Site::X => "x",
        }
    }

    /// Domains whose cookies belong to this site's login.
    fn cookie_domains(self) -> &'static [&'static str] {
        match self {
            Site::Facebook => &["facebook.com"],
            Site::Instagram => &["instagram.com"],
            Site::TikTok => &["tiktok.com"],
            Site::X => &["x.com", "twitter.com"],
        }
    }

    /// Hosts of links to this site, short-link hosts included.
    fn link_domains(self) -> &'static [&'static str] {
        match self {
            Site::Facebook => &["facebook.com", "fb.watch", "fb.com"],
            Site::Instagram => &["instagram.com", "instagr.am"],
            Site::TikTok => &["tiktok.com"],
            Site::X => &["x.com", "twitter.com", "t.co"],
        }
    }
}

/// `host` is `domain` or one of its subdomains.
fn host_matches(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// The lower-case host of an http(s) URL.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?;
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

pub fn site_of(url: &str) -> Option<Site> {
    let host = host_of(url)?;
    Site::ALL
        .into_iter()
        .find(|s| s.link_domains().iter().any(|d| host_matches(&host, d)))
}

/// One cookie as the extension sends it (the shape of `chrome.cookies.Cookie`).
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Cookie {
    pub domain: String,
    pub name: String,
    pub value: String,
    #[serde(default = "root")]
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub host_only: bool,
    /// Unix seconds; missing for session cookies.
    #[serde(default)]
    pub expiration_date: Option<f64>,
}

fn root() -> String {
    "/".into()
}

/// A Netscape cookie file (the format of `--cookies`) with only the cookies
/// that belong to `site`. Cookies that would break the format are dropped.
pub fn netscape_file(site: Site, cookies: &[Cookie]) -> String {
    let mut out = String::from("# Netscape HTTP Cookie File\n# Sent by the yt-dlp GUI browser extension.\n\n");
    for c in cookies {
        let domain = c.domain.trim_start_matches('.').to_ascii_lowercase();
        if !site.cookie_domains().iter().any(|d| host_matches(&domain, d)) {
            continue;
        }
        let fields = [&c.domain, &c.name, &c.value, &c.path];
        if c.name.is_empty() || fields.iter().any(|f| f.contains(['\t', '\n', '\r'])) {
            continue;
        }
        let (domain, subdomains) = if c.host_only {
            (domain, "FALSE")
        } else {
            (format!(".{domain}"), "TRUE")
        };
        let expires = c.expiration_date.map_or(0, |e| e.max(0.0) as u64);
        let secure = if c.secure { "TRUE" } else { "FALSE" };
        out.push_str(&format!(
            "{domain}\t{subdomains}\t{}\t{secure}\t{expires}\t{}\t{}\n",
            c.path, c.name, c.value
        ));
    }
    out
}

/// Where the cookies and user agent of each site are kept.
pub struct Jar {
    dir: PathBuf,
}

impl Jar {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn cookies_path(&self, site: Site) -> PathBuf {
        self.dir.join(format!("{}.txt", site.key()))
    }

    fn agent_path(&self, site: Site) -> PathBuf {
        self.dir.join(format!("{}.agent", site.key()))
    }

    /// Replaces the saved login of `site`.
    pub fn save(&self, site: Site, cookies: &[Cookie], user_agent: Option<&str>) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let file = self.cookies_path(site);
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, netscape_file(site, cookies))?;
        std::fs::rename(&tmp, &file)?;
        match user_agent.map(str::trim).filter(|a| !a.is_empty() && !a.contains(['\n', '\r'])) {
            Some(agent) => std::fs::write(self.agent_path(site), agent)?,
            None => {
                let _ = std::fs::remove_file(self.agent_path(site));
            }
        }
        Ok(())
    }

    /// The saved cookie file and user agent for the site of `url`, if any.
    pub fn for_url(&self, url: &str) -> Option<(PathBuf, Option<String>)> {
        let site = site_of(url)?;
        let file = self.cookies_path(site);
        if !file.is_file() {
            return None;
        }
        let agent = std::fs::read_to_string(self.agent_path(site))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        Some((file, agent))
    }

    /// Sites with a saved login.
    pub fn saved(&self) -> Vec<&'static str> {
        Site::ALL
            .into_iter()
            .filter(|s| self.cookies_path(*s).is_file())
            .map(Site::key)
            .collect()
    }

    /// Deletes every saved login.
    pub fn forget(&self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// yt-dlp writes cookies back to the file it was given, so every process gets
/// its own copy and the saved file stays as the browser sent it.
pub fn private_copy(file: &Path, dest: &Path) -> Option<PathBuf> {
    std::fs::copy(file, dest).ok().map(|_| dest.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cookie(domain: &str, name: &str, value: &str, host_only: bool) -> Cookie {
        Cookie {
            domain: domain.into(),
            name: name.into(),
            value: value.into(),
            path: "/".into(),
            secure: true,
            host_only,
            expiration_date: Some(1_900_000_000.5),
        }
    }

    #[test]
    fn detects_sites() {
        assert_eq!(site_of("https://www.facebook.com/reel/123"), Some(Site::Facebook));
        assert_eq!(site_of("https://fb.watch/abc/"), Some(Site::Facebook));
        assert_eq!(site_of("https://m.facebook.com/watch/?v=1"), Some(Site::Facebook));
        assert_eq!(site_of("https://www.instagram.com/reel/Cx/"), Some(Site::Instagram));
        assert_eq!(site_of("https://vm.tiktok.com/ZM/"), Some(Site::TikTok));
        assert_eq!(site_of("https://www.tiktok.com/@u/video/1"), Some(Site::TikTok));
        assert_eq!(site_of("https://x.com/u/status/1"), Some(Site::X));
        assert_eq!(site_of("https://twitter.com/u/status/1"), Some(Site::X));
        assert_eq!(site_of("https://www.youtube.com/watch?v=1"), None);
        // Look-alike hosts are not the site.
        assert_eq!(site_of("https://notfacebook.com/x"), None);
        assert_eq!(site_of("https://facebook.com.evil.io/x"), None);
        assert_eq!(site_of("https://user@x.com:443/u"), Some(Site::X));
        assert_eq!(site_of("ftp://x.com/u"), None);
    }

    #[test]
    fn writes_only_the_sites_cookies() {
        let cookies = vec![
            cookie(".instagram.com", "sessionid", "abc", false),
            cookie("www.instagram.com", "csrftoken", "t", true),
            cookie(".facebook.com", "c_user", "1", false),
            cookie(".instagram.com", "bad", "a\tb", false),
        ];
        let file = netscape_file(Site::Instagram, &cookies);
        assert!(file.starts_with("# Netscape HTTP Cookie File"));
        assert!(file.contains(".instagram.com\tTRUE\t/\tTRUE\t1900000000\tsessionid\tabc\n"));
        assert!(file.contains("www.instagram.com\tFALSE\t/\tTRUE\t1900000000\tcsrftoken\tt\n"));
        assert!(!file.contains("c_user"));
        assert!(!file.contains("bad"));
    }

    #[test]
    fn jar_saves_and_finds_by_url() {
        let dir = std::env::temp_dir().join(format!("ytdlp-gui-jar-{}", std::process::id()));
        let jar = Jar::new(dir.clone());
        assert!(jar.for_url("https://x.com/a/status/1").is_none());
        jar.save(Site::X, &[cookie(".x.com", "auth_token", "z", false)], Some("UA/1"))
            .unwrap();
        let (file, agent) = jar.for_url("https://twitter.com/a/status/1").unwrap();
        assert!(std::fs::read_to_string(file).unwrap().contains("auth_token\tz"));
        assert_eq!(agent.as_deref(), Some("UA/1"));
        assert!(jar.for_url("https://www.tiktok.com/@a/video/1").is_none());
        assert_eq!(jar.saved(), vec!["x"]);
        jar.forget();
        assert!(jar.saved().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
