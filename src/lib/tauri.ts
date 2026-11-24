/**
 * Thin, typed bridge to the Rust side. Every call degrades gracefully when the
 * UI runs in a plain browser (vite dev, tests), so the dock can be designed
 * and unit-tested without the native shell.
 */
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen, type UnlistenFn } from "@tauri-apps/api/event";
import { log } from "./log";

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
  setReserve: (reserve: boolean) => invoke<void>("shell_set_reserve", { reserve }).catch(() => {}),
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

/** Who Claude Code is signed in as on this PC (never the token). */
export interface ClaudeAccount {
  installed: boolean;
  signedIn: boolean;
  /** Claude Code renews it the next time it runs. */
  expired: boolean;
  name: string | null;
  email: string | null;
  plan: string | null;
}

export const claude = {
  /** Without consent Glint only checks that the sign-in file exists, never opens it. */
  account: (consented: boolean) => invoke<ClaudeAccount>("claude_account", { consented }),
  /** Opens Claude Code in a console: signs in on first run, renews an expired sign-in. */
  signIn: () => invoke<void>("claude_sign_in"),
};

/** What the desktop capture behind the Clear Glass really does (last ~2 s). */
export interface GlassStats {
  grabs: number;
  frames: number;
  frameKb: number;
  grabMs: number;
  width: number;
  height: number;
  backend: string;
  /** What the capture is doing right now ("capturing", "dock hidden…", "stopped"…). */
  phase: string;
  /** The last error that stopped or hindered it, if any. */
  error: string;
}

export const glassStats = () => invoke<GlassStats>("glass_stats");

/** Start Glint when Windows starts (the per-user Run entry). */
export const autostart = {
  get: () => invoke<boolean>("autostart_get"),
  set: (enabled: boolean) => invoke<boolean>("autostart_set", { enabled }),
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

/** What Glint costs right now (app + WebView2 processes). */
export interface AppStats {
  /** Launch to dock on screen; null until it has been shown. */
  startupMs: number | null;
  memoryBytes: number;
  /** Share of the whole machine, averaged over one second. */
  cpuPercent: number;
  processes: number;
  /** Median time for the dock to hide or show after a window covered or uncovered it; null until it happened. */
  reactionMs: number | null;
}

export const appStats = () => invoke<AppStats>("app_stats");

/** A top-level window of a running app, for the hover previews. */
export interface AppWindow {
  hwnd: number;
  title: string;
  /** Visible frame size, physical px (gives the thumbnail its aspect). */
  width: number;
  height: number;
  minimized: boolean;
}

/** Where a live thumbnail goes, in CSS px of the page (Rust scales). */
export interface PreviewSlot {
  hwnd: number;
  x: number;
  y: number;
  w: number;
  h: number;
}

export const windows = {
  /** The app's windows, front-most first. */
  of: (app: PinnedApp) =>
    isTauri
      ? invoke<AppWindow[]>("app_windows", { app })
      : // Browser preview: two sample windows so the panel can be laid out.
        Promise.resolve<AppWindow[]>([
          { hwnd: 1, title: `Release notes draft — Q4 roadmap and launch checklist — ${app.name}`, width: 1920, height: 1080, minimized: false },
          { hwnd: 2, title: app.name, width: 2560, height: 1000, minimized: false },
        ]),
  /** Live DWM thumbnails at these slots (replaces any shown before). */
  showPreviews: (slots: PreviewSlot[], scale: number) => invoke<void>("preview_show", { slots, scale }).catch(() => {}),
  hidePreviews: () => invoke<void>("preview_hide").catch(() => {}),
  focus: (hwnd: number) => invoke<void>("window_focus", { hwnd }),
  close: (hwnd: number) => invoke<void>("window_close", { hwnd }),
};

export interface TrayItem {
  name: string;
  path: string;
  icon: string | null;
}

export const tray = {
  items: () => invoke<TrayItem[]>("tray_items"),
  /** Opens the app's own tray menu at the cursor; false if its icon isn't known. */
  menu: (path: string) => invoke<boolean>("tray_menu", { path }).catch(() => false),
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

/** One app in the volume mixer (all its audio sessions on the default output). */
export interface AppVolume {
  /** Exe key ("spotify.exe"), or "system-sounds". */
  key: string;
  name: string;
  /** Exe path, for the icon; empty for system sounds. */
  path: string;
  /** 0..100. */
  volume: number;
  muted: boolean;
  /** Current output level, 0..1. */
  peak: number;
  /** A stream is open right now. */
  active: boolean;
}

export const mixer = {
  apps: () => invoke<AppVolume[]>("audio_apps"),
  set: (key: string, change: { volume?: number; muted?: boolean }) => invoke<void>("audio_app_set", { key, ...change }),
};

export const radios = {
  state: () => invoke<RadiosState>("radios_state"),
  set: (which: "wifi" | "bluetooth" | "airplane", on: boolean) => invoke<RadiosState>("radio_set", { which, on }),
  openSettings: (uri: string) => invoke<void>("open_settings", { uri }),
};

export type BluetoothKind = "headphones" | "speaker" | "mouse" | "keyboard" | "gamepad" | "phone" | "computer" | "watch" | "other";

export interface BluetoothDevice {
  id: string;
  name: string;
  kind: BluetoothKind;
  connected: boolean;
  /** 0..100; null when the device reports none, or is not connected. */
  battery: number | null;
}

export interface BluetoothState {
  /** null: no Bluetooth adapter; false: Bluetooth is off. */
  radio: boolean | null;
  /** Paired devices, connected first. */
  devices: BluetoothDevice[];
}

export const bluetooth = {
  devices: () => invoke<BluetoothState>("bluetooth_devices"),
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
  act: (action: SystemAction, value?: number) => invoke<void>("system_action", { action, value }).catch((e) => log.warn(`system action ${action}`, e)),
  /** Web address or existing path. */
  open: (target: string) => invoke<void>("system_open", { target }),
  wallpaper: () => invoke<string | null>("wallpaper_current"),
  /** Bing's pictures of the last eight days, newest first. */
  gallery: () => invoke<BingPicture[]>("wallpaper_gallery"),
  /** Sets one of them (0 = today) as the desktop picture. */
  applyWallpaper: (idx: number) => invoke<void>("wallpaper_apply", { idx }),
  /** The Wallpaper Engine wallpaper on the desktop; null when it isn't running. */
  wallpaperEngine: () => invoke<WallpaperEngine | null>("wallpaper_engine_current"),
  /** Its preview as a data URL (animated when it is a GIF). */
  wallpaperEnginePreview: () => invoke<string | null>("wallpaper_engine_preview"),
  wallpaperEngineControl: (action: "pause" | "play" | "mute" | "unmute") => invoke<void>("wallpaper_engine_control", { action }),
};

export interface WallpaperEngine {
  /** Changes with the wallpaper. */
  id: string;
  title: string;
  /** "scene", "video", "web"… or "" when unknown. */
  kind: string;
  /** What Glint last asked for: Wallpaper Engine doesn't report it. */
  paused: boolean;
  muted: boolean;
}

export interface BingPicture {
  idx: number;
  title: string;
  copyright: string;
  thumb: string;
  current: boolean;
}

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
