/**
 * Pure layout model: types, operations and schema migrations.
 * No React, no Tauri — everything here is unit-tested.
 */
import type { WeatherLocation } from "../data/weather";
import type { GlassTuning } from "../glass/tuning";
import type { BarSize } from "../styles/tokens";
import type { SizeKey, WidgetSettings } from "../widgets/types";

export const LAYOUT_VERSION = 4;

/**
 * The "Apps" widget: Start, the pinned apps and folders, then every open app,
 * shown as one block wherever this widget sits. Pinned items stay in `items`
 * (their relative order is the order in the block); only the marker moves.
 */
export const APPS_WIDGET = "apps";

export const isAppsMarker = (i: DockItem): i is WidgetItem => i.kind === "widget" && i.widgetId === APPS_WIDGET;
/** Items drawn inside the Apps block rather than on the bar itself. */
export const inAppsBlock = (i: DockItem): i is AppItem | FolderItem => i.kind === "app" || i.kind === "folder";

export interface AppRef {
  name: string;
  path: string;
  args?: string;
  /** Extra exe names whose windows belong to this app. */
  match?: string[];
}

export interface AppItem {
  kind: "app";
  instanceId: string;
  app: AppRef;
}

export interface WidgetItem {
  kind: "widget";
  instanceId: string;
  widgetId: string;
  size: SizeKey;
  variant?: string;
  settings: WidgetSettings;
}

/** Thin vertical line between groups of items. */
export interface SeparatorItem {
  kind: "separator";
  instanceId: string;
}

/** Several apps behind one tile; opens a grid above the dock. */
export interface FolderItem {
  kind: "folder";
  instanceId: string;
  name: string;
  apps: AppRef[];
}

export type DockItem = AppItem | WidgetItem | SeparatorItem | FolderItem;

export type DockEdge = "bottom" | "top";
/** liquid: refractive Liquid Glass; solid: opaque Apple-style white (or graphite in dark mode). */
export type Material = "liquid" | "solid";
/** Look of the dock picked in Settings > Appearance (drives material and, for the fixed looks, the theme). */
export type DockStyle = "black" | "white" | "liquid" | "ios" | "midnight";
export type Accent = "blue" | "purple" | "pink" | "red" | "orange" | "yellow" | "green" | "graphite" | "indigo" | "teal";

export interface SoundSettings {
  enabled: boolean;
  /** 0..1 */
  volume: number;
  /** Popovers, menus, settings, gallery. */
  panels: boolean;
  /** Entering and leaving edit mode. */
  editMode: boolean;
  /** Items added to or removed from the dock. */
  items: boolean;
}

export const DEFAULT_SOUNDS: SoundSettings = { enabled: false, volume: 0.5, panels: true, editMode: true, items: true };

export interface DockSettings {
  theme: "system" | "light" | "dark";
  hideNativeTaskbar: boolean;
  wiggle: boolean;
  /** macOS-style: the dock moves to the screen whose bottom edge you push. */
  followScreen: boolean;
  /** Location for every weather widget (null until the user picks one). */
  weatherLocation: WeatherLocation | null;
  /** small | normal (reference) | full (edge-to-edge). */
  barSize: BarSize;
  /** Screen edge the dock sits on. */
  position: DockEdge;
  material: Material;
  /** Liquid Glass adjustments from Settings; missing values use the defaults. */
  glass?: Partial<GlassTuning>;
  /** Missing: derived from `material` (solid = white, liquid = liquid). */
  dockStyle?: DockStyle;
  /** Missing: blue. */
  accent?: Accent;
  /** Interface sounds; missing values use DEFAULT_SOUNDS. */
  sounds?: Partial<SoundSettings>;
  /**
   * Claude widgets: ask Anthropic for the live plan usage with Claude Code's
   * sign-in (off by default; the token only goes to api.anthropic.com).
   */
  claudeLive?: boolean;
  /** Dock magnification (off by default, as on macOS); size is the largest scale, 1.2–2. */
  magnification?: { enabled: boolean; size: number };
  /** Refresh rate of the live backdrop behind Liquid Glass (GLASS_VSYNC: the screen's); missing: GLASS_FPS_DEFAULT. */
  glassFps?: number;
  /** Now Playing shows only these apps (keys like "spotify"); missing or empty: any app. */
  mediaSources?: string[];
  /** Clock panel: IANA time zones shown as world clocks; missing: a default set. */
  worldClocks?: string[];
}

/** Frame rates offered for the Liquid Glass backdrop capture. */
/** VSync: one capture per screen refresh (follows a 60, 144 or 240 Hz monitor). */
export const GLASS_VSYNC = 0;
export const GLASS_FPS_OPTIONS = [10, 30, 60, GLASS_VSYNC] as const;
export const GLASS_FPS_DEFAULT = 30;

/** The stored rate if it is one of the offered ones, else the default. */
export const glassFpsOf = (s: Pick<DockSettings, "glassFps">): number =>
  (GLASS_FPS_OPTIONS as readonly number[]).includes(s.glassFps ?? -1) ? s.glassFps! : GLASS_FPS_DEFAULT;

export const dockStyleOf = (s: Pick<DockSettings, "dockStyle" | "material">): DockStyle => s.dockStyle ?? (s.material === "solid" ? "white" : "liquid");

export interface LayoutData {
  items: DockItem[];
  /** First-run pins inserted once. */
  seeded: boolean;
  settings: DockSettings;
}

/** The dock replaces the Windows taskbar by default (restored on exit). */
export const DEFAULT_SETTINGS: DockSettings = { theme: "system", hideNativeTaskbar: true, wiggle: true, followScreen: true, weatherLocation: null, barSize: "normal", position: "bottom", material: "liquid" };

export const newId = (prefix: string) =>
  `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;

export function makeWidget(widgetId: string, size: SizeKey, extra: Partial<WidgetItem> = {}): WidgetItem {
  return { kind: "widget", instanceId: newId(widgetId), widgetId, size, settings: {}, ...extra };
}

export function makeApp(app: AppRef): AppItem {
  return { kind: "app", instanceId: newId("app"), app };
}

export function makeSeparator(): SeparatorItem {
  return { kind: "separator", instanceId: newId("sep") };
}

export function makeFolder(name = "Folder", apps: AppRef[] = []): FolderItem {
  return { kind: "folder", instanceId: newId("folder"), name, apps };
}

/** Widgets only; apps are added on first run from what is installed. */
export function defaultLayout(): LayoutData {
  return {
    seeded: false,
    settings: { ...DEFAULT_SETTINGS },
    items: [
      makeWidget("day-progress", "medium"),
      makeWidget(APPS_WIDGET, "large"),
      makeWidget("cpu", "small"),
      makeWidget("ram", "small"),
      makeWidget("battery", "small"),
      makeWidget("clock-weather", "small"),
    ],
  };
}

// ---- operations (immutable) ---------------------------------------------------

/** Puts an Apps block in the dock if there is none: where the first app was, else at the end. */
export function ensureAppsMarker(items: DockItem[]): DockItem[] {
  if (items.some(isAppsMarker)) return items;
  const at = items.findIndex(inAppsBlock);
  return addItem(items, makeWidget(APPS_WIDGET, "large"), at < 0 ? items.length : at);
}

export function addItem(items: DockItem[], item: DockItem, index = items.length): DockItem[] {
  const i = Math.max(0, Math.min(index, items.length));
  return [...items.slice(0, i), item, ...items.slice(i)];
}

export function removeItem(items: DockItem[], instanceId: string): DockItem[] {
  return items.filter((it) => it.instanceId !== instanceId);
}

export function moveItem(items: DockItem[], from: number, to: number): DockItem[] {
  if (from === to || from < 0 || from >= items.length) return items;
  const next = [...items];
  const [moved] = next.splice(from, 1);
  next.splice(Math.max(0, Math.min(to, next.length)), 0, moved!);
  return next;
}

export function moveById(items: DockItem[], activeId: string, overId: string): DockItem[] {
  return moveItem(
    items,
    items.findIndex((i) => i.instanceId === activeId),
    items.findIndex((i) => i.instanceId === overId),
  );
}

export function updateWidget(items: DockItem[], instanceId: string, patch: Partial<Omit<WidgetItem, "kind" | "instanceId">>): DockItem[] {
  return items.map((it) => (it.instanceId === instanceId && it.kind === "widget" ? { ...it, ...patch } : it));
}

/** Moves a dock app into a folder (appended). No-op unless both exist. */
export function moveIntoFolder(items: DockItem[], appId: string, folderId: string): DockItem[] {
  const app = items.find((i) => i.instanceId === appId);
  if (app?.kind !== "app" || !items.some((i) => i.instanceId === folderId && i.kind === "folder")) return items;
  return items
    .filter((i) => i.instanceId !== appId)
    .map((i) => (i.instanceId === folderId && i.kind === "folder" ? { ...i, apps: [...i.apps, app.app] } : i));
}

/** Takes app `index` out of a folder and puts it back in the dock, right after the folder. */
export function takeFromFolder(items: DockItem[], folderId: string, index: number): DockItem[] {
  const at = items.findIndex((i) => i.instanceId === folderId);
  const folder = items[at];
  if (folder?.kind !== "folder" || !folder.apps[index]) return items;
  const app = makeApp(folder.apps[index]!);
  const rest: FolderItem = { ...folder, apps: folder.apps.filter((_, i) => i !== index) };
  return [...items.slice(0, at), rest, app, ...items.slice(at + 1)];
}

export function renameFolder(items: DockItem[], folderId: string, name: string): DockItem[] {
  return items.map((i) => (i.instanceId === folderId && i.kind === "folder" ? { ...i, name } : i));
}

/** First-run: inserts the pins after the first widget, like the reference layout. */
export function seedApps(data: LayoutData, pins: AppRef[]): LayoutData {
  if (data.seeded) return data;
  const known = new Set(data.items.filter((i): i is AppItem => i.kind === "app").map((i) => i.app.path.toLowerCase()));
  const fresh = pins.filter((p) => !known.has(p.path.toLowerCase())).map(makeApp);
  const at = data.items.findIndex((i) => i.kind === "widget") + 1;
  return { ...data, seeded: true, items: ensureAppsMarker([...data.items.slice(0, at), ...fresh, ...data.items.slice(at)]) };
}

// ---- migrations ---------------------------------------------------------------

/**
 * v1 (prototype): `{ items: [{ type: "app" | "widget", id, path?, name?, widget?, size?: 1|2|3 }] }`.
 * v2: `kind` / `instanceId`, named sizes, per-instance settings, dock settings.
 * v3: the dock replaces the native taskbar by default (`hideNativeTaskbar` on).
 * v4: apps are grouped in an "Apps" widget, placed where the first app was.
 */
const SIZE_FROM_V1: Record<number, SizeKey> = { 1: "small", 2: "medium", 3: "large", 5: "xlarge" };

type Migration = (data: Record<string, unknown>) => Record<string, unknown>;

const MIGRATIONS: Record<number, Migration> = {
  1: (d) => {
    const items = Array.isArray(d.items) ? (d.items as Record<string, unknown>[]) : [];
    return {
      seeded: true,
      settings: { ...DEFAULT_SETTINGS },
      items: items.flatMap((it): DockItem[] => {
        const instanceId = typeof it.id === "string" ? it.id : newId("item");
        if (it.type === "app" && typeof it.path === "string") {
          return [{ kind: "app", instanceId, app: { path: it.path, name: typeof it.name === "string" ? it.name : it.path } }];
        }
        if (it.type === "widget" && typeof it.widget === "string") {
          const size = SIZE_FROM_V1[typeof it.size === "number" ? it.size : 1] ?? "small";
          return [{ kind: "widget", instanceId, widgetId: it.widget, size, settings: {} }];
        }
        return [];
      }),
    };
  },
  2: (d) => ({ ...d, settings: { ...(d.settings as object | undefined), hideNativeTaskbar: true } }),
  3: (d) => ({ ...d, items: ensureAppsMarker((Array.isArray(d.items) ? d.items : []).filter(isItem)) }),
};

function isItem(v: unknown): v is DockItem {
  if (!v || typeof v !== "object") return false;
  const o = v as Record<string, unknown>;
  if (typeof o.instanceId !== "string") return false;
  if (o.kind === "app") return !!o.app && typeof (o.app as AppRef).path === "string";
  if (o.kind === "widget") return typeof o.widgetId === "string" && typeof o.size === "string";
  if (o.kind === "separator") return true;
  if (o.kind === "folder") {
    return typeof o.name === "string" && Array.isArray(o.apps) && o.apps.every((a) => !!a && typeof (a as AppRef).path === "string");
  }
  return false;
}

/** Brings any persisted value up to the current schema; corrupt data falls back to defaults. */
export function migrateLayout(persisted: unknown, fromVersion: number): LayoutData {
  if (!persisted || typeof persisted !== "object" || fromVersion > LAYOUT_VERSION) return defaultLayout();
  let data = persisted as Record<string, unknown>;
  for (let v = Math.max(1, fromVersion); v < LAYOUT_VERSION; v++) {
    const step = MIGRATIONS[v];
    if (!step) return defaultLayout();
    data = step(data);
  }
  const items = Array.isArray(data.items) ? data.items.filter(isItem) : [];
  const seen = new Set<string>();
  return {
    items: items
      .filter((i) => (seen.has(i.instanceId) ? false : (seen.add(i.instanceId), true)))
      .map((i) => (i.kind === "widget" ? { ...i, settings: i.settings ?? {} } : i)),
    seeded: data.seeded === true,
    settings: { ...DEFAULT_SETTINGS, ...(data.settings as Partial<DockSettings> | undefined) },
  };
}

// ---- default layouts ------------------------------------------------------------

/** A widget slot in a preset: widget id and size. */
export type PresetWidget = readonly [widgetId: string, size: SizeKey];

export interface DockPreset {
  id: string;
  name: string;
  description: string;
  /** Widgets before the apps. */
  leading: readonly PresetWidget[];
  /** Widgets after the apps, behind a separator (where macOS keeps its stacks and Trash). */
  trailing: readonly PresetWidget[];
}

/**
 * Ready-made docks. Apps and folders always stay, in their order; only the
 * widgets around them change.
 */
export const DOCK_PRESETS: readonly DockPreset[] = [
  {
    id: "classic",
    name: "Classic",
    description: "Apps only, like the macOS Dock.",
    leading: [],
    trailing: [],
  },
  {
    id: "essentials",
    name: "Essentials",
    description: "Time, weather and battery around your apps.",
    leading: [["clock-weather", "small"]],
    trailing: [
      ["weather-status", "small"],
      ["battery", "small"],
    ],
  },
  {
    id: "focus",
    name: "Focus",
    description: "Your next event, a Pomodoro and the day's progress.",
    leading: [["calendar", "large"]],
    trailing: [
      ["pomodoro", "medium"],
      ["day-progress", "medium"],
      ["clock-weather", "small"],
    ],
  },
  {
    id: "developer",
    name: "Developer",
    description: "GitHub activity, AI limits, CPU and memory.",
    leading: [["github-activity", "large"]],
    trailing: [
      ["ai-limits", "large"],
      ["cpu", "small"],
      ["ram", "small"],
    ],
  },
  {
    id: "music",
    name: "Music",
    description: "What's playing, with the time and weather.",
    leading: [["now-playing-compact", "large"]],
    trailing: [
      ["weather-status", "small"],
      ["clock-weather", "small"],
    ],
  },
  {
    id: "monitor",
    name: "System Monitor",
    description: "CPU, memory, temperature, network and storage.",
    leading: [],
    trailing: [
      ["cpu", "small"],
      ["ram", "small"],
      ["temperature", "large"],
      ["network", "large"],
      ["storage", "medium"],
    ],
  },
];

/**
 * Rebuilds the dock from a preset: leading widgets, then the Apps block with
 * every app and folder in its current order, then a separator and the trailing widgets. Widgets the
 * dock already has are reused (their settings, like a GitHub user or calendar
 * links, survive); `available` filters out widgets that don't exist.
 */
export function applyPreset(items: DockItem[], preset: DockPreset, available: (widgetId: string) => boolean = () => true): DockItem[] {
  const pool = items.filter((i): i is WidgetItem => i.kind === "widget" && !isAppsMarker(i));
  const apps = items.filter(inAppsBlock);
  // The Apps block stays (or comes) when the dock had one or has apps to show.
  const marker = items.find(isAppsMarker) ?? (apps.length ? makeWidget(APPS_WIDGET, "large") : undefined);
  const take = ([widgetId, size]: PresetWidget): WidgetItem[] => {
    if (!available(widgetId)) return [];
    const at = pool.findIndex((w) => w.widgetId === widgetId);
    if (at < 0) return [makeWidget(widgetId, size)];
    const [reused] = pool.splice(at, 1);
    return [{ ...reused!, size }];
  };
  const leading = preset.leading.flatMap(take);
  const trailing = preset.trailing.flatMap(take);
  if (!marker) return [...leading, ...trailing];
  return [...leading, marker, ...apps, ...(trailing.length ? [makeSeparator()] : []), ...trailing];
}

/** The preset the dock currently matches (same widgets, same order), if any. */
export function matchingPreset(items: DockItem[], available: (widgetId: string) => boolean = () => true): string | null {
  const widgets = items.filter((i): i is WidgetItem => i.kind === "widget" && !isAppsMarker(i)).map((w) => w.widgetId).join(",");
  for (const p of DOCK_PRESETS) {
    const want = [...p.leading, ...p.trailing].filter(([id]) => available(id)).map(([id]) => id).join(",");
    if (want === widgets) return p.id;
  }
  return null;
}
