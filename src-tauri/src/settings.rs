use serde::{Deserialize, Serialize};

/// Quality preset chosen when a URL is added to the queue.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    #[default]
    Best,
    /// 8K, or the highest the video has below that.
    P4320,
    /// 4K.
    P2160,
    /// 2K.
    P1440,
    P1080,
    P720,
    Mp3,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// UI language: "th" or "en".
    pub language: String,
    /// Folder used for new items. Filled with the user's Downloads folder on first run.
    pub default_folder: String,
    /// Last preset picked in the UI.
    pub preset: Preset,
    /// Download and embed subtitles for new items.
    pub subtitles: bool,
    /// Comma separated subtitle languages passed to `--sub-langs`.
    pub sub_langs: String,
    /// How many downloads run at the same time (1-3).
    pub max_concurrent: u8,
    /// Show a Windows notification when a download finishes.
    pub notify: bool,
    /// Fill the URL box from the clipboard when the window gets focus.
    pub watch_clipboard: bool,
    /// Check GitHub for new versions of the app, yt-dlp and FFmpeg.
    pub auto_check_updates: bool,
    /// Install yt-dlp / FFmpeg updates when the queue is idle, and download a
    /// new app version in the background so it is ready to install.
    pub auto_update: bool,
    /// Accept links (and site logins) from the browser extension.
    pub bridge_enabled: bool,
    /// Pairing token the extension must send. Generated on first run.
    pub bridge_token: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "th".into(),
            default_folder: String::new(),
            preset: Preset::Best,
            subtitles: false,
            sub_langs: "th,en".into(),
            max_concurrent: 1,
            notify: true,
            watch_clipboard: true,
            auto_check_updates: true,
            auto_update: true,
            bridge_enabled: true,
            bridge_token: String::new(),
        }
    }
}

impl Settings {
    /// Clamp values the UI could send out of range.
    pub fn normalized(mut self) -> Self {
        self.max_concurrent = self.max_concurrent.clamp(1, 3);
        if self.language != "en" {
            self.language = "th".into();
        }
        let langs: Vec<&str> = self
            .sub_langs
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        self.sub_langs = if langs.is_empty() {
            "th,en".into()
        } else {
            langs.join(",")
        };
        let token = self.bridge_token.trim();
        if token.len() < 16 || !token.chars().all(|c| c.is_ascii_alphanumeric()) {
            self.bridge_token = new_token();
        } else {
            self.bridge_token = token.to_string();
        }
        self
    }
}

/// A random pairing token for the browser extension.
pub fn new_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
