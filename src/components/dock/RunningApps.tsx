import { AnimatePresence, motion } from "motion/react";
import { memo, useMemo } from "react";
import type { OpenApp } from "../../data/types";
import { useMagnification } from "../../lib/magnify";
import { apps } from "../../lib/tauri";
import type { DockItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { dock, motion as m } from "../../styles/tokens";
import { AppIcon } from "./AppIcon";
import { SEPARATOR_WIDTH } from "./DockItemView";
import s from "./Dock.module.css";
import { logged } from "../../lib/log";
import { fmt, messages } from "../../i18n";
import { announce } from "../../lib/a11y";

const fileKey = (p: string) => (p.split(/[\\/]/).pop() ?? p).toLowerCase();

/** Exe names already shown by a pinned app or a folder. */
function pinnedKeys(items: DockItem[]): Set<string> {
  const keys = new Set<string>();
  const add = (path: string, match?: string[]) => {
    keys.add(fileKey(path));
    match?.forEach((k) => keys.add(k.toLowerCase()));
  };
  for (const i of items) {
    if (i.kind === "app") add(i.app.path, i.app.match);
    if (i.kind === "folder") i.apps.forEach((a) => add(a.path, a.match));
  }
  return keys;
}

/** First-seen order, so open apps don't reshuffle when focus changes. */
let order: string[] = [];
function stable(list: OpenApp[]): OpenApp[] {
  // Forget apps that closed, so the list doesn't grow for the whole session
  // (and a relaunched app goes to the end, like on macOS).
  const open = new Set(list.map((a) => a.key));
  order = order.filter((k) => open.has(k));
  for (const a of list) if (!order.includes(a.key)) order.push(a.key);
  return [...list].sort((a, b) => order.indexOf(a.key) - order.indexOf(b.key));
}

/** Open apps that no pinned app or folder already shows, in first-seen order. */
export function visibleOpen(items: DockItem[], open: OpenApp[]): OpenApp[] {
  const pinned = pinnedKeys(items);
  return stable(open.filter((a) => !pinned.has(a.key)));
}

/** Base width of the running-apps group (separator + icons). */
export const runningWidth = (count: number) => (count ? SEPARATOR_WIDTH + dock.gap + count * (dock.appSlot + dock.gap) : 0);

/**
 * Open apps that are not pinned, after a separator, like the macOS Dock.
 * Click focuses (or minimizes) the app; in edit mode a "+" pins it.
 * `start`: base x where the group begins (magnification).
 */
export const RunningApps = memo(function RunningApps({ shown, editMode, start }: { shown: OpenApp[]; editMode: boolean; start?: number }) {
  const first = start === undefined ? undefined : start + SEPARATOR_WIDTH + dock.gap;
  const pitch = dock.appSlot + dock.gap;

  return (
    <AnimatePresence initial={false}>
      {shown.length > 0 && (
        <motion.div
          key="running-sep"
          className={`${s.slot} ${s.separatorItem}`}
          initial={{ width: 0, opacity: 0 }}
          animate={{ width: SEPARATOR_WIDTH + dock.gap, opacity: 1 }}
          exit={{ width: 0, opacity: 0 }}
          transition={m.spring}
        >
          <span className={s.separator} style={{ height: "56%" }} role="separator" aria-orientation="vertical" />
        </motion.div>
      )}
      {shown.map((a, i) => (
        <RunningApp key={a.key} app={a} editMode={editMode} center={first === undefined ? undefined : first + i * pitch + pitch / 2} />
      ))}
    </AnimatePresence>
  );
});

function RunningApp({ app, editMode, center }: { app: OpenApp; editMode: boolean; center?: number }) {
  const mag = useMagnification(center);
  const addApp = useLayout((l) => l.addApp);
  const setUi = useUi((u) => u.set);
  const anchorId = `open-${app.key}`;
  const ref = useMemo(() => ({ name: app.name, path: app.path }), [app.name, app.path]);

  return (
    <motion.div
      className={s.slot}
      style={{ height: "var(--dock-unit)", marginLeft: mag.margin, marginRight: mag.margin }}
      initial={{ width: 0, opacity: 0, scale: 0.5 }}
      animate={{ width: dock.appSlot + dock.gap, opacity: 1, scale: 1 }}
      exit={{ width: 0, opacity: 0, scale: 0.5 }}
      transition={m.spring}
      onPointerEnter={() => {
        const ui = useUi.getState();
        if (!editMode && !ui.dragging && !ui.popover) setUi({ tip: { label: app.name, anchorId, app: ref } });
      }}
      onPointerLeave={() => {
        if (useUi.getState().tip?.anchorId === anchorId) setUi({ tip: null });
      }}
    >
      <motion.div
        className={`${s.item} ${s.app}`}
        data-anchor={anchorId}
        style={{ width: dock.appSlot }}
        whileTap={editMode ? undefined : { scale: 0.92 }}
        transition={m.spring}
        role="button"
        // One tab stop for the whole dock: Dock.tsx moves it with the arrows.
        tabIndex={-1}
        data-dock-key={anchorId}
        aria-label={`${app.name}, running`}
        onFocus={(e) => {
          // The name bubble, as on hover (without the window previews, which follow the pointer).
          if (e.target === e.currentTarget && !editMode) setUi({ tip: { label: app.name, anchorId } });
        }}
        onBlur={() => {
          if (useUi.getState().tip?.anchorId === anchorId) setUi({ tip: null });
        }}
        onKeyDown={(e) => {
          if (e.target !== e.currentTarget || e.repeat) return;
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            // Edit mode: Enter keeps the app in the dock, like its "+" badge.
            if (editMode) {
              addApp(ref);
              announce(fmt(messages().dock.keptInDock, { name: app.name }));
            } else (e.currentTarget as HTMLElement).click();
          }
        }}
        onClick={() => {
          if (editMode) return;
          setUi({ tip: null });
          void apps.activate(ref).catch(logged("activate window"));
        }}
      >
        <AppIcon app={ref} running scale={mag.scale} />
        <AnimatePresence>
          {editMode && (
            <motion.button
              key="pin"
              className={`${s.remove} ${s.pin}`}
              aria-label={fmt(messages().dock.keepInDock, { name: app.name })}
              title={messages().dock.keepInDockShort}
              initial={{ scale: 0, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0, opacity: 0 }}
              transition={m.springBouncy}
              onPointerDown={(e) => e.stopPropagation()}
              onClick={(e) => {
                e.stopPropagation();
                addApp(ref);
              }}
            >
              <svg viewBox="0 0 12 12" width="10" height="10" stroke="#fff" strokeWidth="2" strokeLinecap="round" aria-hidden>
                <path d="M6 2.5v7M2.5 6h7" />
              </svg>
            </motion.button>
          )}
        </AnimatePresence>
      </motion.div>
    </motion.div>
  );
}
