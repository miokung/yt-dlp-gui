import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useT } from "../i18n";
import { api, events } from "../lib/api";
import { formatBytes } from "../lib/format";
import type { Settings, SetupProgress } from "../lib/types";

interface Props {
  settings: Settings;
  onSave: (s: Settings) => Promise<void>;
  onClose: () => void;
}

export default function SettingsDialog({ settings, onSave, onClose }: Props) {
  const t = useT();
  const [draft, setDraft] = useState<Settings>(settings);
  const [version, setVersion] = useState("");
  // null while checking, "" when the check failed.
  const [latest, setLatest] = useState<string | null>(null);
  const [updating, setUpdating] = useState(false);
  const [progress, setProgress] = useState<SetupProgress | null>(null);
  const [updateError, setUpdateError] = useState("");

  const check = async () => {
    setLatest(null);
    const [current, newest] = await Promise.all([
      api.ytdlpVersion().catch(() => "-"),
      api.latestYtdlp().catch(() => ""),
    ]);
    setVersion(current);
    setLatest(newest);
  };

  useEffect(() => {
    check();
    const un = events.onSetup(setProgress);
    return () => {
      un.then((f) => f());
    };
  }, []);

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    setDraft((d) => ({ ...d, [key]: value }));

  const pickFolder = async () => {
    const picked = await open({ directory: true, defaultPath: draft.defaultFolder || undefined });
    if (typeof picked === "string") set("defaultFolder", picked);
  };

  const update = async () => {
    setUpdating(true);
    setProgress(null);
    setUpdateError("");
    try {
      await api.updateYtdlp();
      await check();
    } catch (e) {
      setUpdateError(e === "busy" ? t.updateBusy : `${t.updateFailed}: ${e}`);
    } finally {
      setUpdating(false);
    }
  };

  // Versions are dates (2026.12.12), so they sort as text.
  const hasUpdate = !!latest && latest > version;
  const percent = progress?.total ? (progress.downloaded / progress.total) * 100 : 0;

  const save = async () => {
    await onSave(draft);
    onClose();
  };

  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && !updating && onClose()}>
      <div className="dialog" role="dialog" aria-label={t.settings}>
        <h2>{t.settings}</h2>

        <label className="field">
          <span>{t.language}</span>
          <select
            value={draft.language}
            onChange={(e) => set("language", e.target.value as Settings["language"])}
          >
            <option value="th">ไทย</option>
            <option value="en">English</option>
          </select>
        </label>

        <div className="field">
          <span>{t.defaultFolder}</span>
          <div className="folder">
            <span className="path" title={draft.defaultFolder}>
              <bdi>{draft.defaultFolder}</bdi>
            </span>
            <button className="btn small" onClick={pickFolder}>
              {t.change}
            </button>
          </div>
        </div>

        <label className="check">
          <input
            type="checkbox"
            checked={draft.subtitles}
            onChange={(e) => set("subtitles", e.target.checked)}
          />
          {t.subtitles}
        </label>
        {draft.subtitles && (
          <label className="field indent">
            <span>{t.subLangs}</span>
            <input
              type="text"
              value={draft.subLangs}
              onChange={(e) => set("subLangs", e.target.value)}
            />
            <small>{t.subLangsHint}</small>
          </label>
        )}

        <label className="field">
          <span>{t.maxConcurrent}</span>
          <select
            value={draft.maxConcurrent}
            onChange={(e) => set("maxConcurrent", Number(e.target.value))}
          >
            {[1, 2, 3].map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </label>

        <label className="check">
          <input
            type="checkbox"
            checked={draft.notify}
            onChange={(e) => set("notify", e.target.checked)}
          />
          {t.notify}
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={draft.watchClipboard}
            onChange={(e) => set("watchClipboard", e.target.checked)}
          />
          {t.watchClipboard}
        </label>

        <div className="field">
          <span>
            {t.ytdlpVersion}: <code>{version}</code>
          </span>
          {updating ? (
            <div className="setup-row">
              <div className="setup-label">
                <span>{t.updating}</span>
                <span>
                  {progress?.total &&
                    `${formatBytes(progress.downloaded)} / ${formatBytes(progress.total)}`}
                </span>
              </div>
              <div className="bar">
                <div className="bar-fill" style={{ width: `${percent}%` }} />
              </div>
            </div>
          ) : (
            <div className="update-row">
              <span>
                {latest === null
                  ? t.checkingUpdate
                  : latest === ""
                    ? t.checkFailed
                    : hasUpdate
                      ? t.updateAvailable(latest)
                      : t.upToDate}
              </span>
              {hasUpdate && (
                <button className="btn small primary" onClick={update}>
                  {t.updateYtdlp}
                </button>
              )}
              {latest === "" && (
                <button className="btn small" onClick={check}>
                  {t.setupRetry}
                </button>
              )}
            </div>
          )}
          {updateError && <p className="error">{updateError}</p>}
        </div>

        <p className="credits">
          {t.credits}{" "}
          <a href="https://github.com/yt-dlp/yt-dlp" target="_blank" rel="noreferrer">
            github.com/yt-dlp/yt-dlp
          </a>
        </p>

        <div className="dialog-actions">
          <button className="btn ghost" onClick={onClose} disabled={updating}>
            {t.close}
          </button>
          <button className="btn primary" onClick={save} disabled={updating}>
            {t.save}
          </button>
        </div>
      </div>
    </div>
  );
}
