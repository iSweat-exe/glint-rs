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
import { devDesktop, setCaptureFps } from "./glass/source";
import { aiUsage, apps, isTauri, listen, media, shell } from "./lib/tauri";
import { useBarMetrics } from "./lib/useBarMetrics";
import { useShapeSync } from "./lib/useShapeSync";
import { usePopupLayer } from "./components/ui/popupLayer";
import { magnifyLift, magnifyMax, useMagnifyZone } from "./lib/magnify";
import { startUpdateChecks } from "./lib/updates";
import { useLayout } from "./store/layout";
import { dockStyleOf, glassFpsOf, inAppsBlock, isAppsMarker } from "./store/layoutModel";
import { startSounds } from "./lib/sounds";
import { dockStyles } from "./styles/tokens";
import { useUi } from "./store/ui";
import { getWidget } from "./widgets/registry";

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
  const followScreen = useLayout((l) => l.settings.followScreen);
  const weatherLocation = useLayout((l) => l.settings.weatherLocation);
  const claudeLive = useLayout((l) => !!l.settings.claudeLive);
  const mediaSources = useLayout((l) => (l.settings.mediaSources ?? []).join("|"));
  const glassFps = useLayout((l) => glassFpsOf(l.settings));
  const editMode = useUi((u) => u.editMode);
  const galleryOpen = useUi((u) => u.galleryOpen);
  const popoverOpen = useUi((u) => !!u.popover || !!u.menu || u.settingsOpen);
  const typing = useUi((u) => u.typing);
  const interactive = editMode || galleryOpen || popoverOpen || typing;

  // Theme: follow the OS unless forced (by the setting, or by a fixed dock style).
  useEffect(() => {
    const root = document.documentElement;
    const look = dockStyles[dockStyle];
    const forced = look.theme ?? (theme === "system" ? null : theme);
    if (forced) root.dataset.theme = forced;
    else delete root.dataset.theme;
    root.dataset.material = look.material;
    root.dataset.dockStyle = dockStyle;
  }, [theme, dockStyle]);

  useEffect(() => {
    document.documentElement.dataset.accent = accent;
  }, [accent]);

  useEffect(() => startSounds(), []);

  // Liquid Glass backdrop refresh rate (the capture follows it without restarting).
  useEffect(() => setCaptureFps(glassFps), [glassFps]);

  // First run: pin what is installed.
  useEffect(() => {
    if (!hydrated || seeded) return;
    const pins = isTauri ? apps.defaultPins().catch(() => []) : Promise.resolve(BROWSER_PINS);
    void pins.then((p) => useLayout.getState().seed(p));
  }, [hydrated, seeded]);

  useEffect(() => {
    if (hydrated) void shell.setHideTaskbar(hideTaskbar);
  }, [hydrated, hideTaskbar]);

  useEffect(() => {
    if (hydrated) void shell.setFollow(followScreen);
  }, [hydrated, followScreen]);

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
      else if (focusedOnce) {
        useUi.getState().exitEdit();
        useUi.getState().set({ popover: null, menu: null, settingsOpen: false, typing: false });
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

  // Escape leaves edit mode (and closes the gallery).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      const ui = useUi.getState();
      if (ui.menu || ui.popover || ui.settingsOpen) ui.set({ menu: null, popover: null, settingsOpen: false });
      else ui.exitEdit();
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

/** Browser dev only: paints the fake desktop the glass refracts. */
function BrowserDesktop() {
  const host = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const mount = () => {
      const c = devDesktop();
      c.className = "stage-desktop";
      host.current?.replaceChildren(c);
    };
    mount();
    window.addEventListener("resize", mount);
    return () => window.removeEventListener("resize", mount);
  }, []);
  return <div ref={host} aria-hidden />;
}

export default function App() {
  useAppEffects();
  const galleryOpen = useUi((u) => u.galleryOpen);
  const galleryClosing = useUi((u) => u.galleryClosing);
  const popoverOpen = useUi((u) => !!u.popover);
  const menuOpen = useUi((u) => !!u.menu);
  const settingsOpen = useUi((u) => u.settingsOpen);
  const edge = useLayout((l) => l.settings.position ?? "bottom");
  const [dockEl, setDockEl] = useState<HTMLDivElement | null>(null);
  const [galleryEl, setGalleryEl] = useState<HTMLDivElement | null>(null);
  const [popoverEl, setPopoverEl] = useState<HTMLDivElement | null>(null);
  const [tipEl, setTipEl] = useState<HTMLDivElement | null>(null);
  const [menuEl, setMenuEl] = useState<HTMLDivElement | null>(null);
  const [settingsEl, setSettingsEl] = useState<HTMLDivElement | null>(null);
  const [zoneEl, setZoneEl] = useState<HTMLDivElement | null>(null);
  /** An open pop-up menu (settings, panels): part of the window region while open. */
  const popupEl = usePopupLayer((p) => p.el);
  const zone = useMagnifyZone((z) => z.zone);
  const lift = useLayout((l) => magnifyLift(magnifyMax(l.settings)));
  const [sorting, setSorting] = useState(false);
  const [newDrag, setNewDrag] = useState<string | null>(null);

  const bar = useBarMetrics();
  // The dock must stay first: Rust uses it for hiding and the glass capture.
  // Magnification adds the height icons rise by to the strip, and while it runs
  // a zone covering their reach replaces per-frame region updates.
  useShapeSync(
    [dockEl, galleryOpen ? galleryEl : null, popoverOpen ? popoverEl : null, tipEl, menuOpen ? menuEl : null, settingsOpen ? settingsEl : null, zone ? zoneEl : null, popupEl],
    galleryOpen || galleryClosing || popoverOpen || menuOpen || settingsOpen || !!popupEl,
    bar.reserve + TIP_ROOM + Math.ceil(lift * bar.scale),
    edge,
    !!zone && !!zoneEl,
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
      <div className={isTauri ? "stage" : "stage stage-browser"}>
        {!isTauri && <BrowserDesktop />}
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
        <DockPopover ref={setPopoverEl} />
        <DockTip ref={setTipEl} />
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
