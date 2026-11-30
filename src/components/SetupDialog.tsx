import { useEffect, useState } from "react";
import { useT } from "../i18n";
import { api, events } from "../lib/api";
import { formatBytes } from "../lib/format";
import type { SetupProgress } from "../lib/types";

export default function SetupDialog({ onDone }: { onDone: () => void }) {
  const t = useT();
  const [running, setRunning] = useState(false);
  const [error, setError] = useState("");
  const [progress, setProgress] = useState<Record<string, SetupProgress>>({});

  useEffect(() => {
    const un = events.onSetup((p) => setProgress((prev) => ({ ...prev, [p.file]: p })));
    return () => {
      un.then((f) => f());
    };
  }, []);

  const start = async () => {
    setRunning(true);
    setError("");
    try {
      await api.installBinaries();
      onDone();
    } catch (e) {
      setError(String(e));
    } finally {
      setRunning(false);
    }
  };

  const row = (file: "yt-dlp" | "ffmpeg") => {
    const p = progress[file];
    if (!p) return null;
    const pct = p.total ? (p.downloaded / p.total) * 100 : 0;
    return (
      <div className="setup-row" key={file}>
        <div className="setup-label">
          <span>{file === "yt-dlp" ? "yt-dlp" : "FFmpeg"}</span>
          <span>
            {p.phase === "extract"
              ? t.setupExtracting
              : `${formatBytes(p.downloaded)}${p.total ? ` / ${formatBytes(p.total)}` : ""}`}
          </span>
        </div>
        <div className="bar">
          <div className="bar-fill" style={{ width: `${p.phase === "extract" ? 100 : pct}%` }} />
        </div>
      </div>
    );
  };

  return (
    <div className="overlay">
      <div className="dialog" role="dialog" aria-label={t.setupTitle}>
        <h2>{t.setupTitle}</h2>
        <p>{t.setupBody}</p>
        {row("yt-dlp")}
        {row("ffmpeg")}
        {error && (
          <p className="error">
            {t.setupFailed}: {error}
          </p>
        )}
        <div className="dialog-actions">
          <button className="btn primary" onClick={start} disabled={running}>
            {error ? t.setupRetry : t.setupStart}
          </button>
        </div>
      </div>
    </div>
  );
}
