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
  smallFile: boolean;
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
}

export type ProgressEvent = Pick<
  Item,
  "id" | "status" | "percent" | "downloaded" | "total" | "speed" | "eta"
>;

export interface Settings {
  language: "th" | "en";
  defaultFolder: string;
  preset: Preset;
  smallFiles: boolean;
  subtitles: boolean;
  subLangs: string;
  maxConcurrent: number;
  notify: boolean;
  watchClipboard: boolean;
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
