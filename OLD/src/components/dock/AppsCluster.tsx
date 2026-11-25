import { horizontalListSortingStrategy, SortableContext, useSortable } from "@dnd-kit/sortable";
import { AnimatePresence, motion } from "motion/react";
import { memo, useMemo, type CSSProperties } from "react";
import type { OpenApp } from "../../data/types";
import type { AppItem, FolderItem, WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { motion as m } from "../../styles/tokens";
import { DockItemView, isRunning } from "./DockItemView";
import { RunningApps } from "./RunningApps";
import s from "./Dock.module.css";
import { messages } from "../../i18n";

/** Width of the drag handle shown at the start of the block in edit mode. */
export const APPS_GRIP = 18;

interface Props {
  marker: WidgetItem;
  pinned: (AppItem | FolderItem)[];
  open: OpenApp[];
  running: Set<string>;
  editMode: boolean;
  wiggle: boolean;
  sorting: boolean;
  /** Magnification: base centre of each pinned slot, and where the open apps start. */
  centers?: Map<string, number>;
  runningStart?: number;
}

/**
 * The "Apps" widget in the dock: Start and the pinned apps and folders, then
 * the open apps, as one block. In edit mode the whole block moves by its grip
 * (and its "−" takes it off the dock); the apps inside still reorder, go into
 * folders and get pinned as before.
 */
export const AppsCluster = memo(function AppsCluster({ marker, pinned, open, running, editMode, wiggle, sorting, centers, runningStart }: Props) {
  const remove = useLayout((l) => l.remove);
  const { setNodeRef, listeners, transform, transition, isDragging } = useSortable({ id: marker.instanceId, disabled: !editMode });
  const ids = useMemo(() => pinned.map((p) => p.instanceId), [pinned]);
  const style: CSSProperties = {
    transform: transform ? `translate3d(${Math.round(transform.x)}px, 0, 0)` : undefined,
    transition: sorting ? transition : undefined,
    zIndex: isDragging ? 10 : undefined,
  };

  return (
    <div ref={setNodeRef} className={s.sortable} style={style} role="group" aria-label={messages().dock.apps}>
      <motion.div
        className={`${s.cluster} ${editMode ? s.clusterEdit : ""}`}
        initial={{ opacity: 0, scale: 0.5 }}
        animate={{ opacity: 1, scale: isDragging ? 1.03 : 1 }}
        exit={{ opacity: 0, scale: 0.5 }}
        transition={m.spring}
      >
        <AnimatePresence initial={false}>
          {editMode && (
            <motion.div
              key="grip"
              className={s.grip}
              initial={{ width: 0, opacity: 0 }}
              animate={{ width: APPS_GRIP, opacity: 1 }}
              exit={{ width: 0, opacity: 0 }}
              transition={m.spring}
              title={messages().dock.dragApps}
              {...listeners}
              // A mouse handle only (no role): the keyboard reaches its "−" badge, and
              // Ctrl+arrows move the apps' neighbours around the block instead.
            >
              <span className={s.gripDots} aria-hidden />
              {!isDragging && (
                <motion.button
                  className={`${s.remove} ${s.clusterRemove}`}
                  aria-label={messages().dock.removeApps}
                  title={messages().dock.removeAppsShort}
                  initial={{ scale: 0, opacity: 0 }}
                  animate={{ scale: 1, opacity: 1 }}
                  exit={{ scale: 0, opacity: 0 }}
                  transition={m.springBouncy}
                  onPointerDown={(e) => e.stopPropagation()}
                  onClick={(e) => {
                    e.stopPropagation();
                    remove(marker.instanceId);
                  }}
                >
                  <span />
                </motion.button>
              )}
            </motion.div>
          )}
        </AnimatePresence>
        <SortableContext items={ids} strategy={horizontalListSortingStrategy}>
          <AnimatePresence initial={false}>
            {pinned.map((item) => (
              <DockItemView
                key={item.instanceId}
                item={item}
                running={isRunning(item, running)}
                editMode={editMode}
                wiggle={wiggle}
                sorting={sorting}
                center={centers?.get(item.instanceId)}
              />
            ))}
          </AnimatePresence>
        </SortableContext>
        <RunningApps shown={open} editMode={editMode} start={runningStart} />
      </motion.div>
    </div>
  );
});
