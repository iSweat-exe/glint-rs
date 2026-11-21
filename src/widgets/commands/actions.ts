import { apps, isTauri, radios, system, type PinnedApp, type SystemAction } from "../../lib/tauri";
import { log, logged } from "../../lib/log";

export interface Command {
  name: string;
  words: string[];
  run: () => void;
}

const act = (a: SystemAction) => () => void system.act(a);

/** Built-in actions, found by any of their words. */
export const ACTIONS: Command[] = [
  { name: "Show Desktop", words: ["desktop", "hide"], run: act("show-desktop") },
  { name: "Lock", words: ["lock"], run: act("lock") },
  { name: "Settings", words: ["settings", "preferences"], run: () => void radios.openSettings("ms-settings:").catch(logged("open Windows settings")) },
  { name: "Task Manager", words: ["taskmgr", "task manager", "processes"], run: () => void apps.activate({ name: "Task Manager", path: "taskmgr.exe" }).catch(() => {}) },
  { name: "File Explorer", words: ["explorer", "files", "folders"], run: () => void apps.activate({ name: "File Explorer", path: "C:\\Windows\\explorer.exe" }).catch(() => {}) },
  { name: "Notifications", words: ["notifications", "notification center"], run: act("notifications") },
  { name: "Screenshot", words: ["screenshot", "snip", "capture"], run: act("screenshot-region") },
  { name: "On-screen Keyboard", words: ["keyboard", "osk"], run: act("keyboard") },
  { name: "Dark / Light Mode", words: ["theme", "dark", "light"], run: act("theme-toggle") },
  { name: "Do Not Disturb", words: ["dnd", "do not disturb", "quiet"], run: act("dnd-toggle") },
  { name: "Next Wallpaper", words: ["wallpaper"], run: act("wallpaper-next") },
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
