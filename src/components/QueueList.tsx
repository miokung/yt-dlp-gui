import {
  closestCenter,
  DndContext,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import {
  arrayMove,
  SortableContext,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { useT } from "../i18n";
import { api } from "../lib/api";
import type { Item } from "../lib/types";
import Icon from "./Icon";
import QueueItem from "./QueueItem";

interface Props {
  items: Item[];
  onItemsChange: (items: Item[]) => void;
}

export default function QueueList({ items, onItemsChange }: Props) {
  const t = useT();
  const sensors = useSensors(
    // A small distance keeps button clicks from starting a drag.
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    const from = items.findIndex((i) => i.id === active.id);
    const to = items.findIndex((i) => i.id === over.id);
    const next = arrayMove(items, from, to);
    onItemsChange(next); // optimistic; Rust sends the confirmed order back
    api.reorder(next.map((i) => i.id));
  };

  const hasDone = items.some((i) => i.status === "done");
  const hasActive = items.some((i) =>
    ["queued", "downloading", "processing", "retrying"].includes(i.status),
  );
  const hasStartable = items.some((i) => ["paused", "error"].includes(i.status));

  return (
    <section className="card queue-card">
      <div className="toolbar">
        <button className="btn" disabled={!hasStartable} onClick={() => api.startAll()}>
          <Icon name="play" /> {t.startAll}
        </button>
        <button className="btn" disabled={!hasActive} onClick={() => api.pauseAll()}>
          <Icon name="pause" /> {t.pauseAll}
        </button>
        <button className="btn ghost" disabled={!hasDone} onClick={() => api.clearFinished()}>
          {t.clearFinished}
        </button>
        <span className="count">{t.itemsCount(items.length)}</span>
      </div>

      {items.length === 0 ? (
        <p className="empty">{t.emptyQueue}</p>
      ) : (
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
          <SortableContext items={items.map((i) => i.id)} strategy={verticalListSortingStrategy}>
            <ul className="queue">
              {items.map((item) => (
                <QueueItem key={item.id} item={item} />
              ))}
            </ul>
          </SortableContext>
        </DndContext>
      )}
    </section>
  );
}
