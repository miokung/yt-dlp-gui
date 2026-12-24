import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { useT } from "../i18n";
import { api } from "../lib/api";
import { formatBytes, formatEta, formatSpeed } from "../lib/format";
import type { Item } from "../lib/types";
import Icon from "./Icon";

export default function QueueItem({ item }: { item: Item }) {
  const t = useT();
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: item.id,
  });

  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  const canStart = ["paused", "error", "retrying"].includes(item.status);
  const canPause = ["queued", "downloading", "processing", "retrying"].includes(item.status);
  const showBar = ["downloading", "processing", "paused", "retrying", "done"].includes(item.status);
  const percent = item.status === "done" ? 100 : (item.percent ?? 0);

  const details: string[] = [t.status[item.status]];
  if (item.status === "downloading") {
    if (item.percent != null) details.push(`${item.percent.toFixed(1)}%`);
    const size = item.total ? `${formatBytes(item.downloaded)} / ${formatBytes(item.total)}` : "";
    if (size) details.push(size);
    if (item.speed) details.push(formatSpeed(item.speed));
    if (item.eta != null) details.push(`${t.eta} ${formatEta(item.eta)}`);
  } else if (item.status === "paused" && item.percent != null) {
    details.push(`${item.percent.toFixed(1)}%`);
  } else if (item.status === "retrying") {
    details.push(t.attempt(item.attempt));
  }

  const openLocation = () =>
    item.filepath ? api.revealFile(item.filepath) : api.openFolder(item.folder);

  return (
    <li
      ref={setNodeRef}
      style={style}
      className={`queue-item status-${item.status}${isDragging ? " dragging" : ""}`}
    >
      <button className="handle" title={t.dragToReorder} {...attributes} {...listeners}>
        <Icon name="grip" />
      </button>
      <div className="thumb">
        {item.thumbnail ? <img src={item.thumbnail} alt="" loading="lazy" /> : <span>🎬</span>}
      </div>
      <div className="info">
        <div className="title" title={item.url}>
          {item.title ?? item.url}
        </div>
        <div className="meta">
          <span className="badge">{t.presets[item.preset]}</span>
          {item.smallFile && item.preset !== "mp3" && <span className="badge">AV1/VP9</span>}
          {item.subtitles && item.preset !== "mp3" && <span className="badge">CC</span>}
          <span>{details.join(" · ")}</span>
        </div>
        {showBar && (
          <div className="bar">
            <div className="bar-fill" style={{ width: `${percent}%` }} />
          </div>
        )}
        {item.error && item.status !== "done" && (
          <div className="error" title={item.error}>
            {item.error}
          </div>
        )}
      </div>
      <div className="actions">
        {canStart && (
          <button className="icon-btn" title={t.start} onClick={() => api.start([item.id])}>
            <Icon name="play" />
          </button>
        )}
        {canPause && (
          <button className="icon-btn" title={t.pause} onClick={() => api.pause([item.id])}>
            <Icon name="pause" />
          </button>
        )}
        {item.status === "done" && (
          <button className="icon-btn" title={t.openFolder} onClick={openLocation}>
            <Icon name="folder" />
          </button>
        )}
        <button className="icon-btn danger" title={t.remove} onClick={() => api.remove([item.id])}>
          <Icon name="close" />
        </button>
      </div>
    </li>
  );
}
