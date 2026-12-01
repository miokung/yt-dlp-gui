import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useT } from "../i18n";
import { api } from "../lib/api";
import { extractUrls, formatBytes } from "../lib/format";
import type { Preset } from "../lib/types";

const PRESETS: Preset[] = ["best", "p4320", "p2160", "p1440", "p1080", "p720", "mp3"];

/** Rough size of one hour of video in GB, for presets big enough to fill a drive. */
const GB_PER_HOUR: Partial<Record<Preset, number>> = { p1440: 4, p2160: 10, p4320: 25 };
const GB = 1024 ** 3;

interface Props {
  text: string;
  onTextChange: (text: string) => void;
  folder: string;
  preset: Preset;
  onAdd: (folder: string, preset: Preset) => void;
}

export default function UrlInput({ text, onTextChange, folder, preset, onAdd }: Props) {
  const t = useT();
  const [dir, setDir] = useState(folder);
  const [quality, setQuality] = useState<Preset>(preset);
  useEffect(() => setDir(folder), [folder]);
  useEffect(() => setQuality(preset), [preset]);

  const count = extractUrls(text).length;

  // Large presets show a size warning with the free space of the target drive.
  const gbPerHour = GB_PER_HOUR[quality];
  const [free, setFree] = useState<number | null>(null);
  useEffect(() => {
    setFree(null);
    if (gbPerHour == null || !dir) return;
    let current = true;
    api
      .freeSpace(dir)
      .then((n) => current && setFree(n))
      .catch(() => {});
    return () => {
      current = false;
    };
  }, [dir, gbPerHour]);
  const low = free != null && gbPerHour != null && free < gbPerHour * GB;

  const pickFolder = async () => {
    const picked = await open({ directory: true, defaultPath: dir || undefined });
    if (typeof picked === "string") setDir(picked);
  };

  return (
    <section className="card input-card">
      <textarea
        className="url-box"
        value={text}
        onChange={(e) => onTextChange(e.target.value)}
        placeholder={t.urlPlaceholder}
        rows={3}
        onKeyDown={(e) => {
          if (e.key === "Enter" && (e.ctrlKey || e.metaKey) && count > 0) onAdd(dir, quality);
        }}
      />
      <div className="input-row">
        <div className="folder">
          <span className="label">{t.saveTo}</span>
          <span className="path" title={dir}>
            {dir}
          </span>
          <button className="btn small" onClick={pickFolder}>
            {t.change}
          </button>
        </div>
        <label className="quality">
          <span className="label">{t.quality}</span>
          <select value={quality} onChange={(e) => setQuality(e.target.value as Preset)}>
            {PRESETS.map((p) => (
              <option key={p} value={p}>
                {t.presets[p]}
              </option>
            ))}
          </select>
        </label>
        <button
          className="btn primary"
          disabled={count === 0 || !dir}
          onClick={() => onAdd(dir, quality)}
        >
          {t.addToQueue}
          {count > 1 ? ` (${count})` : ""}
        </button>
      </div>
      {gbPerHour != null && (
        <p className={low ? "size-note low" : "size-note"} role={low ? "alert" : undefined}>
          {"⚠ "}
          {t.sizeWarning.replace("{size}", String(gbPerHour))}
          {quality !== "p1440" && ` ${t.sizePlayback}`}
          {free != null && (
            <strong>
              {" "}
              {(low ? t.sizeLow : t.sizeFree).replace("{free}", formatBytes(free))}
            </strong>
          )}
        </p>
      )}
    </section>
  );
}
