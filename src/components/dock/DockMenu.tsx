import { motion } from "motion/react";
import { forwardRef, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { shell } from "../../lib/tauri";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { GlassLayer } from "./GlassLayer";
import { useUpdates } from "../../lib/updates";
import s from "./Menu.module.css";
import { fmt, messages } from "../../i18n";
import { arrowTarget, useDialogFocus } from "../../lib/a11y";

const RADIUS = 12;
const EDGE_GAP = 8;

type Action = { id: string; label: string; accent?: boolean; checked?: boolean; shortcut?: string; run: () => void };
type Entry = Action | { id: string; separator: true } | { id: string; header: string };

const isAction = (e: Entry): e is Action => "run" in e;

function close() {
  useUi.getState().set({ menu: null });
}

/**
 * Four everyday actions, nothing to aim for: magnification, position and the
 * rest live in Settings. Title-case labels, an ellipsis when a window
 * follows, nothing in red (macOS menus never colour destructive items).
 */
function buildEntries(update: string | null, insertAt: number | undefined): Entry[] {
  const t = messages().dock;
  return [
    ...(insertAt !== undefined
      ? ([
          {
            id: "insert-separator",
            label: t.insertSeparator,
            run: () => {
              close();
              useLayout.getState().addSeparator(insertAt);
            },
          },
          { id: "sep-insert", separator: true },
        ] satisfies Entry[])
      : []),
    ...(update
      ? ([
          {
            id: "update",
            label: fmt(t.updateTo, { version: update }),
            accent: true,
            run: () => useUi.getState().set({ menu: null, settingsOpen: true, popover: null }),
          },
          { id: "sep-update", separator: true },
        ] satisfies Entry[])
      : []),
    { id: "widgets", label: t.addWidgets, run: () => useUi.getState().openGallery() },
    {
      id: "edit",
      label: t.editDock,
      run: () => {
        close();
        useUi.getState().enterEdit(false);
      },
    },
    { id: "settings", label: t.settings, run: () => useUi.getState().set({ menu: null, settingsOpen: true, popover: null }) },
    { id: "sep-quit", separator: true },
    {
      id: "close",
      label: t.quit,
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
  // Undefined once the menu closes: it fades out where it was (it used to
  // fall back to 0 and jump to the screen's left edge during its exit).
  const x = useUi((u) => u.menu?.x);
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const el = useRef<HTMLDivElement | null>(null);
  const [left, setLeft] = useState<number | null>(null);
  const [active, setActive] = useState(-1);
  const update = useUpdates((u) => (u.status === "available" ? (u.info?.version ?? null) : null));
  const insertAt = useUi((u) => u.menu?.insertAt);
  const entries = buildEntries(update, insertAt);
  const actionable = entries.filter(isAction);

  useLayoutEffect(() => {
    if (x === undefined) return;
    const w = el.current?.offsetWidth ?? 200;
    setLeft(Math.round(Math.max(EDGE_GAP, Math.min(window.innerWidth - w - EDGE_GAP, x - 22))));
  }, [x]);

  // Focus in on open (the first item when opened from the keyboard), back to
  // the dock item on close.
  const open = useUi((u) => !!u.menu);
  useDialogFocus(el, { open });
  // The highlighted item holds real focus, so Narrator reads it as it moves.
  useEffect(() => {
    if (active >= 0) el.current?.querySelectorAll<HTMLElement>("[role^=menuitem]")[active]?.focus({ preventScroll: true });
  }, [active]);

  const onKey = (e: KeyboardEvent) => {
    const at = actionable.findIndex((_, i) => el.current?.querySelectorAll("[role^=menuitem]")[i] === document.activeElement);
    const to = arrowTarget(e.key, at >= 0 ? at : active, actionable.length, "vertical");
    if (to !== null) {
      e.preventDefault();
      setActive(to);
    } else if (e.key === "Tab") {
      // A menu is one stop: Tab closes it, as on Windows.
      e.preventDefault();
      close();
    } else if ((e.key === "Enter" || e.key === " ") && active >= 0 && document.activeElement === el.current) {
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
      aria-label={messages().dock.dock}
      tabIndex={-1}
      data-shape-radius={RADIUS}
      data-shape-live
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
      <GlassLayer radius={RADIUS} />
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
            tabIndex={-1}
            onFocus={() => setActive(i)}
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
