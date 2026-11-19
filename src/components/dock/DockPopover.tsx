import { motion } from "motion/react";
import { forwardRef, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { apps, isTauri, tray, type TrayItem } from "../../lib/tauri";
import { useBarMetrics } from "../../lib/useBarMetrics";
import type { FolderItem, WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { motion as m, radii, readingGlass } from "../../styles/tokens";
import { AppImage } from "./AppIcon";
import { CalendarPanel } from "./CalendarPanel";
import { ScreenTimePanel } from "./ScreenTimePanel";
import { ClockPanel, MediaPanel, SystemPanel, WeatherPanel } from "./panels";
import { PANEL_KINDS, type PanelKind } from "../../widgets/types";
import { GlassLayer } from "./GlassLayer";
import { WidgetSettings } from "./WidgetSettings";
import s from "./Popover.module.css";

const EDGE_GAP = 12;

/** The calendar is a large reading surface: frostier, more tinted glass than a folder grid. */
const CALENDAR_GLASS = {
  frost: readingGlass.frost + 1.2,
  tint: {
    light: [0.97, 0.97, 0.98, 0.74] as [number, number, number, number],
    dark: [0.1, 0.1, 0.12, 0.78] as [number, number, number, number],
  },
};

/** Sample tray used in the browser preview (no shell to ask). */
const BROWSER_TRAY: TrayItem[] = ["OneDrive", "Discord", "Steam", "NVIDIA", "Spotify", "Telegram"].map((name) => ({
  name,
  path: `${name.toLowerCase()}.exe`,
  icon: null,
}));

/**
 * Grid that opens above (or below) a dock item: a folder's apps or the
 * system tray. Positioned from layout boxes so the window region stays exact.
 */
export const DockPopover = forwardRef<HTMLDivElement>(function DockPopover(_, ref) {
  const popover = useUi((u) => u.popover);
  const items = useLayout((l) => l.items);
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const inner = useRef<HTMLDivElement | null>(null);
  const [left, setLeft] = useState<number | null>(null);

  const folder = popover?.kind === "folder" ? items.find((i): i is FolderItem => i.instanceId === popover.anchorId && i.kind === "folder") : undefined;

  /** Large reading panels opened by clicking a widget (calendar, screen time). */
  const isPanel = !!popover && (PANEL_KINDS as readonly string[]).includes(popover.kind);
  const widget = popover?.kind === "settings" || isPanel ? items.find((i): i is WidgetItem => i.instanceId === popover.anchorId && i.kind === "widget") : undefined;

  // Folder or widget deleted while open: close.
  useEffect(() => {
    if ((popover?.kind === "folder" && !folder) || ((popover?.kind === "settings" || isPanel) && !widget)) useUi.getState().set({ popover: null });
  }, [popover, folder, widget, isPanel]);

  useLayoutEffect(() => {
    if (!popover || !inner.current) return;
    const anchor = document.querySelector<HTMLElement>(`[data-anchor="${CSS.escape(popover.anchorId)}"]`);
    const b = anchor?.getBoundingClientRect();
    const w = inner.current.offsetWidth;
    const center = b ? b.left + b.width / 2 : window.innerWidth / 2;
    setLeft(Math.round(Math.max(EDGE_GAP, Math.min(window.innerWidth - w - EDGE_GAP, center - w / 2))));
  });

  if (!popover) return null;
  const offset = bar.bottom + bar.height + 10;

  return (
    <motion.div
      key={`${popover.kind}:${popover.anchorId}`}
      ref={(n) => {
        inner.current = n;
        if (typeof ref === "function") ref(n);
        else if (ref) ref.current = n;
      }}
      className={`${s.popover} ${isPanel ? s.wide : ""}`}
      data-shape-radius={isPanel ? radii.panel : radii.card}
      style={{ left: left ?? -9999, ...(top ? { top: offset } : { bottom: offset }), transformOrigin: top ? "50% 0%" : "50% 100%" }}
      initial={{ opacity: 0, scale: 0.94, y: top ? -8 : 8 }}
      animate={{ opacity: 1, scale: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.96 }}
      transition={m.springGentle}
      onContextMenu={(e) => e.preventDefault()}
    >
      <GlassLayer radius={isPanel ? radii.panel : radii.card} look={isPanel ? CALENDAR_GLASS : readingGlass} />
      {popover.kind === "folder" && folder && <FolderGrid folder={folder} />}
      {popover.kind === "tray" && <TrayGrid />}
      {popover.kind === "settings" && widget && <WidgetSettings item={widget} />}
      {popover.kind === "calendar" && widget && <CalendarPanel item={widget} />}
      {isPanel && widget && popover.kind !== "calendar" && <PanelBody kind={popover.kind as PanelKind} />}
    </motion.div>
  );
});

function PanelBody({ kind }: { kind: PanelKind }) {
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
    default:
      return null;
  }
}

function Cell({ label, onClick, children, badge }: { label: string; onClick: () => void; children: ReactNode; badge?: ReactNode }) {
  return (
    <div className={s.cell}>
      <motion.button className={s.cellButton} title={label} aria-label={label} whileTap={{ scale: 0.9 }} transition={m.spring} onClick={onClick}>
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

  return (
    <div className={s.body}>
      {editMode ? (
        <input
          className={s.titleInput}
          value={folder.name}
          onChange={(e) => rename(folder.instanceId, e.target.value)}
          onBlur={(e) => !e.target.value.trim() && rename(folder.instanceId, "Folder")}
          spellCheck={false}
          aria-label="Folder name"
        />
      ) : (
        <div className={s.title}>{folder.name}</div>
      )}
      {folder.apps.length === 0 ? (
        <p className={s.hint}>{editMode ? "Drag an app onto the folder to put it here." : "Empty. Right-click the dock, then drag apps onto this folder."}</p>
      ) : (
        <div className={s.grid}>
          {folder.apps.map((a, i) => (
            <Cell
              key={`${a.path}-${i}`}
              label={a.name}
              onClick={() => {
                if (editMode) return;
                close();
                void apps.activate(a).catch((e) => console.warn(e));
              }}
              badge={
                editMode && (
                  <button className={s.takeOut} aria-label={`Take ${a.name} out of the folder`} onClick={() => take(folder.instanceId, i)}>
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
      (isTauri ? tray.items() : Promise.resolve(BROWSER_TRAY)).then((v) => alive && setList(v)).catch(() => alive && setList([]));
    void load();
    const t = setInterval(load, 3000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, []);

  const close = () => useUi.getState().set({ popover: null });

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
        <p className={s.hint}>No apps in the system tray.</p>
      ) : (
        <div className={`${s.grid} ${s.trayGrid}`}>
          {list.map((t) => (
            <Cell
              key={t.path}
              label={t.name}
              onClick={() => {
                close();
                void apps.activate({ name: t.name, path: t.path }).catch((e) => console.warn(e));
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
