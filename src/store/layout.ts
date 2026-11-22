import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import { getWidget } from "../widgets/registry";
import type { SizeKey } from "../widgets/types";
import {
  addItem,
  applyPreset,
  APPS_WIDGET,
  defaultLayout,
  DOCK_PRESETS,
  ensureAppsMarker,
  isAppsMarker,
  LAYOUT_VERSION,
  makeApp,
  makeFolder,
  makeSeparator,
  makeWidget,
  migrateLayout,
  moveById,
  moveIntoFolder,
  removeItem,
  renameFolder,
  seedApps,
  takeFromFolder,
  updateWidget,
  type AppRef,
  type DockItem,
  type DockSettings,
  type LayoutData,
} from "./layoutModel";
import { layoutStorage } from "./storage";
import { messages } from "../i18n";

interface LayoutActions {
  addWidget: (widgetId: string, index?: number) => string | null;
  remove: (instanceId: string) => void;
  move: (activeId: string, overId: string) => void;
  cycleSize: (instanceId: string) => void;
  setSize: (instanceId: string, size: SizeKey) => void;
  seed: (pins: AppRef[]) => void;
  setSettings: (patch: Partial<DockSettings>) => void;
  addApp: (app: AppRef, index?: number) => void;
  addSeparator: (index?: number) => void;
  addFolder: (index?: number) => string;
  intoFolder: (appId: string, folderId: string) => void;
  takeFromFolder: (folderId: string, index: number) => void;
  renameFolder: (folderId: string, name: string) => void;
  setWidgetSettings: (instanceId: string, patch: Record<string, unknown>) => void;
  /** Rebuilds the dock from a default layout; returns the previous items (for Undo). */
  applyPreset: (presetId: string) => DockItem[] | null;
  /** Puts back items returned by `applyPreset`. */
  restoreItems: (items: DockItem[]) => void;
}

export type LayoutStore = LayoutData & LayoutActions & { hydrated: boolean };

export const useLayout = create<LayoutStore>()(
  persist(
    (set, get) => ({
      ...defaultLayout(),
      hydrated: false,

      addWidget(widgetId, index) {
        const w = getWidget(widgetId);
        if (!w?.implemented) return null;
        // One Apps block per dock: adding it again does nothing.
        if (widgetId === APPS_WIDGET && get().items.some(isAppsMarker)) return null;
        const item = makeWidget(widgetId, w.manifest.defaultSize);
        set({ items: addItem(get().items, item, index) });
        return item.instanceId;
      },
      remove(id) {
        const items = get().items;
        const at = items.findIndex((i) => i.instanceId === id);
        const it = items[at];
        // Removing a folder keeps its apps: they go back to the dock in its place.
        if (it?.kind === "folder") {
          set({ items: [...items.slice(0, at), ...it.apps.map(makeApp), ...items.slice(at + 1)] });
        } else {
          set({ items: removeItem(items, id) });
        }
      },
      move: (a, b) => set({ items: moveById(get().items, a, b) }),
      setSize: (id, size) => set({ items: updateWidget(get().items, id, { size }) }),
      cycleSize(id) {
        const item = get().items.find((i) => i.instanceId === id);
        if (item?.kind !== "widget") return;
        const sizes = Object.keys(getWidget(item.widgetId)?.manifest.sizes ?? {}) as SizeKey[];
        if (sizes.length < 2) return;
        const next = sizes[(sizes.indexOf(item.size) + 1) % sizes.length]!;
        set({ items: updateWidget(get().items, id, { size: next }) });
      },
      seed: (pins) => set(seedApps(get(), pins)),
      setSettings: (patch) => set({ settings: { ...get().settings, ...patch } }),
      // A pinned app shows inside the Apps block: bring the block back if it was removed.
      addApp: (app, index) => set({ items: ensureAppsMarker(addItem(get().items, makeApp(app), index)) }),
      addSeparator: (index) => set({ items: addItem(get().items, makeSeparator(), index) }),
      addFolder(index) {
        const f = makeFolder(messages().dock.folder);
        set({ items: ensureAppsMarker(addItem(get().items, f, index)) });
        return f.instanceId;
      },
      intoFolder: (a, f) => set({ items: moveIntoFolder(get().items, a, f) }),
      takeFromFolder: (f, i) => set({ items: takeFromFolder(get().items, f, i) }),
      renameFolder: (f, name) => set({ items: renameFolder(get().items, f, name) }),
      setWidgetSettings(id, patch) {
        const item = get().items.find((i) => i.instanceId === id);
        if (item?.kind !== "widget") return;
        set({ items: updateWidget(get().items, id, { settings: { ...item.settings, ...patch } }) });
      },
      applyPreset(presetId) {
        const preset = DOCK_PRESETS.find((p) => p.id === presetId);
        if (!preset) return null;
        const before = get().items;
        set({ items: applyPreset(before, preset, (id) => !!getWidget(id)?.implemented) });
        return before;
      },
      restoreItems: (items) => set({ items }),
    }),
    {
      name: "layout",
      version: LAYOUT_VERSION,
      storage: createJSONStorage(() => layoutStorage),
      partialize: (s): LayoutData => ({ items: s.items, seeded: s.seeded, settings: s.settings }),
      migrate: (persisted, version) => migrateLayout(persisted, version) as unknown as LayoutStore,
      merge: (persisted, current) => ({ ...current, ...migrateLayout(persisted, LAYOUT_VERSION) }),
    },
  ),
);

// Storage may be sync (browser) or async (Tauri file): handle both.
const markHydrated = () => useLayout.setState({ hydrated: true });
if (useLayout.persist.hasHydrated()) markHydrated();
else useLayout.persist.onFinishHydration(markHydrated);

export const widgetCount = (items: DockItem[]) => items.filter((i) => i.kind === "widget").length;
