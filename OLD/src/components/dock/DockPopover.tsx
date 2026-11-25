import { AnimatePresence, motion } from "motion/react";
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type MouseEvent, type ReactNode } from "react";
import { apps, isTauri, tray, type TrayItem } from "../../lib/tauri";
import { useBarMetrics } from "../../lib/useBarMetrics";
import type { FolderItem, WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useUi, type Popover } from "../../store/ui";
import { motion as m, radii } from "../../styles/tokens";
import { AppImage } from "./AppIcon";
import { CalendarPanel } from "./CalendarPanel";
import { ScreenTimePanel } from "./ScreenTimePanel";
import { ClockPanel, MediaPanel, SystemPanel, WallpaperPanel, WeatherPanel } from "./panels";
import { AiPanel } from "./panels/AiPanel";
import { AudioPanel } from "./panels/AudioPanel";
import { ClipboardPanel } from "./panels/ClipboardPanel";
import { HomePanel } from "./panels/HomePanel";
import { PostHogPanel } from "../widget-kit/online/PostHogPanel";
import { OsuPanel } from "../widget-kit/osu/OsuPanel";
import { PANEL_KINDS, type PanelKind } from "../../widgets/types";
import { GlassLayer } from "./GlassLayer";
import { WidgetSettings } from "./WidgetSettings";
import s from "./Popover.module.css";
import { log, logged } from "../../lib/log";
import { fmt, messages, useMessages } from "../../i18n";
import { widgetName as nameOfWidget } from "../../widgets/i18n";
import { dockItemFor, useDialogFocus } from "../../lib/a11y";
import { getWidget } from "../../widgets/registry";

const EDGE_GAP = 12;

/** Sample tray used in the browser preview (no shell to ask). */
const BROWSER_TRAY: TrayItem[] = ["OneDrive", "Discord", "Steam", "NVIDIA", "Spotify", "Telegram"].map((name) => ({
  name,
  path: `${name.toLowerCase()}.exe`,
  icon: null,
}));

/** Scale the popover grows from (and shrinks back to), at the item it belongs to. */
const ORIGIN_SCALE = 0.35;

/**
 * Grid or panel that opens above (or below) a dock item: a folder's apps, the
 * system tray, a widget's panel. It grows out of the item that opened it and
 * shrinks back into it; reopening mid-close reverses from where it is.
 * Positioned from layout boxes so the window region stays exact.
 *
 * `onElements`: every popover currently mounted (one open, maybe one still
 * closing), so the window region keeps a closing popover visible until its
 * exit animation ends.
 */
export function DockPopover({ onElements }: { onElements: (els: HTMLElement[]) => void }) {
  const popover = useUi((u) => u.popover);
  const nodes = useRef(new Set<HTMLElement>());
  const report = useRef(onElements);
  report.current = onElements;

  const track = useCallback((n: HTMLElement, on: boolean) => {
    if (on) nodes.current.add(n);
    else nodes.current.delete(n);
    report.current([...nodes.current]);
  }, []);

  return (
    <AnimatePresence>{popover && <PopoverCard key={`${popover.kind}:${popover.anchorId}`} popover={popover} track={track} />}</AnimatePresence>
  );
}

function PopoverCard({ popover, track }: { popover: Popover; track: (n: HTMLElement, on: boolean) => void }) {
  const items = useLayout((l) => l.items);
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const inner = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<{ left: number; originX: number } | null>(null);

  const folder = popover.kind === "folder" ? items.find((i): i is FolderItem => i.instanceId === popover.anchorId && i.kind === "folder") : undefined;

  /** Large reading panels opened by clicking a widget (calendar, app usage). */
  const isPanel = (PANEL_KINDS as readonly string[]).includes(popover.kind);
  const anchor = popover.kind === "settings" || isPanel ? items.find((i): i is WidgetItem => i.instanceId === popover.anchorId && i.kind === "widget") : undefined;
  // A widget stack page's panel reads that page's widget, not the stack.
  const widget = anchor && isPanel && popover.widgetId ? { ...anchor, widgetId: popover.widgetId, settings: {} } : anchor;

  // Folder or widget deleted while open: close. (Only while this card is the
  // open one: a card still closing must not close its successor.)
  const current = useUi((u) => u.popover === popover);
  useEffect(() => {
    if (!current) return;
    if ((popover.kind === "folder" && !folder) || ((popover.kind === "settings" || isPanel) && !widget)) useUi.getState().set({ popover: null });
  }, [current, popover, folder, widget, isPanel]);

  // A dialog for Narrator: named after what opened it. Focus moves in on open
  // and back to that dock item on close (Escape, a click on the item again).
  const shownName = widget ? (getWidget(widget.widgetId) ? nameOfWidget(widget.widgetId) : messages().dock.widget) : "";
  const label = folder ? fmt(messages().dock.folderLabel, { name: folder.name }) : popover.kind === "tray" ? messages().widgets.systemTray : popover.kind === "settings" ? fmt(messages().dock.widgetSettingsOf, { name: shownName }) : shownName || messages().dock.panel;
  useDialogFocus(inner, { open: current, returnTo: () => dockItemFor(popover.anchorId) });

  useLayoutEffect(() => {
    if (!inner.current) return;
    const anchor = document.querySelector<HTMLElement>(`[data-anchor="${CSS.escape(popover.anchorId)}"]`);
    const b = anchor?.getBoundingClientRect();
    const w = inner.current.offsetWidth;
    const center = b ? b.left + b.width / 2 : window.innerWidth / 2;
    const left = Math.round(Math.max(EDGE_GAP, Math.min(window.innerWidth - w - EDGE_GAP, center - w / 2)));
    // The point of the popover's edge right over the item: it grows from there.
    const originX = Math.round(Math.max(0, Math.min(w, center - left)));
    setPlace((p) => (p && p.left === left && p.originX === originX ? p : { left, originX }));
  });

  const setRef = useCallback(
    (n: HTMLDivElement | null) => {
      const prev = inner.current;
      inner.current = n;
      if (n) track(n, true);
      else if (prev) track(prev, false);
    },
    [track],
  );

  const offset = bar.bottom + bar.height + 10;
  const nudge = top ? -10 : 10;
  // Panels follow the bar's size: a small bar (zoomed to 75 %) gets panels
  // at the same scale. The content is zoomed inside an unzoomed card, so the
  // card's box (placement, window region) is the size it is drawn.
  const k = bar.scale;
  const radius = Math.round((isPanel ? radii.panel : radii.card) * k);

  return (
    <motion.div
      ref={setRef}
      className={`${s.popover} ${isPanel ? s.wide : ""}`}
      data-shape-radius={radius}
      data-shape-live
      style={{
        borderRadius: radius,
        left: place?.left ?? -9999,
        ...(top ? { top: offset } : { bottom: offset }),
        transformOrigin: `${place ? `${place.originX}px` : "50%"} ${top ? "0%" : "100%"}`,
      }}
      initial={{ opacity: 0, scale: ORIGIN_SCALE, y: nudge }}
      animate={{ opacity: 1, scale: 1, y: 0, transition: { ...m.springPanel, opacity: { duration: m.duration.fast, ease: "easeOut" } } }}
      exit={{
        opacity: 0,
        scale: ORIGIN_SCALE,
        y: nudge,
        transition: { ...m.springPanel, opacity: { duration: m.duration.base, ease: "easeIn", delay: 0.05 } },
      }}
      onContextMenu={(e) => e.preventDefault()}
      role="dialog"
      aria-label={label}
      tabIndex={-1}
      // Closing (exit animation): out of reach of Tab and the screen reader.
      inert={!current}
    >
      <GlassLayer radius={radius} />
      <div style={k === 1 ? undefined : { zoom: k }}>
        {popover.kind === "folder" && folder && <FolderGrid folder={folder} />}
        {popover.kind === "tray" && <TrayGrid />}
        {popover.kind === "settings" && widget && <WidgetSettings item={widget} />}
        {popover.kind === "calendar" && widget && <CalendarPanel item={widget} />}
        {isPanel && widget && popover.kind !== "calendar" && <PanelBody kind={popover.kind as PanelKind} item={widget} />}
      </div>
    </motion.div>
  );
}

/** `item`: the widget that opened the panel (some panels read its settings). */
function PanelBody({ kind, item }: { kind: PanelKind; item: WidgetItem }) {
  switch (kind) {
    case "screen-time":
      return <ScreenTimePanel />;
    case "media":
      return <MediaPanel />;
    case "clock":
      return <ClockPanel />;
    case "weather":
      return <WeatherPanel />;
    case "system":
      return <SystemPanel />;
    case "ai":
      return <AiPanel />;
    case "osu":
      return <OsuPanel item={item} />;
    case "wallpaper":
      return <WallpaperPanel />;
    case "audio":
      return <AudioPanel />;
    case "clipboard":
      return <ClipboardPanel />;
    case "home":
      return <HomePanel item={item} />;
    case "posthog":
      return <PostHogPanel item={item} />;
    default:
      return null;
  }
}

function Cell({
  label,
  onClick,
  onContextMenu,
  children,
  badge,
}: {
  label: string;
  onClick: () => void;
  onContextMenu?: (e: MouseEvent) => void;
  children: ReactNode;
  badge?: ReactNode;
}) {
  return (
    <div className={s.cell}>
      <motion.button className={s.cellButton} title={label} aria-label={label} whileTap={{ scale: 0.9 }} transition={m.spring} onClick={onClick} onContextMenu={onContextMenu}>
        {children}
      </motion.button>
      {badge}
    </div>
  );
}

function FolderGrid({ folder }: { folder: FolderItem }) {
  const editMode = useUi((u) => u.editMode);
  const rename = useLayout((l) => l.renameFolder);
  const take = useLayout((l) => l.takeFromFolder);
  const close = () => useUi.getState().set({ popover: null });
  const t = useMessages().dock;

  return (
    <div className={s.body}>
      {editMode ? (
        <input
          className={s.titleInput}
          value={folder.name}
          onChange={(e) => rename(folder.instanceId, e.target.value)}
          onBlur={(e) => !e.target.value.trim() && rename(folder.instanceId, t.folder)}
          spellCheck={false}
          aria-label={t.folderName}
        />
      ) : (
        <div className={s.title}>{folder.name}</div>
      )}
      {folder.apps.length === 0 ? (
        <p className={s.hint}>{editMode ? t.folderDropHint : t.folderEmpty}</p>
      ) : (
        <div className={s.grid}>
          {folder.apps.map((a, i) => (
            <Cell
              key={`${a.path}-${i}`}
              label={a.name}
              onClick={() => {
                if (editMode) return;
                close();
                void apps.activate(a).catch(logged(`launch ${a.name}`));
              }}
              badge={
                editMode && (
                  <button className={s.takeOut} aria-label={fmt(t.takeOut, { name: a.name })} onClick={() => take(folder.instanceId, i)}>
                    <span />
                  </button>
                )
              }
            >
              <AppImage path={a.path} name={a.name} className={s.icon} />
              <span className={s.cellLabel}>{a.name}</span>
            </Cell>
          ))}
        </div>
      )}
    </div>
  );
}

function TrayGrid() {
  const [list, setList] = useState<TrayItem[] | null>(null);
  useEffect(() => {
    let alive = true;
    const load = () =>
      (isTauri ? tray.items() : Promise.resolve(BROWSER_TRAY)).then((v) => alive && setList(v)).catch((e) => {
        log.warn("tray items", e);
        if (alive) setList([]);
      });
    void load();
    const t = setInterval(load, 3000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, []);

  const close = () => useUi.getState().set({ popover: null });
  const t = useMessages().dock;

  return (
    <div className={s.body}>
      {list === null ? (
        <div className={s.grid}>
          {Array.from({ length: 5 }, (_, i) => (
            <div key={i} className={s.cell}>
              <div className={`${s.trayButton} ${s.skeleton}`} />
            </div>
          ))}
        </div>
      ) : list.length === 0 ? (
        <p className={s.hint}>{t.trayEmpty}</p>
      ) : (
        <div className={`${s.grid} ${s.trayGrid}`}>
          {list.map((t) => (
            <Cell
              key={t.path}
              label={t.name}
              onClick={() => {
                close();
                void apps.activate({ name: t.name, path: t.path }).catch(logged(`launch ${t.name}`));
              }}
              // The app's own menu, as on the taskbar. It takes focus, which
              // closes the popover by itself.
              onContextMenu={(e) => {
                e.preventDefault();
                e.stopPropagation();
                if (isTauri) void tray.menu(t.path);
              }}
            >
              <span className={s.trayButton}>
                {t.icon ? <img className={s.trayIcon} src={t.icon} alt="" draggable={false} /> : <AppImage path={t.path} name={t.name} className={s.trayIcon} />}
              </span>
            </Cell>
          ))}
        </div>
      )}
    </div>
  );
}
