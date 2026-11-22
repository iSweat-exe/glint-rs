import { apps, isTauri, radios, system, type PinnedApp, type SystemAction } from "../../lib/tauri";
import { log, logged } from "../../lib/log";
import { messages } from "../../i18n";

export interface Command {
  /** In the language in use (a getter for the built-in actions). */
  name: string;
  words: string[];
  run: () => void;
}

const act = (a: SystemAction) => () => void system.act(a);
const c = () => messages().widgets.commands;

/** Built-in actions, found by any of their words. */
export const ACTIONS: Command[] = [
  { get name() { return c().showDesktop; }, words: ["desktop", "hide"], run: act("show-desktop") },
  { get name() { return c().lock; }, words: ["lock"], run: act("lock") },
  { get name() { return c().settings; }, words: ["settings", "preferences"], run: () => void radios.openSettings("ms-settings:").catch(logged("open Windows settings")) },
  { get name() { return c().taskManager; }, words: ["taskmgr", "task manager", "processes"], run: () => void apps.activate({ name: "Task Manager", path: "taskmgr.exe" }).catch(() => {}) },
  { get name() { return c().explorer; }, words: ["explorer", "files", "folders"], run: () => void apps.activate({ name: "File Explorer", path: "C:\\Windows\\explorer.exe" }).catch(() => {}) },
  { get name() { return c().notifications; }, words: ["notifications", "notification center"], run: act("notifications") },
  { get name() { return c().screenshot; }, words: ["screenshot", "snip", "capture"], run: act("screenshot-region") },
  { get name() { return c().keyboard; }, words: ["keyboard", "osk"], run: act("keyboard") },
  { get name() { return c().theme; }, words: ["theme", "dark", "light"], run: act("theme-toggle") },
  { get name() { return c().dnd; }, words: ["dnd", "do not disturb", "quiet"], run: act("dnd-toggle") },
  { get name() { return c().wallpaper; }, words: ["wallpaper"], run: act("wallpaper-next") },
];

let installed: Promise<PinnedApp[]> | null = null;
export const installedApps = () => (installed ??= isTauri ? apps.installed().catch((e) => (log.warn("installed apps", e), (installed = null), [])) : Promise.resolve([]));

/** Best match for what was typed: an action word first, then an app name. */
export function match(q: string, list: PinnedApp[]): Command | null {
  const t = q.trim().toLowerCase();
  if (!t) return null;
  const action = ACTIONS.find((a) => a.words.some((w) => w.startsWith(t))) ?? ACTIONS.find((a) => a.name.toLowerCase().startsWith(t));
  if (action) return action;
  const app =
    list.find((a) => a.name.toLowerCase().startsWith(t)) ??
    list.find((a) => a.name.toLowerCase().split(/\s+/).some((w) => w.startsWith(t))) ??
    list.find((a) => a.name.toLowerCase().includes(t));
  return app ? { name: app.name, words: [], run: () => void apps.activate(app).catch(logged(`launch ${app.name}`)) } : null;
}
