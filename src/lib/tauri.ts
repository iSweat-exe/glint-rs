/**
 * Thin, typed bridge to the Rust side. Every call degrades gracefully when the
 * UI runs in a plain browser (vite dev, tests), so the dock can be designed
 * and unit-tested without the native shell.
 */
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen, type UnlistenFn } from "@tauri-apps/api/event";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) throw new Error(`"${cmd}" needs the Tauri shell`);
  return tauriInvoke<T>(cmd, args);
}

export async function listen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return tauriListen<T>(event, (e) => handler(e.payload));
}

// ---- typed commands --------------------------------------------------------

export interface ShapeRect {
  x: number;
  bottom: number;
  w: number;
  h: number;
  r: number;
}

export interface ShapeRequest {
  expanded: boolean;
  stripHeight: number;
  edge: "bottom" | "top";
  rects: ShapeRect[];
}

export interface PinnedApp {
  name: string;
  path: string;
  args?: string;
  match?: string[];
}

export const shell = {
  setShape: (shape: ShapeRequest) => invoke<void>("shell_set_shape", { shape }).catch(() => {}),
  setInteractive: (interactive: boolean) => invoke<void>("shell_set_interactive", { interactive }).catch(() => {}),
  setHideTaskbar: (hide: boolean) => invoke<void>("shell_set_hide_taskbar", { hide }).catch(() => {}),
  quit: () => invoke<void>("app_quit").catch(() => {}),
  setFollow: (follow: boolean) => invoke<void>("shell_set_follow", { follow }).catch(() => {}),
};

export const media = {
  artwork: () => invoke<string | null>("media_artwork"),
  control: (action: "play-pause" | "next" | "previous" | "seek", positionMs?: number) =>
    invoke<boolean>("media_control", { action, positionMs }),
  /** Lock Now Playing to these app keys ("spotify"); empty = any app. */
  setSources: (apps: string[]) => invoke<void>("media_set_sources", { apps }).catch(() => {}),
};

export const aiUsage = {
  /** Opt-in: ask Anthropic for the Claude plan usage with Claude Code's sign-in. */
  setLive: (enabled: boolean) => invoke<void>("ai_usage_set_live", { enabled }).catch(() => {}),
};

export const geo = {
  /** Windows location service; coordinates rounded to ~1 km. */
  locate: () => invoke<{ lat: number; lon: number }>("geo_locate"),
};

export const apps = {
  icon: (path: string) => invoke<string | null>("app_icon", { path }),
  activate: (app: PinnedApp) => invoke<void>("app_activate", { app }),
  defaultPins: () => invoke<PinnedApp[]>("default_pins"),
  /** Start > All apps, desktop and Store. */
  installed: () => invoke<PinnedApp[]>("installed_apps"),
};

export interface TrayItem {
  name: string;
  path: string;
  icon: string | null;
}

export const tray = {
  items: () => invoke<TrayItem[]>("tray_items"),
};

export interface RadiosState {
  wifi: boolean | null;
  bluetooth: boolean | null;
  airplane: boolean;
}

export interface ContributionDay {
  date: string;
  count: number;
  level: number;
}

export interface CalendarEvent {
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  source: "google" | "outlook" | "icloud" | "ics";
}

/** Web data fetched by Rust (the page can't: no CORS on these sites). */
export const web = {
  github: (user: string) => invoke<ContributionDay[]>("github_contributions", { user }),
  calendar: (urls: string[]) => invoke<CalendarEvent[]>("calendar_events", { urls }),
};

export const radios = {
  state: () => invoke<RadiosState>("radios_state"),
  set: (which: "wifi" | "bluetooth" | "airplane", on: boolean) => invoke<RadiosState>("radio_set", { which, on }),
  openSettings: (uri: string) => invoke<void>("open_settings", { uri }),
};

export type SystemAction =
  | "show-desktop"
  | "notifications"
  | "keyboard"
  | "lock"
  | "screenshot-window"
  | "screenshot-region"
  | "screenshot-screen"
  | "theme-toggle"
  | "dnd-toggle"
  | "language-next"
  | "volume"
  | "mute-output"
  | "mute-mic"
  | "brightness"
  | "empty-bin"
  | "wallpaper-next";

/** Shell actions and settings behind the system widgets (no-ops outside Tauri). */
export const system = {
  act: (action: SystemAction, value?: number) => invoke<void>("system_action", { action, value }).catch((e) => console.warn(e)),
  /** Web address or existing path. */
  open: (target: string) => invoke<void>("system_open", { target }),
  wallpaper: () => invoke<string | null>("wallpaper_current"),
};

/** Analytics and social accounts, fetched by Rust with the stored key (see online.rs). */
export const online = {
  fetch: <T = unknown>(service: string, params: Record<string, string> = {}) => invoke<T>("online_fetch", { service, params }),
};

/** Secrets live in the Windows Credential Manager; JS can write/test/delete, never read. */
export const secrets = {
  set: (key: string, value: string) => invoke<void>("secret_set", { key, value }),
  has: (key: string) => invoke<boolean>("secret_has", { key }),
  remove: (key: string) => invoke<void>("secret_delete", { key }),
};
