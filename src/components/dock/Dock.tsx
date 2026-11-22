import { useDroppable } from "@dnd-kit/core";
import { horizontalListSortingStrategy, SortableContext } from "@dnd-kit/sortable";
import { animate, AnimatePresence, motion } from "motion/react";
import { forwardRef, useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from "react";
import { dockPointer, magnifyExtra, magnifyFitMax, magnifyMax, MAGNIFY_USEFUL, useMagnifyZone } from "../../lib/magnify";
import { listen } from "../../lib/tauri";
import { announce, rovingKeys } from "../../lib/a11y";
import { useMedia } from "../../lib/useMedia";
import { useWidgetData } from "../../data/useWidgetData";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { dock, dockHeight, motion as m } from "../../styles/tokens";
import { DockItemView, isRunning, itemWidth } from "./DockItemView";
import { GlassLayer } from "./GlassLayer";
import { runningWidth, visibleOpen } from "./RunningApps";
import { APPS_GRIP, AppsCluster } from "./AppsCluster";
import { inAppsBlock, insertIndexAt, isAppsMarker, type AppItem, type DockItem, type FolderItem } from "../../store/layoutModel";
import s from "./Dock.module.css";

export const DOCK_DROP_ID = "dock";

/**
 * Too many items for the screen: the row scrolls sideways (wheel or drag),
 * and the edges fade where more items are hidden. Returns which edges fade.
 */
function useScrollFade(ref: React.RefObject<HTMLDivElement | null>): "" | "left" | "right" | "both" {
  const [fade, setFade] = useState<"" | "left" | "right" | "both">("");
  useEffect(() => {
    const r = ref.current;
    if (!r) return;
    const update = () => {
      const max = r.scrollWidth - r.clientWidth;
      const left = r.scrollLeft > 1;
      const right = max > 1 && r.scrollLeft < max - 1;
      setFade(left && right ? "both" : left ? "left" : right ? "right" : "");
    };
    // The vertical wheel scrolls the row sideways, like a horizontal list should.
    const onWheel = (e: WheelEvent) => {
      if (r.scrollWidth <= r.clientWidth || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
      e.preventDefault();
      r.scrollBy({ left: e.deltaY, behavior: e.deltaMode === 0 && Math.abs(e.deltaY) < 50 ? "auto" : "smooth" });
    };
    const ro = new ResizeObserver(update);
    ro.observe(r);
    Array.from(r.children).forEach((c) => ro.observe(c));
    const mo = new MutationObserver(() => {
      ro.disconnect();
      ro.observe(r);
      Array.from(r.children).forEach((c) => ro.observe(c));
      update();
    });
    mo.observe(r, { childList: true });
    r.addEventListener("scroll", update, { passive: true });
    r.addEventListener("wheel", onWheel, { passive: false });
    update();
    return () => {
      ro.disconnect();
      mo.disconnect();
      r.removeEventListener("scroll", update);
      r.removeEventListener("wheel", onWheel);
    };
  }, [ref]);
  return fade;
}

/** Room kept on each side of the magnification zone for the name bubble of an end icon. */
const ZONE_SIDE = 120;
/** Icons shrink back for about this long after the cursor leaves (zone kept meanwhile). */
const ZONE_LINGER = 450;

function useWindowWidth() {
  const [w, setW] = useState(() => window.innerWidth);
  useEffect(() => {
    const on = () => setW(window.innerWidth);
    window.addEventListener("resize", on);
    return () => window.removeEventListener("resize", on);
  }, []);
  return w;
}

interface DockProps {
  sorting: boolean;
}

export const Dock = forwardRef<HTMLDivElement, DockProps>(function Dock({ sorting }, ref) {
  const items = useLayout((l) => l.items);
  const wiggle = useLayout((l) => l.settings.wiggle);
  const editMode = useUi((u) => u.editMode);
  const galleryOpen = useUi((u) => u.galleryOpen);
  const paused = useUi((u) => u.dockHidden);
  const top = useLayout((l) => l.settings.position === "top");
  const topRef = useRef(top);
  topRef.current = top;
  const openGallery = useUi((u) => u.openGallery);
  const { setNodeRef: setDropRef, isOver } = useDroppable({ id: DOCK_DROP_ID });
  const el = useRef<HTMLDivElement | null>(null);
  const row = useRef<HTMLDivElement | null>(null);
  const fade = useScrollFade(row);
  const bar = useBarMetrics();
  const barRef = useRef(bar);
  barRef.current = bar;
  const reduceMotion = useMedia("(prefers-reduced-motion: reduce)");
  const reduceRef = useRef(reduceMotion);
  reduceRef.current = reduceMotion;

  // Moving to another screen (macOS): sink below the edge here, rise over there.
  // Same motion when a window covers the dock (the shell hides the window after it).
  useEffect(() => {
    // Off-screen distance, downwards (bottom edge) or upwards (top edge).
    const away = () => (barRef.current.height + barRef.current.bottom + 12) * (topRef.current ? -1 : 1);
    // Reduce Motion: the imperative animate() ignores <MotionConfig>, so jump instead of sliding.
    const sink = () => (reduceRef.current ? { duration: 0 } : { duration: 0.17, ease: [0.4, 0, 1, 1] as const });
    const rise = () => (reduceRef.current ? { duration: 0 } : m.springGentle);
    const offs = [
      listen<boolean>("shell://hidden", (hidden) => {
        useUi.getState().set({ dockHidden: hidden });
        if (!el.current) return;
        if (hidden) animate(el.current, { y: away() }, sink());
        else animate(el.current, { y: 0 }, rise());
      }),
      listen<null>("shell://monitor-leaving", () => {
        if (el.current) animate(el.current, { y: away() }, sink());
      }),
      listen<null>("shell://monitor-arrived", () => {
        if (el.current) animate(el.current, { y: [away(), 0] }, rise());
      }),
    ];
    return () => offs.forEach((p) => void p.then((f) => f()));
  }, []);

  // Always on: pinned apps' dots and the open, unpinned apps both need it.
  const appsData = useWidgetData("apps", { enabled: !paused });
  const running = useMemo(() => new Set(appsData.data?.running ?? []), [appsData.data]);
  // Apps and folders are drawn inside the Apps block; the bar itself holds the rest.
  const bar0 = useMemo(() => items.filter((i) => !inAppsBlock(i)), [items]);
  const pinned = useMemo(() => items.filter((i): i is AppItem | FolderItem => inAppsBlock(i)), [items]);
  const hasApps = useMemo(() => items.some(isAppsMarker), [items]);
  const ids = useMemo(() => bar0.map((i) => i.instanceId), [bar0]);
  const shown = useMemo(() => (hasApps ? visibleOpen(items, appsData.data?.open ?? []) : []), [items, hasApps, appsData.data]);

  // ---- magnification ----
  const max = useLayout((l) => magnifyMax(l.settings));
  const busy = useUi((u) => !!u.popover || !!u.menu || u.settingsOpen || u.dragging);
  const setZone = useMagnifyZone((z) => z.set);
  const winW = useWindowWidth();
  // Base layout: each slot's centre, and the row's total width without magnification.
  const base = useMemo(() => {
    const centers = new Map<string, number>();
    let x = 0;
    let runningStart = 0;
    const place = (it: DockItem) => {
      const w = itemWidth(it) + dock.gap;
      centers.set(it.instanceId, x + w / 2);
      x += w;
    };
    for (const it of bar0) {
      if (!isAppsMarker(it)) {
        place(it);
        continue;
      }
      if (editMode) x += APPS_GRIP;
      pinned.forEach(place);
      runningStart = x;
      x += runningWidth(shown.length);
    }
    return { centers, runningStart, total: x };
  }, [bar0, pinned, shown.length, editMode]);
  const rowPad = (dock.padding * 2 - dock.gap) * bar.scale;
  // A full dock still magnifies, as much as the screen has room for: it used
  // to switch off silently as soon as the wider bar would not fit (one more
  // open app was enough). Only a row with no room left (it scrolls) doesn't.
  const room = (winW - (bar.full ? 0 : 24) - rowPad) / bar.scale - base.total;
  const fitMax = magnifyFitMax(max, room);
  const extra = magnifyExtra(fitMax);
  const zoneWidth = bar.full ? winW : Math.ceil((base.total + extra) * bar.scale + rowPad + ZONE_SIDE * 2);
  const fits = fitMax >= MAGNIFY_USEFUL;
  const magnify = max > 1 && fits && !editMode && !galleryOpen && !busy && !paused;
  const setFit = useMagnifyZone((z) => z.setFit);
  useEffect(() => setFit(fitMax < max ? fitMax : null), [fitMax, max, setFit]);
  const linger = useRef<ReturnType<typeof setTimeout> | null>(null);

  const release = () => {
    dockPointer.set(Infinity);
    if (linger.current) clearTimeout(linger.current);
    linger.current = setTimeout(() => setZone(null), ZONE_LINGER);
  };
  useEffect(() => {
    if (!magnify) release();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [magnify]);
  useEffect(() => () => {
    if (linger.current) clearTimeout(linger.current);
  }, []);

  const onPointerMove = (e: PointerEvent) => {
    const r = row.current?.getBoundingClientRect();
    if (!magnify || !r) return;
    if (linger.current) clearTimeout(linger.current);
    linger.current = null;
    if (useMagnifyZone.getState().zone !== zoneWidth) setZone(zoneWidth);
    // The row widens around its centre: map the cursor back to base coordinates.
    dockPointer.set((e.clientX - (r.left + r.width / 2)) / bar.scale + base.total / 2);
  };

  // Entering edit mode: say once how to arrange the dock from the keyboard.
  useEffect(() => {
    if (editMode) announce("Editing the dock. Ctrl+Left and Right move the focused item, Delete removes it, Enter changes a widget's size. Escape when done.");
  }, [editMode]);

  // Roving tab stop: exactly one dock item is in the Tab order (the last one
  // focused, else the first), so Tab enters and leaves the dock in one press.
  useLayoutEffect(() => {
    const items = row.current?.querySelectorAll<HTMLElement>("[data-dock-key]");
    if (!items?.length) return;
    if (!Array.from(items).some((n) => n.getAttribute("tabindex") === "0")) items[0]!.setAttribute("tabindex", "0");
  });

  // Arrow keys, Home and End move between items; Shift+F10 or the Menu key
  // opens the dock's menu at the focused item, as a right-click would.
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) {
      e.preventDefault();
      const r = (document.activeElement as HTMLElement | null)?.getBoundingClientRect();
      openMenu(r ? r.left + r.width / 2 : window.innerWidth / 2);
      return;
    }
    if (row.current) rovingKeys(e, row.current);
  };

  const onContextMenu = (e: MouseEvent) => {
    e.preventDefault();
    openMenu(e.clientX);
  };

  const openMenu = (clientX: number) => {
    let insertAt: number | undefined;
    if (useUi.getState().editMode) {
      // Centres of the layout's items on screen, in layout order (running apps
      // shown after the layout are not part of it).
      const ids = useLayout.getState().items.map((i) => i.instanceId);
      const nodes = new Map<string, number>();
      el.current?.querySelectorAll<HTMLElement>("[data-item-id]").forEach((n) => {
        const r = n.getBoundingClientRect();
        nodes.set(n.dataset.itemId!, r.left + r.width / 2);
      });
      insertAt = insertIndexAt(clientX, ids.map((id) => nodes.get(id)));
    }
    useUi.getState().set({ menu: { x: clientX, insertAt }, tip: null, popover: null, settingsOpen: false });
  };

  return (
    <div
      ref={(node) => {
        el.current = node;
        setDropRef(node);
        if (typeof ref === "function") ref(node);
        else if (ref) ref.current = node;
      }}
      className={`${s.dock} ${bar.full ? s.full : ""} ${top ? s.top : ""} ${isOver ? s.dropTarget : ""}`}
      data-shape-radius={bar.radius}
      style={{ height: bar.height, borderRadius: bar.radius, ...(top ? { top: bar.bottom } : { bottom: bar.bottom }) }}
      role="toolbar"
      aria-label={editMode ? "Dock, editing" : "Dock"}
      aria-orientation="horizontal"
      data-dock-toolbar=""
      onKeyDown={onKeyDown}
      onContextMenu={onContextMenu}
      onPointerMove={onPointerMove}
      onPointerLeave={release}
    >
      <GlassLayer radius={bar.radius} />
      {/* Small = the normal row zoomed: widgets keep their proportions. */}
      <div
        ref={row}
        className={s.row}
        data-fade={fade || undefined}
        // Magnified icons rise above the bar: the row must not clip them.
        data-magnify={max > 1 && fits ? "" : undefined}
        style={{ height: dockHeight, zoom: bar.scale }}
      >
        <SortableContext items={ids} strategy={horizontalListSortingStrategy}>
          <AnimatePresence initial={false}>
            {bar0.map((item) =>
              isAppsMarker(item) ? (
                <AppsCluster
                  key={item.instanceId}
                  marker={item}
                  pinned={pinned}
                  open={shown}
                  running={running}
                  editMode={editMode}
                  wiggle={wiggle}
                  sorting={sorting}
                  centers={max > 1 ? base.centers : undefined}
                  runningStart={max > 1 ? base.runningStart : undefined}
                />
              ) : (
                <DockItemView
                  key={item.instanceId}
                  item={item}
                  running={isRunning(item, running)}
                  editMode={editMode}
                  wiggle={wiggle}
                  sorting={sorting}
                  center={max > 1 ? base.centers.get(item.instanceId) : undefined}
                />
              ),
            )}
          </AnimatePresence>
        </SortableContext>
        <AnimatePresence initial={false}>
          {editMode && !galleryOpen && (
            <motion.div
              key="add"
              className={s.addSlot}
              initial={{ width: 0, opacity: 0 }}
              animate={{ width: 52, opacity: 1 }}
              exit={{ width: 0, opacity: 0 }}
              transition={m.spring}
            >
              <button className={s.add} onClick={openGallery} aria-label="Add widgets" data-dock-key="add" tabIndex={-1}>
                <svg viewBox="0 0 24 24" width="18" height="18" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round">
                  <path d="M12 5v14M5 12h14" />
                </svg>
              </button>
            </motion.div>
          )}
        </AnimatePresence>
        {items.length === 0 && !editMode && (
          <button className={s.empty} onClick={openGallery} data-dock-key="empty" tabIndex={-1}>
            Add Widgets…
          </button>
        )}
      </div>
    </div>
  );
});
