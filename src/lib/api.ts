import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  BridgeInfo,
  Item,
  Preset,
  ProgressEvent,
  Settings,
  SetupProgress,
  Snapshot,
  UpdateProgress,
  UpdateStatus,
} from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  addUrls: (urls: string[], folder: string, preset: Preset) =>
    invoke<void>("add_urls", { urls, folder, preset }),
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
  updateStatus: () => invoke<UpdateStatus>("get_update_status"),
  checkUpdates: () => invoke<UpdateStatus>("check_updates"),
  updateLib: (target: "yt-dlp" | "ffmpeg") => invoke<UpdateStatus>("update_lib", { target }),
  downloadAppUpdate: () => invoke<UpdateStatus>("download_app_update"),
  installAppUpdate: () => invoke<void>("install_app_update"),
  bridgeInfo: () => invoke<BridgeInfo>("bridge_info"),
  newBridgeToken: () => invoke<Settings>("new_bridge_token"),
  forgetBrowserLogins: () => invoke<void>("forget_browser_logins"),
  openExtensionFolder: () => invoke<void>("open_extension_folder"),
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
  onUpdates: (cb: (s: UpdateStatus) => void): Promise<UnlistenFn> =>
    listen<UpdateStatus>("updates-changed", (e) => cb(e.payload)),
  onUpdateProgress: (cb: (p: UpdateProgress) => void): Promise<UnlistenFn> =>
    listen<UpdateProgress>("update-progress", (e) => cb(e.payload)),
};
