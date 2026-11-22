import { invoke, radios } from "../../../lib/tauri";
import type { ClipboardData, ClipboardItem } from "../../../data/types";
import { fmt, strings } from "../../../i18n";
import { ui } from "../../dock/panels/clipboardPanel.i18n";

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
  const t = strings(ui);
  if (item.kind === "image") return t.image;
  if (item.kind === "files") {
    const names = item.text.split("\n").filter(Boolean);
    if (!names.length) return t.files;
    return names.length === 1 ? names[0]! : `${names[0]} +${names.length - 1}`;
  }
  if (item.kind === "other") return t.other;
  if (item.kind === "html") return oneLine(item.text) || t.html;
  return oneLine(item.text) || t.blank;
}

/** "now", "5 min", "3 h", "2 d": how long ago it was copied, in the language in use. */
export function ago(ts: number, now: number): string {
  const t = strings(ui);
  const s = Math.max(0, Math.round((now - ts) / 1000));
  if (s < 60) return t.now;
  if (s < 3600) return fmt(t.minAgo, { n: Math.floor(s / 60) });
  if (s < 86_400) return fmt(t.hourAgo, { n: Math.floor(s / 3600) });
  return fmt(t.dayAgo, { n: Math.floor(s / 86_400) });
}

/** The status line of the dock tile. */
export function tileStatus(data: ClipboardData | undefined): string {
  const t = strings(ui);
  if (!data) return t.loadingTile;
  const latest = data.items.find((i) => !i.pinned) ?? data.items[0];
  if (data.status === "disabled" && !latest) return t.historyOff;
  if (!latest) return data.status === "ok" ? t.nothingCopied : t.unavailable;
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
