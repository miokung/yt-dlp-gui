export type Preset = "best" | "p4320" | "p2160" | "p1440" | "p1080" | "p720" | "mp3";

export type Status =
  | "fetching"
  | "queued"
  | "downloading"
  | "processing"
  | "paused"
  | "retrying"
  | "done"
  | "error";

export interface Item {
  id: string;
  url: string;
  title: string | null;
  thumbnail: string | null;
  folder: string;
  preset: Preset;
  subtitles: boolean;
  status: Status;
  percent: number | null;
  downloaded: number | null;
  total: number | null;
  speed: number | null;
  eta: number | null;
  error: string | null;
  filepath: string | null;
  attempt: number;
  /** The error looks like a login wall that the browser extension can get past. */
  loginHint: boolean;
}

export type ProgressEvent = Pick<
  Item,
  "id" | "status" | "percent" | "downloaded" | "total" | "speed" | "eta"
>;

export interface Settings {
  language: "th" | "en";
  defaultFolder: string;
  preset: Preset;
  subtitles: boolean;
  subLangs: string;
  maxConcurrent: number;
  notify: boolean;
  watchClipboard: boolean;
  autoCheckUpdates: boolean;
  autoUpdate: boolean;
  bridgeEnabled: boolean;
  bridgeToken: string;
}

export interface BridgeInfo {
  port: number;
  running: boolean;
  error: string | null;
  savedLogins: ("facebook" | "instagram" | "tiktok" | "x")[];
}

export interface Snapshot {
  items: Item[];
  settings: Settings;
  binariesReady: boolean;
}

export interface SetupProgress {
  file: "yt-dlp" | "ffmpeg" | "all";
  phase: "download" | "extract" | "done";
  downloaded: number;
  total: number | null;
}

export interface ReleaseNotes {
  version: string;
  /** Markdown, as written on GitHub. */
  body: string;
  date: string | null;
  url: string;
}

export interface LibStatus {
  /** yt-dlp: version. FFmpeg: build date (YYYY-MM-DD). */
  current: string | null;
  latest: string | null;
  available: boolean;
}

export type UpdateTarget = "app" | "yt-dlp" | "ffmpeg";

export interface UpdateStatus {
  checking: boolean;
  lastChecked: number | null;
  error: string | null;
  busy: UpdateTarget | null;
  app: {
    current: string;
    latest: string | null;
    available: boolean;
    page: string | null;
    changelog: ReleaseNotes[];
    ready: boolean;
    portable: boolean;
  };
  ytdlp: LibStatus;
  ffmpeg: LibStatus;
}

export interface UpdateProgress {
  target: UpdateTarget;
  downloaded: number;
  total: number | null;
}
