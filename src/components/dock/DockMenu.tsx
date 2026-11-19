import { motion } from "motion/react";
import { forwardRef, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { apps, isTauri, shell } from "../../lib/tauri";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { glass } from "../../styles/tokens";
import type { DockEdge } from "../../store/layoutModel";
import { MAGNIFY_DEFAULT, magnifyMax } from "../../lib/magnify";
import { GlassLayer } from "./GlassLayer";
import { useUpdates } from "../../lib/updates";
import s from "./Menu.module.css";

const RADIUS = 12;
/** Menus read as almost-solid surfaces: heavy frost and tint. */
const MENU_LOOK = {
  frost: glass.frost + 2.2,
  tint: {
    light: [0.98, 0.98, 0.99, 0.84] as [number, number, number, number],
    dark: [0.14, 0.14, 0.16, 0.84] as [number, number, number, number],
  },
};
const EDGE_GAP = 8;

type Action = { id: string; label: string; accent?: boolean; checked?: boolean; shortcut?: string; run: () => void };
type Entry = Action | { id: string; separator: true } | { id: string; header: string };

const isAction = (e: Entry): e is Action => "run" in e;

function close() {
  useUi.getState().set({ menu: null });
}

/**
 * Items follow the macOS Dock menu: title-case labels, an ellipsis when a
 * window follows, checkmarks for the current choice, nothing in red (macOS
 * menus never colour destructive items).
 */
function buildEntries(position: DockEdge, update: string | null, magnifying: boolean): Entry[] {
  const setPosition = (p: DockEdge) => () => {
    close();
    useLayout.getState().setSettings({ position: p });
  };
  return [
    ...(update
      ? ([
          {
            id: "update",
            label: `Update to ${update}…`,
            accent: true,
            run: () => useUi.getState().set({ menu: null, settingsOpen: true, popover: null }),
          },
          { id: "sep-update", separator: true },
        ] satisfies Entry[])
      : []),
    { id: "widgets", label: "Add Widgets…", run: () => useUi.getState().openGallery() },
    {
      id: "edit",
      label: "Edit Dock",
      run: () => {
        close();
        useUi.getState().enterEdit(false);
      },
    },
    { id: "sep-mag", separator: true },
    {
      id: "magnify",
      label: magnifying ? "Turn Magnification Off" : "Turn Magnification On",
      run: () => {
        close();
        const st = useLayout.getState();
        st.setSettings({ magnification: { ...MAGNIFY_DEFAULT, ...st.settings.magnification, enabled: !magnifying } });
      },
    },
    { id: "sep-1", separator: true },
    { id: "pos-header", header: "Position on Screen" },
    { id: "pos-bottom", label: "Bottom", checked: position === "bottom", run: setPosition("bottom") },
    { id: "pos-top", label: "Top", checked: position === "top", run: setPosition("top") },
    { id: "sep-2", separator: true },
    { id: "settings", label: "Dock Settings…", run: () => useUi.getState().set({ menu: null, settingsOpen: true, popover: null }) },
    {
      id: "taskmgr",
      label: "Task Manager",
      run: () => {
        close();
        if (isTauri) void apps.activate({ name: "Task Manager", path: "taskmgr.exe" }).catch((e) => console.warn(e));
      },
    },
    { id: "sep-3", separator: true },
    {
      id: "close",
      label: "Quit Open Dock",
      run: () => {
        close();
        void shell.quit();
      },
    },
  ];
}

const Check = () => (
  <svg viewBox="0 0 12 12" width="10" height="10" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M2.2 6.4 4.8 9 9.8 3" />
  </svg>
);

/**
 * The dock's right-click menu, macOS style: opens where the cursor is, above
 * the bar (below it when the bar is at the top). Arrow keys, Enter and Escape
 * work; hovering highlights in the accent colour.
 */
export const DockMenu = forwardRef<HTMLDivElement>(function DockMenu(_, ref) {
  const x = useUi((u) => u.menu?.x ?? 0);
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const el = useRef<HTMLDivElement | null>(null);
  const [left, setLeft] = useState<number | null>(null);
  const [active, setActive] = useState(-1);
  const update = useUpdates((u) => (u.status === "available" ? (u.info?.version ?? null) : null));
  const magnifying = useLayout((l) => magnifyMax(l.settings) > 1);
  const entries = buildEntries(top ? "top" : "bottom", update, magnifying);
  const actionable = entries.filter(isAction);

  useLayoutEffect(() => {
    const w = el.current?.offsetWidth ?? 200;
    setLeft(Math.round(Math.max(EDGE_GAP, Math.min(window.innerWidth - w - EDGE_GAP, x - 22))));
  }, [x]);

  useEffect(() => {
    el.current?.focus({ preventScroll: true });
  }, []);

  const onKey = (e: KeyboardEvent) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const d = e.key === "ArrowDown" ? 1 : -1;
      setActive((a) => (a < 0 ? (d > 0 ? 0 : actionable.length - 1) : (a + d + actionable.length) % actionable.length));
    } else if ((e.key === "Enter" || e.key === " ") && active >= 0) {
      e.preventDefault();
      actionable[active]!.run();
    }
  };

  const offset = bar.bottom + bar.height + 8;
  return (
    <motion.div
      ref={(n) => {
        el.current = n;
        if (typeof ref === "function") ref(n);
        else if (ref) ref.current = n;
      }}
      className={s.menu}
      role="menu"
      tabIndex={-1}
      data-shape-radius={RADIUS}
      style={{ left: left ?? -9999, ...(top ? { top: offset } : { bottom: offset }), transformOrigin: top ? "22px 0%" : "22px 100%" }}
      // macOS menus appear at once and fade out.
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0, transition: { duration: 0.2 } }}
      transition={{ duration: 0.06 }}
      onKeyDown={onKey}
      onContextMenu={(e) => e.preventDefault()}
      onPointerLeave={() => setActive(-1)}
    >
      <GlassLayer radius={RADIUS} look={MENU_LOOK} />
      {entries.map((e) => {
        if ("separator" in e) return <div key={e.id} className={s.separator} role="separator" />;
        if ("header" in e) return <div key={e.id} className={s.header} role="presentation">{e.header}</div>;
        const i = actionable.indexOf(e);
        return (
          <button
            key={e.id}
            role={e.checked === undefined ? "menuitem" : "menuitemradio"}
            aria-checked={e.checked}
            className={`${s.item} ${e.accent ? s.accent : ""} ${active === i ? s.active : ""}`}
            onPointerEnter={() => setActive(i)}
            onClick={e.run}
          >
            <span className={s.check}>{e.checked ? <Check /> : e.accent ? <span className={s.dot} aria-hidden /> : null}</span>
            <span>{e.label}</span>
            {e.shortcut ? <span className={s.shortcut}>{e.shortcut}</span> : <span />}
          </button>
        );
      })}
    </motion.div>
  );
});
