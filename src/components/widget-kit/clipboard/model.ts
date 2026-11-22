import { invoke, radios } from "../../../lib/tauri";
import type { ClipboardData, ClipboardItem } from "../../../data/types";

/**
 * Clipboard history commands (src-tauri/src/providers/clipboard.rs). Kept
 * here rather than in lib/tauri.ts: only the clipboard widget and panel use them.
 * Their errors never contain clipboard text, so they are safe to show and log.
 */
export const clipboard = {
  /** Puts the item back on the clipboard. */
  use: (id: string) => invoke<void>("clipboard_use", { id }),
  pin: (id: string, pinned: boolean) => invoke<void>("clipboard_pin", { id, pinned }),
  remove: (id: string) => invoke<void>("clipboard_delete", { id }),
  openSettings: () => radios.openSettings("ms-settings:clipboard"),
};

/** One line for the dock: whitespace collapsed (code and lists stay readable). */
export function oneLine(text: string): string {
  return text.replace(/\s+/g, " ").trim();
}

/** What a row says about an item when it has no text to show. */
export function itemLabel(item: ClipboardItem): string {
  if (item.kind === "image") return "Image";
  if (item.kind === "files") {
    const names = item.text.split("\n").filter(Boolean);
    if (!names.length) return "Files";
    return names.length === 1 ? names[0]! : `${names[0]} +${names.length - 1}`;
  }
  if (item.kind === "other") return "Copied item";
  if (item.kind === "html") return oneLine(item.text) || "Web content";
  return oneLine(item.text) || "Blank text";
}

/** "now", "5 min", "3 h", "2 d": how long ago it was copied. */
export function ago(ts: number, now: number): string {
  const s = Math.max(0, Math.round((now - ts) / 1000));
  if (s < 60) return "now";
  if (s < 3600) return `${Math.floor(s / 60)} min`;
  if (s < 86_400) return `${Math.floor(s / 3600)} h`;
  return `${Math.floor(s / 86_400)} d`;
}

/** The status line of the dock tile. */
export function tileStatus(data: ClipboardData | undefined): string {
  if (!data) return "Loading…";
  const latest = data.items.find((i) => !i.pinned) ?? data.items[0];
  if (data.status === "disabled" && !latest) return "History is off";
  if (!latest) return data.status === "ok" ? "Nothing copied yet" : "Unavailable";
  return itemLabel(latest);
}

/** Sample history for the gallery preview and the browser build. */
export const SAMPLE: ClipboardData = {
  status: "ok",
  items: [
    { id: "pin:1", kind: "text", text: "Thanks! I'll get back to you by Friday.", thumb: null, ts: Date.UTC(2026, 0, 1), pinned: true },
    { id: "a", kind: "text", text: "git switch -c fix/dock-spacing", thumb: null, ts: Date.now() - 40_000, pinned: false },
    { id: "b", kind: "text", text: "https://example.com/docs/getting-started", thumb: null, ts: Date.now() - 12 * 60_000, pinned: false },
    { id: "c", kind: "files", text: "Quarterly report.pdf\nBudget.xlsx", thumb: null, ts: Date.now() - 3 * 3_600_000, pinned: false },
  ],
};
