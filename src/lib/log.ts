/**
 * UI side of Glint's log file (%LOCALAPPDATA%\<identifier>\logs\glint.log).
 *
 * Every failure that used to vanish in `.catch(() => {})` goes through here:
 * the user sees a friendly state in the widget, and the log keeps the raw
 * error for support. Repeats of the same line are folded so a widget polling
 * a dead service every 30 s writes one line per streak, not thousands.
 */
import { invoke, isTauri } from "./tauri";

type Level = "error" | "warn" | "info" | "debug";

/** Same message within this window: counted, not written again. */
const REPEAT_WINDOW = 10 * 60_000;
const recent = new Map<string, { at: number; count: number }>();

export function describe(err: unknown): string {
  if (err instanceof Error) return err.stack ? `${err.message}\n${err.stack.split("\n").slice(1, 4).join("\n")}` : err.message;
  if (typeof err === "string") return err;
  try {
    return JSON.stringify(err);
  } catch {
    return String(err);
  }
}

/** Pure: whether `key` should be written now, and how many repeats it folded. */
export function shouldWrite(map: Map<string, { at: number; count: number }>, key: string, now: number, window = REPEAT_WINDOW): { write: boolean; folded: number } {
  const seen = map.get(key);
  if (seen && now - seen.at < window) {
    seen.count++;
    return { write: false, folded: 0 };
  }
  map.set(key, { at: now, count: 0 });
  if (map.size > 500) map.delete(map.keys().next().value!);
  return { write: true, folded: seen?.count ?? 0 };
}

function write(level: Level, context: string, err?: unknown) {
  const text = err === undefined ? context : `${context}: ${describe(err)}`;
  const { write, folded } = shouldWrite(recent, `${level}|${text}`, Date.now());
  if (!write) return;
  const line = folded ? `${text} (repeated ${folded}× before)` : text;
  if (level === "error") console.error(line);
  else if (level === "warn") console.warn(line);
  if (isTauri) void invoke("log_frontend", { level, message: line }).catch(() => {});
}

export const log = {
  error: (context: string, err?: unknown) => write("error", context, err),
  warn: (context: string, err?: unknown) => write("warn", context, err),
  info: (context: string, err?: unknown) => write("info", context, err),
};

/**
 * For `.catch(...)`: logs the failure and returns `fallback`, so a call keeps
 * its graceful default but no longer fails silently.
 *   apps.defaultPins().catch(logged("default pins", []))
 */
export function logged<T = undefined>(context: string, fallback?: T, level: Level = "warn"): (err: unknown) => T {
  return (err) => {
    write(level, context, err);
    return fallback as T;
  };
}

let installed = false;

/** Uncaught errors and rejected promises anywhere in the UI. */
export function installGlobalErrorLogging() {
  if (installed || typeof window === "undefined") return;
  installed = true;
  window.addEventListener("error", (e) => write("error", `uncaught ${e.filename ? `(${e.filename.split("/").pop()}:${e.lineno})` : ""}`, e.error ?? e.message));
  window.addEventListener("unhandledrejection", (e) => write("error", "unhandled rejection", e.reason));
}

/** Opens the logs folder in Explorer. */
export const openLogsFolder = () => invoke<void>("diagnostics_open_logs").catch(logged("open logs folder"));

/** The message of a crash the user has not been told about yet (asked once at startup). */
let lastCrash: string | null = null;
export async function loadLastCrash(): Promise<void> {
  if (!isTauri) return;
  lastCrash = await invoke<string | null>("diagnostics_last_crash").catch(logged("last crash", null));
  if (lastCrash) write("warn", `the previous run crashed: ${lastCrash}`);
}
export const getLastCrash = () => lastCrash;
