/** Every data source a widget may consume. */
export type DataSourceId = "system" | "apps" | "media" | "ai-usage" | "weather" | "github" | "stripe" | "screen-time" | "controls" | "processes" | "clipboard";

export type DataStatus = "idle" | "loading" | "ready" | "error" | "offline" | "unconfigured";

export interface DataState<T> {
  data: T | undefined;
  status: DataStatus;
  error?: string;
  /** Unix ms of the last successful update. */
  updatedAt?: number;
}

// ---- payload shapes ---------------------------------------------------------

export interface SystemData {
  cpu: number;
  memory: { total: number; used: number; percent: number } | null;
  battery: {
    present: boolean;
    percent: number | null;
    charging: boolean;
    acOnline: boolean;
    saver: boolean;
    secondsLeft: number | null;
  } | null;
  /** Windows drive (usually C:). */
  disk?: { drive: string; free: number; total: number } | null;
  /** Bytes per second on physical adapters. */
  net?: { down: number; up: number } | null;
  /**
   * CPU temperature, °C: from a running hardware monitor (LibreHardwareMonitor,
   * OpenHardwareMonitor) or a plausible ACPI zone; null when no trustworthy
   * sensor exists (many desktops only expose a fixed placeholder).
   */
  temp?: number | null;
  tempSource?: "monitor" | "acpi" | null;
  /** Main GPU; null without a hardware GPU. */
  gpu?: {
    name: string;
    /** 0..100, busiest engine type (as Task Manager). */
    load: number;
    memoryUsed: number | null;
    memoryTotal: number;
    /** °C, only with a hardware monitor running. */
    temp: number | null;
  } | null;
}

export interface ScreenTimeData {
  /** Active seconds today. */
  total: number;
  /** Active seconds per local hour, 24 entries. */
  hours: number[];
  apps: { key: string; name: string; seconds: number }[];
  /** Last 7 days with data, oldest first. */
  week: { date: string; seconds: number }[];
  /** Per local hour, the apps used in it (lower-cased exe, seconds), biggest first. */
  hourApps?: { key: string; seconds: number }[][];
  /** The App Usage panel: the last 7 days in full, oldest first, today last. */
  days?: ScreenTimeDay[];
  /** Display name and exe path (for the icon) of every app in `days`. */
  appInfo?: Record<string, { name: string; path: string | null }>;
}

export interface ScreenTimeDay {
  /** Local "YYYY-MM-DD". */
  date: string;
  seconds: number;
  /** 24 entries. */
  hours: number[];
  /** Every app used that day, biggest first. */
  apps: { key: string; seconds: number }[];
  /** 24 entries: the apps used in each hour, biggest first. */
  hourApps: { key: string; seconds: number }[][];
}

export interface OpenApp {
  /** Lower-cased exe file name. */
  key: string;
  path: string;
  name: string;
}

export interface AppsData {
  /** Lower-cased exe names with at least one visible window. */
  running: string[];
  /** One entry per open app, front-most window first. */
  open?: OpenApp[];
}

export type WeatherCondition =
  | "clear"
  | "mostly-clear"
  | "partly-cloudy"
  | "cloudy"
  | "fog"
  | "drizzle"
  | "rain"
  | "heavy-rain"
  | "snow"
  | "storm";

export interface WeatherHour {
  /** Local time at the location, "HH:MM". */
  time: string;
  temp: number;
  condition: WeatherCondition;
  isDay: boolean;
  /** Precipitation probability, %. */
  pop: number;
}

export interface WeatherDay {
  /** Local date, "YYYY-MM-DD". */
  date: string;
  condition: WeatherCondition;
  high: number;
  low: number;
  pop: number;
}

export interface WeatherData {
  location: string;
  temperature: number;
  apparent: number;
  humidity: number;
  /** km/h */
  wind: number;
  uv: number;
  condition: WeatherCondition;
  isDay: boolean;
  high: number;
  low: number;
  /** Local "HH:MM". */
  now: string;
  sunrise: string;
  sunset: string;
  hourly: WeatherHour[];
  daily: WeatherDay[];
}

export interface MediaSession {
  title: string;
  artist: string;
  album: string;
  /** Friendly name of the source app (Spotify, Brave…). */
  app: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  /** Unix ms when `positionMs` was measured by Windows. */
  updatedAt: number;
  /** Changes with the track; used to fetch the cover once. */
  artKey: string;
  canPlayPause: boolean;
  canNext: boolean;
  canPrevious: boolean;
  canSeek: boolean;
}

export interface MediaPlayer {
  /** Stable lower-cased app key ("spotify"), used to lock Now Playing to it. */
  key: string;
  app: string;
  title: string;
  artist: string;
  playing: boolean;
}

export interface MediaData {
  session: MediaSession | null;
  /** Every app with a media session right now. */
  players?: MediaPlayer[];
  /** Apps Now Playing is locked to; empty = any. */
  sources?: string[];
}

export interface ClaudeUsage {
  session: { tokens: number; startedAt: number | null; resetsAt: number | null };
  /** Biggest 5-hour session of the last 14 days. */
  sessionPeak: number;
  week: { tokens: number; previous: number };
  topModel: { name: string; tokens: number } | null;
  lastActivity: number | null;
  /**
   * Real plan percentages: live from Anthropic (opt-in setting), else Claude
   * Code's cache in ~/.claude.json or the status-line bridge, the newer one.
   */
  limits: {
    fiveHour: { usedPercent: number; resetsAt: number | null } | null;
    sevenDay: { usedPercent: number; resetsAt: number | null } | null;
    updatedAt: number | null;
    source?: "anthropic" | "claude-code" | "status-line";
  } | null;
  /** Why the live reading failed (option on), for Settings. */
  liveError?: string | null;
}

export interface CodexLimit {
  usedPercent: number;
  windowMinutes: number;
  resetsAt: number | null;
}

export interface CodexUsage {
  plan: string | null;
  limits: CodexLimit[];
  updatedAt: number | null;
}

/** Estimated API cost of every Claude Code response logged on this PC (list prices, not a bill). */
export interface ClaudeCost {
  /** [hour since the Unix epoch, USD], oldest first, hours with use only. */
  hours: [number, number][];
  /** All-time USD per model, biggest first. */
  byModel: { name: string; usd: number }[];
}

export interface AiUsageData {
  claudeCost?: ClaudeCost | null;
  claude: ClaudeUsage | null;
  codex: CodexUsage | null;
  now: number;
}

export interface ControlsData {
  /** Three-letter layout code ("ENG"), from the foreground window. */
  language: string | null;
  languageName: string | null;
  theme: "light" | "dark";
  /** Windows notifications silenced. */
  dnd: boolean;
  output: { name: string; percent: number; muted: boolean } | null;
  micMuted: boolean | null;
  /** Panel brightness 0..100; null where the display has none (most desktops). */
  brightness: number | null;
  bin: { items: number; bytes: number } | null;
}

export interface ProcessRow {
  key: string;
  path: string;
  name: string;
  /** CPU % or bytes. */
  value: number;
}

export interface ProcessesData {
  /** False on the first sample (CPU needs two). */
  ready: boolean;
  cpu: ProcessRow[];
  ram: ProcessRow[];
}

export interface SourceDataMap {
  system: SystemData;
  apps: AppsData;
  "screen-time": ScreenTimeData;
  media: MediaData;
  "ai-usage": AiUsageData;
  weather: WeatherData;
  github: unknown;
  stripe: unknown;
  controls: ControlsData;
  processes: ProcessesData;
  clipboard: ClipboardData;
}

export interface ClipboardItem {
  /** Windows' history id, or "pin:…" for Glint's own pins. */
  id: string;
  /** html: web content copied without plain text (its words are in `text`). */
  kind: "text" | "html" | "image" | "files" | "other";
  /** The start of the text (or the copied file names); empty for images. */
  text: string;
  /** PNG data URL of a copied image, scaled down. */
  thumb: string | null;
  /** Unix ms: when it was copied (pinned, for pins). */
  ts: number;
  pinned: boolean;
}

export interface ClipboardData {
  /**
   * ok: the Windows history was read. disabled: turned off in Settings.
   * denied / unavailable: Windows refused or failed (pins still work).
   */
  status: "ok" | "disabled" | "denied" | "unavailable";
  /** Pins first, then the history, newest first. */
  items: ClipboardItem[];
}
