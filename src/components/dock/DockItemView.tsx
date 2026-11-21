import { useSortable } from "@dnd-kit/sortable";
import { AnimatePresence, motion } from "motion/react";
import { memo, useEffect, useRef, type CSSProperties, type KeyboardEventHandler, type MouseEvent, type PointerEvent } from "react";
import { useMagnification } from "../../lib/magnify";
import { apps } from "../../lib/tauri";
import type { DockItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useStacks } from "../../store/stacks";
import { useUi } from "../../store/ui";
import { dock, motion as m, widthForUnits } from "../../styles/tokens";
import { getWidget } from "../../widgets/registry";
import { AppIcon } from "./AppIcon";
import { FolderTile } from "./FolderTile";
import { WidgetHost } from "./WidgetHost";
import s from "./Dock.module.css";
import { logged } from "../../lib/log";

/** Width of a separator's slot content (the line sits in the middle). */
export const SEPARATOR_WIDTH = 8;

/** The instance's size if the widget still offers it, else the widget's default. */
export function effectiveSize(item: DockItem) {
  if (item.kind !== "widget") return undefined;
  const man = getWidget(item.widgetId)?.manifest;
  return man && !man.sizes[item.size] ? man.defaultSize : item.size;
}

export function itemWidth(item: DockItem): number {
  if (item.kind === "app" || item.kind === "folder") return dock.appSlot;
  if (item.kind === "separator") return SEPARATOR_WIDTH;
  const man = getWidget(item.widgetId)?.manifest;
  const size = man?.sizes[item.size] ?? man?.sizes[man.defaultSize];
  return widthForUnits(size?.w ?? 1);
}

const fileKey = (p: string) => (p.split(/[\\/]/).pop() ?? p).toLowerCase();

export function isRunning(item: DockItem, running: Set<string>): boolean {
  if (item.kind !== "app") return false;
  return [item.app.path, ...(item.app.match ?? [])].some((p) => running.has(fileKey(p)));
}

/** Name shown in the hover bubble (apps and folders only). */
export function itemLabel(item: DockItem): string | undefined {
  if (item.kind === "app") return item.app.name;
  if (item.kind === "folder") return item.name;
  return undefined;
}

/** Stable pseudo-random phase so items don't wiggle in sync. */
const phase = (id: string) => {
  let h = 0;
  for (const c of id) h = (h * 31 + c.charCodeAt(0)) | 0;
  return `${-(Math.abs(h) % 400)}ms`;
};

interface Props {
  item: DockItem;
  running: boolean;
  editMode: boolean;
  wiggle: boolean;
  sorting: boolean;
  /** Centre of the slot in base row coordinates (magnification); undefined: doesn't magnify. */
  center?: number;
}

export const DockItemView = memo(function DockItemView({ item, running, editMode, wiggle, sorting, center }: Props) {
  // Only icons magnify (apps and folders), as in the macOS Dock; widgets are pushed aside.
  const mag = useMagnification(item.kind === "app" || item.kind === "folder" ? center : undefined);
  const remove = useLayout((l) => l.remove);
  const cycleSize = useLayout((l) => l.cycleSize);
  const enterEdit = useUi((u) => u.enterEdit);
  const setUi = useUi((u) => u.set);
  const open = useUi((u) => u.popover?.anchorId === item.instanceId);
  const { setNodeRef, attributes, listeners, transform, transition, isDragging } = useSortable({
    id: item.instanceId,
    disabled: !editMode,
  });
  const longPress = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pressStart = useRef<{ x: number; y: number } | null>(null);
  // The click that ends a long press must not also act on the item (it would
  // cycle a widget's size or open a folder right after edit mode starts).
  const swallowClick = useRef(false);

  const width = itemWidth(item);
  const label = itemLabel(item);
  const style: CSSProperties = {
    transform: transform ? `translate3d(${Math.round(transform.x)}px, 0, 0)` : undefined,
    transition: sorting ? transition : undefined,
    zIndex: isDragging ? 10 : undefined,
  };

  const cancelLongPress = () => {
    if (longPress.current) clearTimeout(longPress.current);
    longPress.current = null;
    pressStart.current = null;
  };
  const onPointerDown = (e: PointerEvent) => {
    listeners?.onPointerDown?.(e);
    swallowClick.current = false;
    if (!editMode && e.button === 0) {
      // Press and hold enters edit mode, like iOS/macOS.
      pressStart.current = { x: e.clientX, y: e.clientY };
      longPress.current = setTimeout(() => {
        longPress.current = null;
        swallowClick.current = true;
        enterEdit(false);
      }, 550);
    }
  };
  // Removed mid-press (or the dock remounted): no stray edit mode later.
  useEffect(() => () => {
    if (longPress.current) clearTimeout(longPress.current);
  }, []);
  const onPointerMove = (e: PointerEvent) => {
    const p = pressStart.current;
    if (p && Math.hypot(e.clientX - p.x, e.clientY - p.y) > 6) cancelLongPress();
  };

  const showTip = () => {
    const ui = useUi.getState();
    if (label && !editMode && !ui.dragging && !ui.popover)
      setUi({ tip: { label, anchorId: item.instanceId, app: item.kind === "app" && running ? item.app : undefined } });
  };
  const hideTip = () => {
    if (useUi.getState().tip?.anchorId === item.instanceId) setUi({ tip: null });
  };

  const onClick = (e: MouseEvent) => {
    if (swallowClick.current) {
      swallowClick.current = false;
      return;
    }
    if (useUi.getState().dragging) return;
    if (item.kind === "folder") {
      setUi({ popover: open ? null : { kind: "folder", anchorId: item.instanceId }, tip: null });
      return;
    }
    if (editMode) {
      if (item.kind === "widget") cycleSize(item.instanceId);
      return;
    }
    // A widget stack opens the panel of the page it shows.
    const pageId = item.kind === "widget" && item.widgetId === "smart-stack" ? useStacks.getState().page[item.instanceId] : undefined;
    const panel = item.kind === "widget" ? getWidget(pageId ?? item.widgetId)?.manifest.panel : undefined;
    // A click on the widget's own controls (play, seek...) stays theirs.
    const own = (e.target as HTMLElement).closest("button, input, a, [role=slider]");
    if (item.kind === "widget" && panel && !(own && e.currentTarget.contains(own) && own !== e.currentTarget)) {
      setUi({ popover: open ? null : { kind: panel, anchorId: item.instanceId, widgetId: pageId }, tip: null });
      return;
    }
    if (item.kind === "app") {
      setUi({ tip: null });
      void apps.activate(item.app).catch(logged(`launch ${item.app.name}`));
    }
  };

  const kindClass = item.kind === "widget" ? s.widget : item.kind === "separator" ? s.separatorItem : s.app;
  const hasSettings = item.kind === "widget" && !!getWidget(item.widgetId)?.manifest.settingsSchema?.length;

  return (
    // Outer node: dnd-kit owns its transform. Inner node: Motion owns width/scale.
    <div
      ref={setNodeRef}
      className={s.sortable}
      data-item-id={item.instanceId}
      style={style}
      {...attributes}
      onPointerDown={onPointerDown}
      onPointerUp={cancelLongPress}
      onPointerMove={onPointerMove}
      onPointerCancel={cancelLongPress}
      onPointerLeave={() => {
        cancelLongPress();
        hideTip();
      }}
      onPointerEnter={showTip}
      onKeyDown={listeners?.onKeyDown as KeyboardEventHandler | undefined}
      role="button"
      tabIndex={-1}
      aria-label={label ?? (item.kind === "widget" ? getWidget(item.widgetId)?.manifest.name : "Separator")}
    >
      <motion.div
        className={s.slot}
        style={{ marginLeft: mag.margin, marginRight: mag.margin }}
        initial={{ width: 0, opacity: 0, scale: 0.5 }}
        animate={{ width: width + dock.gap, opacity: 1, scale: isDragging ? 1.06 : 1 }}
        exit={{ width: 0, opacity: 0, scale: 0.5, transition: m.spring }}
        transition={m.spring}
      >
        <motion.div
          className={`${s.item} ${kindClass} ${editMode && wiggle && !isDragging ? s.wiggle : ""}`}
          data-anchor={item.instanceId}
          style={{ width, animationDelay: phase(item.instanceId) }}
          whileTap={editMode || item.kind === "separator" ? undefined : { scale: 0.92 }}
          transition={m.spring}
          onClick={onClick}
          title={editMode && item.kind === "widget" ? "Click to change size, drag to move" : undefined}
        >
          {item.kind === "app" && <AppIcon app={item.app} running={running} scale={mag.scale} />}
          {item.kind === "folder" && <FolderTile folder={item} open={open} scale={mag.scale} />}
          {item.kind === "separator" && <span className={s.separator} />}
          {item.kind === "widget" && (
            <WidgetHost
              instanceId={item.instanceId}
              widgetId={item.widgetId}
              size={effectiveSize(item)!}
              variant={item.variant}
              settings={item.settings}
            />
          )}
          <AnimatePresence>
            {editMode && !isDragging && hasSettings && (
              <motion.button
                key="settings"
                className={s.gear}
                aria-label="Widget settings"
                title="Settings"
                initial={{ scale: 0, opacity: 0 }}
                animate={{ scale: 1, opacity: 1 }}
                exit={{ scale: 0, opacity: 0 }}
                transition={m.springBouncy}
                onPointerDown={(e) => e.stopPropagation()}
                onClick={(e) => {
                  e.stopPropagation();
                  setUi({ popover: open ? null : { kind: "settings", anchorId: item.instanceId } });
                }}
              >
                <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="#fff" strokeWidth="2.4" strokeLinecap="round" aria-hidden>
                  <circle cx="12" cy="12" r="3.2" />
                  <path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7" />
                </svg>
              </motion.button>
            )}
            {editMode && !isDragging && (
              <motion.button
                key="remove"
                className={`${s.remove} ${item.kind === "separator" ? s.removeSmall : ""}`}
                aria-label="Remove from dock"
                initial={{ scale: 0, opacity: 0 }}
                animate={{ scale: 1, opacity: 1 }}
                exit={{ scale: 0, opacity: 0 }}
                transition={m.springBouncy}
                onPointerDown={(e) => e.stopPropagation()}
                onClick={(e) => {
                  e.stopPropagation();
                  remove(item.instanceId);
                }}
              >
                <span />
              </motion.button>
            )}
          </AnimatePresence>
        </motion.div>
      </motion.div>
    </div>
  );
});
