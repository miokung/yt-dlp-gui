import { useEffect, useState } from "react";
import { useT } from "../i18n";
import { api, events } from "../lib/api";
import { formatBytes } from "../lib/format";
import type { LibStatus, Settings, UpdateProgress, UpdateStatus } from "../lib/types";
import Changelog from "./Changelog";

interface Props {
  status: UpdateStatus;
  settings: Settings;
  onSave: (s: Settings) => Promise<void>;
  onClose: () => void;
}

export default function UpdatesDialog({ status, settings, onSave, onClose }: Props) {
  const t = useT();
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    const un = events.onUpdateProgress(setProgress);
    return () => {
      un.then((f) => f());
    };
  }, []);

  // Commands report their errors; the backend also keeps the last one in `status.error`.
  const run = async (action: () => Promise<unknown>) => {
    setError("");
    setProgress(null);
    try {
      await action();
    } catch (e) {
      setError(e === "busy" ? t.updateBusy : String(e));
    }
  };

  const { app, busy, checking } = status;
  const shownError = error || status.error;

  const progressBar = (target: UpdateProgress["target"]) => {
    if (busy !== target) return null;
    const p = progress?.target === target ? progress : null;
    const pct = p?.total ? (p.downloaded / p.total) * 100 : 0;
    return (
      <div className="update-progress">
        <div className="bar">
          <div className="bar-fill" style={{ width: `${pct}%` }} />
        </div>
        <small>
          {p ? `${formatBytes(p.downloaded)}${p.total ? ` / ${formatBytes(p.total)}` : ""}` : t.updating}
        </small>
      </div>
    );
  };

  const libRow = (name: string, target: "yt-dlp" | "ffmpeg", lib: LibStatus) => (
    <div className="lib-row">
      <div className="lib-info">
        <strong>{name}</strong>
        <span className="muted">
          {lib.current ?? "-"}
          {lib.available && lib.latest && <> → {lib.latest}</>}
        </span>
      </div>
      {lib.available ? (
        <button
          className="btn small"
          disabled={busy !== null}
          onClick={() => run(() => api.updateLib(target))}
        >
          {busy === target ? t.updating : t.update}
        </button>
      ) : (
        lib.latest && <span className="ok-text">{t.upToDate}</span>
      )}
      {progressBar(target)}
    </div>
  );

  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="dialog updates" role="dialog" aria-label={t.updates}>
        <h2>{t.updates}</h2>

        <div className="app-update">
          <div className="lib-info">
            <strong>yt-dlp GUI</strong>
            <span className="muted">
              {t.currentVersion} {app.current}
              {app.portable && ` (${t.portable})`}
            </span>
          </div>
          {app.available && app.latest ? (
            <>
              <p className="new-version">
                {app.ready ? t.readyToInstall(app.latest) : t.newVersion(app.latest)}
              </p>
              {progressBar("app")}
              <div className="row-actions">
                {app.ready ? (
                  <button className="btn primary" onClick={() => run(api.installAppUpdate)}>
                    {t.installRestart}
                  </button>
                ) : (
                  <button
                    className="btn primary"
                    disabled={busy !== null}
                    onClick={() => run(api.downloadAppUpdate)}
                  >
                    {busy === "app" ? t.downloading : t.downloadUpdate}
                  </button>
                )}
              </div>
              <small className="muted">
                {t.installNote}
                {!app.portable && ` ${t.installAdminNote}`}
              </small>
              <h3 className="section-title">{t.whatsNew}</h3>
              <Changelog releases={app.changelog} />
            </>
          ) : (
            app.latest && <span className="ok-text">{t.upToDate}</span>
          )}
        </div>

        <h3 className="section-title">{t.components}</h3>
        {libRow("yt-dlp", "yt-dlp", status.ytdlp)}
        {libRow("FFmpeg", "ffmpeg", status.ffmpeg)}

        {shownError && (
          <p className="error">
            {t.updateFailed}: {shownError}
          </p>
        )}

        <label className="check">
          <input
            type="checkbox"
            checked={settings.autoCheckUpdates}
            onChange={(e) => onSave({ ...settings, autoCheckUpdates: e.target.checked })}
          />
          {t.autoCheckUpdates}
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={settings.autoUpdate}
            disabled={!settings.autoCheckUpdates}
            onChange={(e) => onSave({ ...settings, autoUpdate: e.target.checked })}
          />
          {t.autoUpdate}
        </label>

        <div className="dialog-actions spread">
          <small className="muted">
            {status.lastChecked
              ? t.lastChecked(new Date(status.lastChecked * 1000).toLocaleString())
              : t.neverChecked}
          </small>
          <div className="row-actions">
            <button
              className="btn"
              disabled={checking}
              onClick={() => run(api.checkUpdates)}
            >
              {checking ? t.checking : t.checkNow}
            </button>
            <button className="btn ghost" onClick={onClose}>
              {t.close}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
