import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useT } from "../i18n";
import { api } from "../lib/api";
import type { Settings } from "../lib/types";

interface Props {
  settings: Settings;
  onSave: (s: Settings) => Promise<void>;
  onClose: () => void;
}

export default function SettingsDialog({ settings, onSave, onClose }: Props) {
  const t = useT();
  const [draft, setDraft] = useState<Settings>(settings);
  const [version, setVersion] = useState("");
  const [updateMsg, setUpdateMsg] = useState("");
  const [updating, setUpdating] = useState(false);

  useEffect(() => {
    api.ytdlpVersion().then(setVersion).catch(() => setVersion("-"));
  }, []);

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    setDraft((d) => ({ ...d, [key]: value }));

  const pickFolder = async () => {
    const picked = await open({ directory: true, defaultPath: draft.defaultFolder || undefined });
    if (typeof picked === "string") set("defaultFolder", picked);
  };

  const update = async () => {
    setUpdating(true);
    setUpdateMsg("");
    try {
      const out = await api.updateYtdlp();
      setUpdateMsg(out.split("\n").slice(-3).join("\n"));
      setVersion(await api.ytdlpVersion());
    } catch (e) {
      setUpdateMsg(e === "busy" ? t.updateBusy : String(e));
    } finally {
      setUpdating(false);
    }
  };

  const save = async () => {
    await onSave(draft);
    onClose();
  };

  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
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
              {draft.defaultFolder}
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
          <button className="btn small" onClick={update} disabled={updating}>
            {updating ? t.updating : t.updateYtdlp}
          </button>
          {updateMsg && <pre className="update-msg">{updateMsg}</pre>}
        </div>

        <p className="credits">
          {t.credits}{" "}
          <a href="https://github.com/yt-dlp/yt-dlp" target="_blank" rel="noreferrer">
            github.com/yt-dlp/yt-dlp
          </a>
        </p>

        <div className="dialog-actions">
          <button className="btn ghost" onClick={onClose}>
            {t.close}
          </button>
          <button className="btn primary" onClick={save}>
            {t.save}
          </button>
        </div>
      </div>
    </div>
  );
}
