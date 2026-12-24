import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Item,
  Preset,
  ProgressEvent,
  Settings,
  SetupProgress,
  Snapshot,
} from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  addUrls: (urls: string[], folder: string, preset: Preset, smallFiles: boolean) =>
    invoke<void>("add_urls", { urls, folder, preset, smallFiles }),
  remove: (ids: string[]) => invoke<void>("remove_items", { ids }),
  clearFinished: () => invoke<void>("clear_finished"),
  reorder: (ids: string[]) => invoke<void>("reorder", { ids }),
  start: (ids: string[]) => invoke<void>("start_items", { ids }),
  pause: (ids: string[]) => invoke<void>("pause_items", { ids }),
  startAll: () => invoke<void>("start_all"),
  pauseAll: () => invoke<void>("pause_all"),
  saveSettings: (settings: Settings) =>
    invoke<Settings>("save_settings", { settings }),
  installBinaries: () => invoke<void>("install_binaries"),
  ytdlpVersion: () => invoke<string>("ytdlp_version"),
  latestYtdlp: () => invoke<string>("latest_ytdlp"),
  updateYtdlp: () => invoke<void>("update_ytdlp"),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  revealFile: (path: string) => invoke<void>("reveal_file", { path }),
  freeSpace: (path: string) => invoke<number | null>("free_space", { path }),
};

export const events = {
  onQueue: (cb: (items: Item[]) => void): Promise<UnlistenFn> =>
    listen<Item[]>("queue-updated", (e) => cb(e.payload)),
  onProgress: (cb: (p: ProgressEvent) => void): Promise<UnlistenFn> =>
    listen<ProgressEvent>("item-progress", (e) => cb(e.payload)),
  onSetup: (cb: (p: SetupProgress) => void): Promise<UnlistenFn> =>
    listen<SetupProgress>("setup-progress", (e) => cb(e.payload)),
};
