import { AnimatePresence, motion } from "motion/react";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { magnifyLift, useMagnifyMax, useMagnifyZone } from "../../lib/magnify";
import { windows, type AppWindow } from "../../lib/tauri";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import type { AppRef } from "../../store/layoutModel";
import { useUi } from "../../store/ui";
import { motion as m, radii } from "../../styles/tokens";
import { AppImage } from "./AppIcon";
import { GlassLayer } from "./GlassLayer";
import s from "./WindowPreview.module.css";
import { logged } from "../../lib/log";
import { fmt, messages } from "../../i18n";

/** Rest on a running app this long before its previews open. */
const DWELL_MS = 520;
/** Time to cross the gap between the icon and the panel before it closes. */
const GRACE_MS = 300;
const EDGE_GAP = 12;
const THUMB_H = 104;
const THUMB_MIN_W = 112;
const THUMB_MAX_W = 196;
const MAX_WINDOWS = 6;
/** Padding of a window column (matches `.win` in the CSS). */
const WIN_PAD = 6;

interface Target {
  anchorId: string;
  app: AppRef;
  label: string;
  wins: AppWindow[];
}

const thumbWidth = (w: AppWindow) =>
  Math.round(Math.min(THUMB_MAX_W, Math.max(THUMB_MIN_W, w.height > 0 ? (THUMB_H * w.width) / w.height : THUMB_MAX_W)));

/**
 * Live previews of a running app's windows, opened by resting the pointer on
 * its icon (like the Windows taskbar). The panel is laid out here; DWM draws
 * each window's live thumbnail into its slot once the panel has finished
 * growing (thumbnails can't follow a CSS animation, so they wait for it).
 *
 * `onElements`: every panel currently mounted. Sliding to another app swaps
 * panels, and for a moment both exist (the old one fading out): each must
 * stay in the window region on its own, or the old one unmounting would take
 * the new one out with it.
 */
export function WindowPreview({ onElements }: { onElements: (els: HTMLElement[]) => void }) {
  const tip = useUi((u) => u.tip);
  const blocked = useUi((u) => u.editMode || u.galleryOpen || !!u.popover || !!u.menu || u.settingsOpen || u.dragging || u.launcherOpen);
  const [target, setTarget] = useState<Target | null>(null);
  const inside = useRef(false);
  const targetRef = useRef(target);
  targetRef.current = target;
  const nodes = useRef(new Set<HTMLElement>());
  const report = useRef(onElements);
  report.current = onElements;
  const track = useCallback((n: HTMLElement, on: boolean) => {
    if (on) nodes.current.add(n);
    else nodes.current.delete(n);
    report.current([...nodes.current]);
  }, []);

  // Open after a rest on a running app; switch at once while already open
  // (sliding along the dock); close shortly after the pointer leaves both
  // the icon and the panel.
  useEffect(() => {
    if (blocked) {
      setTarget(null);
      return;
    }
    const app = tip?.app;
    if (tip && app) {
      if (targetRef.current?.anchorId === tip.anchorId) return;
      const anchorId = tip.anchorId;
      const label = tip.label;
      const t = setTimeout(
        () => {
          void windows
            .of(app)
            .catch(logged("app windows", [] as AppWindow[]))
            .then((wins) => {
              if (useUi.getState().tip?.anchorId !== anchorId) return;
              setTarget(wins.length ? { anchorId, app, label, wins: wins.slice(0, MAX_WINDOWS) } : null);
            });
        },
        targetRef.current ? 0 : DWELL_MS,
      );
      return () => clearTimeout(t);
    }
    if (!targetRef.current) return;
    const t = setTimeout(() => !inside.current && setTarget(null), GRACE_MS);
    return () => clearTimeout(t);
  }, [tip, blocked]);

  useEffect(() => {
    useUi.getState().set({ previewFor: target?.anchorId ?? null });
    if (!target) void windows.hidePreviews();
  }, [target]);
  useEffect(() => () => void windows.hidePreviews(), []);

  const leave = () => {
    inside.current = false;
    setTimeout(() => {
      if (!inside.current && useUi.getState().tip?.anchorId !== targetRef.current?.anchorId) setTarget(null);
    }, GRACE_MS);
  };

  return (
    <AnimatePresence>
      {target && (
        <Panel
          key={target.anchorId}
          track={track}
          target={target}
          onEnter={() => (inside.current = true)}
          onLeave={leave}
          onDone={() => setTarget(null)}
          onClosed={(hwnd) => setTarget((t) => (t && t.wins.length > 1 ? { ...t, wins: t.wins.filter((w) => w.hwnd !== hwnd) } : null))}
        />
      )}
    </AnimatePresence>
  );
}

function Panel({
  target,
  track,
  onEnter,
  onLeave,
  onDone,
  onClosed,
}: {
  target: Target;
  track: (n: HTMLElement, on: boolean) => void;
  onEnter: () => void;
  onLeave: () => void;
  onDone: () => void;
  onClosed: (hwnd: number) => void;
}) {
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const box = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<{ left: number; originX: number } | null>(null);
  const settled = useRef(false);

  useLayoutEffect(() => {
    if (!box.current) return;
    const anchor = document.querySelector<HTMLElement>(`[data-anchor="${CSS.escape(target.anchorId)}"]`);
    const b = anchor?.getBoundingClientRect();
    const w = box.current.offsetWidth;
    const center = b ? b.left + b.width / 2 : window.innerWidth / 2;
    const left = Math.round(Math.max(EDGE_GAP, Math.min(window.innerWidth - w - EDGE_GAP, center - w / 2)));
    const originX = Math.round(Math.max(0, Math.min(w, center - left)));
    setPlace((p) => (p && p.left === left && p.originX === originX ? p : { left, originX }));
  });

  /** Hands DWM the slots, measured on screen (the panel is at rest by now). */
  const placeThumbs = () => {
    const el = box.current;
    if (!el) return;
    const slots = [...el.querySelectorAll<HTMLElement>("[data-hwnd]")].map((n) => {
      const r = n.getBoundingClientRect();
      return { hwnd: Number(n.dataset.hwnd), x: r.left, y: r.top, w: r.width, h: r.height };
    });
    void windows.showPreviews(slots, window.devicePixelRatio || 1);
  };
  // The panel moved or resized after it settled (a window closed, it was
  // re-anchored): DWM thumbnails don't follow the page, so re-place them.
  const placeRef = useRef(placeThumbs);
  placeRef.current = placeThumbs;
  useEffect(() => {
    if (settled.current) requestAnimationFrame(() => placeRef.current());
  }, [target.wins.length, place]);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const ro = new ResizeObserver(() => settled.current && requestAnimationFrame(() => placeRef.current()));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // Stable: an inline ref would detach and re-attach on every render, and
  // each time the window region would briefly drop the panel.
  const setRef = useCallback(
    (n: HTMLDivElement | null) => {
      const prev = box.current;
      box.current = n;
      if (n) track(n, true);
      else if (prev) track(prev, false);
    },
    [track],
  );

  // Above the magnified icon, like the name bubble (DockTip). Once lifted it
  // stays lifted while open: going into the panel shrinks the icons back, and
  // the panel must not drop away from under the cursor.
  const magnifying = useMagnifyZone((z) => z.zone !== null);
  const lift = Math.ceil(magnifyLift(useMagnifyMax()) * bar.scale);
  const [lifted, setLifted] = useState(magnifying);
  useEffect(() => {
    if (magnifying) setLifted(true);
  }, [magnifying]);
  const offset = bar.bottom + bar.height + 8 + (lifted ? lift : 0);
  const nudge = top ? -8 : 8;

  return (
    <motion.div
      ref={setRef}
      className={s.panel}
      data-shape-radius={radii.card}
      data-shape-live
      style={{
        left: place?.left ?? -9999,
        ...(top ? { top: offset } : { bottom: offset }),
        transformOrigin: `${place ? `${place.originX}px` : "50%"} ${top ? "0%" : "100%"}`,
      }}
      initial={{ opacity: 0, scale: 0.6, y: nudge }}
      animate={{ opacity: 1, scale: 1, y: 0, transition: { ...m.springPanel, opacity: { duration: m.duration.fast } } }}
      exit={{ opacity: 0, scale: 0.85, y: nudge, transition: { duration: m.duration.fast, ease: m.ease } }}
      onAnimationStart={() => {
        // Leaving: thumbnails can't fade with the panel, take them off first.
        if (settled.current) void windows.hidePreviews();
        settled.current = false;
      }}
      onAnimationComplete={(def) => {
        if (typeof def === "object" && def !== null && "scale" in def && (def as { scale?: number }).scale === 1) {
          settled.current = true;
          placeThumbs();
        }
      }}
      onPointerEnter={onEnter}
      onPointerLeave={onLeave}
      role="list"
      aria-label={fmt(messages().dock.windowsOf, { name: target.label })}
    >
      <GlassLayer radius={radii.card} />
      <div className={s.row}>
        {target.wins.map((w) => (
          // The column is as wide as its thumbnail: a long title ellipsizes
          // instead of stretching the panel.
          <div key={w.hwnd} className={s.win} role="listitem" style={{ width: thumbWidth(w) + 2 * WIN_PAD }}>
            <div className={s.head}>
              <AppImage path={target.app.path} name={target.app.name} className={s.appIcon} />
              <span className={s.title} title={w.title}>
                {w.title}
              </span>
              <button
                className={s.close}
                aria-label={fmt(messages().dock.closeWindow, { title: w.title })}
                onClick={(e) => {
                  e.stopPropagation();
                  void windows.close(w.hwnd).then(() => onClosed(w.hwnd));
                }}
              >
                <svg viewBox="0 0 10 10" width="8" height="8" aria-hidden>
                  <path d="M2 2l6 6M8 2 2 8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
                </svg>
              </button>
            </div>
            <button
              className={s.thumb}
              data-hwnd={w.hwnd}
              style={{ width: thumbWidth(w), height: THUMB_H }}
              aria-label={fmt(messages().dock.showWindow, { title: w.title })}
              onClick={() => {
                onDone();
                useUi.getState().set({ tip: null });
                void windows.focus(w.hwnd).catch(() => {});
              }}
            >
              {/* Under the live thumbnail; shows when DWM has none (some minimized windows). */}
              <AppImage path={target.app.path} name={target.app.name} className={s.fallback} />
            </button>
          </div>
        ))}
      </div>
    </motion.div>
  );
}
