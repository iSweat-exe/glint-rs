import {
  closestCenter,
  DndContext,
  DragOverlay,
  PointerSensor,
  pointerWithin,
  useSensor,
  useSensors,
  type CollisionDetection,
  type DragEndEvent,
  type DragStartEvent,
} from "@dnd-kit/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, MotionConfig } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Dock, DOCK_DROP_ID } from "./components/dock/Dock";
import { DockPopover } from "./components/dock/DockPopover";
import { DockTip, TIP_ROOM } from "./components/dock/DockTip";
import { DockMenu } from "./components/dock/DockMenu";
import { SettingsPanel } from "./components/gallery/SettingsPanel";
import { Gallery } from "./components/gallery/Gallery";
import { NEW_PREFIX, WidgetPreview } from "./components/gallery/WidgetCard";
import { refreshSource } from "./data/store";
import { setWeatherLocation } from "./data/weather";
import { aiUsage, apps, isTauri, listen, media, shell } from "./lib/tauri";
import { useBarMetrics } from "./lib/useBarMetrics";
import { useShapeSync } from "./lib/useShapeSync";
import { usePopupLayer } from "./components/ui/popupLayer";
import { Welcome } from "./components/dock/Welcome";
import { Launcher, useLauncherHotkey } from "./components/dock/Launcher";
import { WhatsNew } from "./components/dock/WhatsNew";
import { WindowPreview } from "./components/dock/WindowPreview";
import { DesktopBackdrop } from "./components/dock/DesktopBackdrop";
import { useLiquid } from "./components/dock/GlassLayer";
import { startAttention } from "./store/attention";
import { magnifyLift, useMagnifyMax, useMagnifyZone } from "./lib/magnify";
import { startUpdateChecks } from "./lib/updates";
import { useLayout } from "./store/layout";
import { dockStyleOf, inAppsBlock, isAppsMarker, claudeLiveAllowed } from "./store/layoutModel";
import { fadeOnSystemThemeChange, fadeTheme } from "./lib/themeFade";
import { applyAccent, useWallpaperAccent } from "./lib/wallpaperAccent";
import { dockStyles } from "./styles/tokens";
import { useUi } from "./store/ui";
import { getWidget } from "./widgets/registry";
import { logged } from "./lib/log";
import { glassTuningOf } from "./glass/settings";
import { useLocale } from "./i18n";
import { applyLanguage } from "./i18n/system";
import { useInputModality } from "./lib/a11y";
import { releaseDockFocus, useDockFocusHotkey } from "./lib/dockFocus";

/** Pins used when running in a plain browser (no shell to ask). */
const BROWSER_PINS = [
  { name: "Start", path: "shell:start" },
  { name: "File Explorer", path: "C:\\Windows\\explorer.exe" },
  { name: "Visual Studio Code", path: "C:\\Code.exe" },
  { name: "Terminal", path: "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", match: ["windowsterminal.exe"] },
];

function useAppEffects() {
  const hydrated = useLayout((l) => l.hydrated);
  const seeded = useLayout((l) => l.seeded);
  const theme = useLayout((l) => l.settings.theme);
  const dockStyle = useLayout((l) => dockStyleOf(l.settings));
  const accent = useLayout((l) => l.settings.accent ?? "blue");
  const hideTaskbar = useLayout((l) => l.settings.hideNativeTaskbar);
  const reserveSpace = useLayout((l) => !!l.settings.reserveSpace);
  const followScreen = useLayout((l) => l.settings.followScreen);
  const weatherLocation = useLayout((l) => l.settings.weatherLocation);
  const claudeLive = useLayout((l) => claudeLiveAllowed(l.settings));
  const mediaSources = useLayout((l) => (l.settings.mediaSources ?? []).join("|"));
  const editMode = useUi((u) => u.editMode);
  const galleryOpen = useUi((u) => u.galleryOpen);
  const popoverOpen = useUi((u) => !!u.popover || !!u.menu || u.settingsOpen);
  const typing = useUi((u) => u.typing);
  const launcherOpen = useUi((u) => u.launcherOpen);
  const dockFocus = useUi((u) => u.dockFocus);
  const interactive = editMode || galleryOpen || popoverOpen || typing || launcherOpen || dockFocus;
  const language = useLayout((l) => l.settings.language ?? "system");

  // Interface language: the one picked in Settings, else Windows'.
  useEffect(() => {
    void applyLanguage(language);
  }, [language]);

  // Theme: follow the OS unless forced (by the setting, or by a fixed dock style).
  // Any switch after the first paint cross-fades instead of snapping.
  const themeSet = useRef(false);
  useEffect(() => {
    const root = document.documentElement;
    const look = dockStyles[dockStyle];
    const forced = look.theme ?? (theme === "system" ? null : theme);
    if (themeSet.current) fadeTheme();
    themeSet.current = true;
    if (forced) root.dataset.theme = forced;
    else delete root.dataset.theme;
    root.dataset.material = look.material;
    root.dataset.dockStyle = dockStyle;
  }, [theme, dockStyle]);

  // Clear Glass tint (Clear … Tinted), read by the clear style's tokens.
  const glassTint = useLayout((l) => glassTuningOf(l.settings).tint);
  useEffect(() => {
    document.documentElement.style.setProperty("--glass-tint", String(glassTint));
  }, [glassTint]);

  // Accent: the picked one, or the wallpaper's colour when that option is on.
  // Applied once the saved settings are in, so launch never fades from blue.
  const fromWallpaper = useLayout((l) => !!l.settings.accentFromWallpaper);
  const wallpaperAccent = useWallpaperAccent(fromWallpaper);
  useEffect(() => {
    if (hydrated) applyAccent(accent, wallpaperAccent);
  }, [hydrated, accent, wallpaperAccent]);

  useEffect(() => fadeOnSystemThemeChange(), []);

  useEffect(() => startAttention(), []);
  useLauncherHotkey();
  useDockFocusHotkey();
  useInputModality();

  // First run: pin what is installed.
  useEffect(() => {
    if (!hydrated || seeded) return;
    const pins = isTauri ? apps.defaultPins().catch(logged("default pins", [])) : Promise.resolve(BROWSER_PINS);
    void pins.then((p) => useLayout.getState().seed(p));
  }, [hydrated, seeded]);

  useEffect(() => {
    if (hydrated) void shell.setHideTaskbar(hideTaskbar);
  }, [hydrated, hideTaskbar]);

  useEffect(() => {
    if (hydrated) void shell.setFollow(followScreen);
  }, [hydrated, followScreen]);

  useEffect(() => {
    if (hydrated) void shell.setReserve(reserveSpace);
  }, [hydrated, reserveSpace]);

  // Opt-in live Claude plan usage: tell Rust, then read again right away.
  useEffect(() => {
    if (!hydrated) return;
    void aiUsage.setLive(claudeLive).then(() => refreshSource("ai-usage"));
  }, [hydrated, claudeLive]);

  // Now Playing locked to some apps (or not): tell the shell, then re-read.
  useEffect(() => {
    if (!hydrated) return;
    void media.setSources(mediaSources ? mediaSources.split("|") : []).then(() => refreshSource("media"));
  }, [hydrated, mediaSources]);

  // Weather widgets share one location; changing it refetches right away.
  const locKey = weatherLocation ? `${weatherLocation.lat},${weatherLocation.lon}` : "";
  useEffect(() => {
    if (!hydrated) return;
    setWeatherLocation(weatherLocation);
    refreshSource("weather", true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hydrated, locKey]);

  // Edit mode / gallery need keyboard focus; otherwise the dock never steals it.
  useEffect(() => {
    if (!interactive || !isTauri) {
      void shell.setInteractive(interactive);
      return;
    }
    let focusedOnce = false;
    let live = true;
    const win = getCurrentWindow();
    // Listen before asking for focus: the focus event can arrive before an
    // async listener is in place, and a missed one left edit mode stuck
    // until the dock was clicked again.
    const off = win.onFocusChanged(({ payload: focused }) => {
      if (focused) focusedOnce = true;
      // Click anywhere outside the dock, gallery or popover: close them.
      // Not for our own Open / Save dialog, which takes focus while it is up.
      else if (focusedOnce && useUi.getState().nativeDialog === 0) {
        useUi.getState().exitEdit();
        useUi.getState().set({ popover: null, menu: null, settingsOpen: false, typing: false, launcherOpen: false, dockFocus: false });
      }
    });
    void (async () => {
      await off.catch(() => {});
      if (!live) return;
      await shell.setInteractive(true);
      await win.setFocus().catch(() => {});
      if (live && (document.hasFocus() || (await win.isFocused().catch(() => false)))) focusedOnce = true;
    })();
    return () => {
      live = false;
      void off.then((f) => f());
    };
  }, [interactive]);

  // Escape closes the innermost thing: launcher, then a menu or panel (focus
  // goes back to the dock item that opened it), then edit mode and the
  // gallery, and last keyboard focus on the dock itself.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      const ui = useUi.getState();
      if (ui.launcherOpen) ui.set({ launcherOpen: false });
      else if (ui.menu || ui.popover || ui.settingsOpen) ui.set({ menu: null, popover: null, settingsOpen: false });
      else if (ui.editMode || ui.galleryOpen) ui.exitEdit();
      else releaseDockFocus();
    };
    const noMenu = (e: MouseEvent) => e.preventDefault();
    window.addEventListener("keydown", onKey);
    window.addEventListener("contextmenu", noMenu);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("contextmenu", noMenu);
    };
  }, []);

  useEffect(() => startUpdateChecks(), []);

  // Display changes re-measure. (Hiding under windows is handled by the Dock.)
  useEffect(() => {
    const off = listen<null>("shell://display-changed", () => window.dispatchEvent(new Event("resize")));
    return () => void off.then((f) => f());
  }, []);
}

/** Longest the first paint waits for the saved layout and the fonts. */
const FIRST_PAINT_TIMEOUT = 1500;

/**
 * True once the page is in its final state: the saved layout is loaded (not
 * the default one) and the fonts are in (no fallback-font reflow). The window
 * is shown on the first shape, which waits for this, so the dock appears once,
 * complete. A timeout keeps a slow disk or a missing font from holding it back.
 */
function useFirstPaintReady(hydrated: boolean) {
  const [fonts, setFonts] = useState(false);
  const [timedOut, setTimedOut] = useState(false);
  useEffect(() => {
    let live = true;
    void document.fonts?.ready.then(() => live && setFonts(true));
    const t = setTimeout(() => setTimedOut(true), FIRST_PAINT_TIMEOUT);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, []);
  const ready = timedOut || (hydrated && fonts);
  useEffect(() => {
    if (ready) performance.mark("glint:ready");
  }, [ready]);
  return ready;
}

export default function App() {
  useAppEffects();
  const locale = useLocale();
  const hydrated = useLayout((l) => l.hydrated);
  const onboarded = useLayout((l) => !!l.settings.onboarded);
  const galleryOpen = useUi((u) => u.galleryOpen);
  const galleryClosing = useUi((u) => u.galleryClosing);
  const popoverOpen = useUi((u) => !!u.popover);
  const menuOpen = useUi((u) => !!u.menu);
  const settingsOpen = useUi((u) => u.settingsOpen);
  const edge = useLayout((l) => l.settings.position ?? "bottom");
  const [dockEl, setDockEl] = useState<HTMLDivElement | null>(null);
  const [galleryEl, setGalleryEl] = useState<HTMLDivElement | null>(null);
  /** Mounted popovers: the open one, plus one still playing its close. */
  const [popoverEls, setPopoverEls] = useState<HTMLElement[]>([]);
  const [tipEl, setTipEl] = useState<HTMLDivElement | null>(null);
  const [menuEl, setMenuEl] = useState<HTMLDivElement | null>(null);
  const [settingsEl, setSettingsEl] = useState<HTMLDivElement | null>(null);
  const [zoneEl, setZoneEl] = useState<HTMLDivElement | null>(null);
  const [launcherEl, setLauncherEl] = useState<HTMLDivElement | null>(null);
  /** Mounted window-preview panels: the shown one, plus one fading out after a switch. */
  const [previewEls, setPreviewEls] = useState<HTMLElement[]>([]);
  const [whatsNewEl, setWhatsNewEl] = useState<HTMLDivElement | null>(null);
  const ready = useFirstPaintReady(hydrated);
  const liquid = useLiquid();
  /** An open pop-up menu (settings, panels): part of the window region while open. */
  const popupEl = usePopupLayer((p) => p.el);
  const zone = useMagnifyZone((z) => z.zone);
  const lift = magnifyLift(useMagnifyMax());
  const [sorting, setSorting] = useState(false);
  const [newDrag, setNewDrag] = useState<string | null>(null);

  const bar = useBarMetrics();
  // The dock must stay first: Rust uses it for auto-hide.
  // While the dock magnifies, a zone covering the icons' reach replaces
  // per-frame region updates. Surfaces stay in the region for as long as
  // they are mounted, so their close animations play instead of being cut
  // off by the region the moment they start (their refs clear on unmount).
  const surfaces = [galleryEl, popoverEls[0] ?? null, popoverEls[1] ?? null, menuEl, settingsEl, launcherEl, previewEls[0] ?? null, previewEls[1] ?? null, whatsNewEl];
  useShapeSync(
    [dockEl, ...surfaces, tipEl, zone ? zoneEl : null, popupEl],
    galleryOpen || galleryClosing || popoverOpen || menuOpen || settingsOpen || !!popupEl || surfaces.some(Boolean),
    edge,
    !!zone && !!zoneEl,
    ready,
  );

  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 6 } }));

  // Apps sort among themselves inside the Apps block; everything else (the
  // block included) sorts on the bar. Each only looks at its own neighbours.
  const collision: CollisionDetection = (args) => {
    const id = String(args.active.id);
    if (id.startsWith(NEW_PREFIX)) return pointerWithin(args);
    const items = useLayout.getState().items;
    const inside = (x: string) => {
      const it = items.find((i) => i.instanceId === x);
      return !!it && inAppsBlock(it);
    };
    const mine = inside(id);
    return closestCenter({ ...args, droppableContainers: args.droppableContainers.filter((c) => c.id !== DOCK_DROP_ID && inside(String(c.id)) === mine) });
  };

  const onDragStart = ({ active }: DragStartEvent) => {
    const id = String(active.id);
    useUi.getState().set({ dragging: true });
    if (id.startsWith(NEW_PREFIX)) setNewDrag(id.slice(NEW_PREFIX.length));
    else setSorting(true);
  };

  const onDragEnd = ({ active, over }: DragEndEvent) => {
    const id = String(active.id);
    const layout = useLayout.getState();
    if (id.startsWith(NEW_PREFIX)) {
      if (over) {
        // Dropped on an app: the new widget goes where the Apps block is.
        const hit = layout.items.find((i) => i.instanceId === over.id);
        const target = hit && inAppsBlock(hit) ? layout.items.find(isAppsMarker) : hit;
        const idx = target ? layout.items.indexOf(target) : -1;
        layout.addWidget(id.slice(NEW_PREFIX.length), over.id === DOCK_DROP_ID || idx < 0 ? undefined : idx);
      }
    } else if (over && over.id !== active.id && over.id !== DOCK_DROP_ID) {
      const target = layout.items.find((i) => i.instanceId === over.id);
      const dragged = layout.items.find((i) => i.instanceId === id);
      const t = active.rect.current.translated;
      const cx = t ? t.left + t.width / 2 : -1;
      // An app dropped onto the middle of a folder goes inside it.
      const intoFolder =
        target?.kind === "folder" && dragged?.kind === "app" && cx > over.rect.left + over.rect.width * 0.2 && cx < over.rect.right - over.rect.width * 0.2;
      if (intoFolder) layout.intoFolder(id, target.instanceId);
      else layout.move(id, String(over.id));
    }
    setNewDrag(null);
    // Let dnd-kit settle its transforms before Motion animates widths again.
    requestAnimationFrame(() => {
      setSorting(false);
      setTimeout(() => useUi.getState().set({ dragging: false }), 0);
    });
  };

  const dragged = newDrag ? getWidget(newDrag) : undefined;

  return (
    // Reduce Motion (OS setting): Motion drops movement and keeps fades, as the HIG asks.
    <MotionConfig reducedMotion="user">
    <DndContext
      sensors={sensors}
      collisionDetection={collision}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
      onDragCancel={() => onDragEnd({ active: { id: "" }, over: null } as unknown as DragEndEvent)}
    >
      {/* Keyed by language: a switch redraws every text at once, nothing keeps the old one. */}
      <div key={locale} className={isTauri ? "stage" : "stage stage-browser"}>
        {liquid && isTauri && <DesktopBackdrop />}
        <AnimatePresence onExitComplete={() => useUi.getState().set({ galleryClosing: false })}>
          {galleryOpen && <Gallery key="gallery" ref={setGalleryEl} />}
        </AnimatePresence>
        {zone !== null && (
          <div
            ref={setZoneEl}
            aria-hidden
            data-shape-radius={0}
            style={{
              position: "absolute",
              left: 0,
              right: 0,
              marginInline: "auto",
              width: Math.min(zone, window.innerWidth),
              height: bar.height + Math.ceil(lift * bar.scale) + TIP_ROOM,
              pointerEvents: "none",
              ...(edge === "top" ? { top: bar.bottom } : { bottom: bar.bottom }),
            }}
          />
        )}
        <Dock ref={setDockEl} sorting={sorting} />
        <DockPopover onElements={setPopoverEls} />
        {hydrated && !onboarded && !galleryOpen && !settingsOpen && !popoverOpen && <Welcome />}
        <DockTip ref={setTipEl} />
        <WindowPreview onElements={setPreviewEls} />
        <WhatsNew ref={setWhatsNewEl} />
        <Launcher ref={setLauncherEl} />
        <AnimatePresence>
          {menuOpen && <DockMenu key="menu" ref={setMenuEl} />}
          {settingsOpen && <SettingsPanel key="settings" ref={setSettingsEl} />}
        </AnimatePresence>
      </div>
      <DragOverlay dropAnimation={null}>{dragged ? <WidgetPreview widget={dragged} /> : null}</DragOverlay>
    </DndContext>
    </MotionConfig>
  );
}
