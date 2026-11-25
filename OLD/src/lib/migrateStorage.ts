/**
 * One-time rename of localStorage keys from the "Open Dock" days
 * ("opendock:…", "open-dock:…") to "glint:…". Imported first in main.tsx,
 * before any module reads storage at load time. The WebView2 profile itself
 * is copied to the new app folder by Rust (src-tauri/src/migrate.rs).
 */
const OLD_PREFIXES = ["opendock:", "open-dock:"];
export const PREFIX = "glint:";

/** Pure, for tests: the renames to apply (an existing new key always wins). */
export function plan(keys: string[]): Array<[from: string, to: string]> {
  const present = new Set(keys);
  const out: Array<[string, string]> = [];
  for (const k of keys) {
    const old = OLD_PREFIXES.find((p) => k.startsWith(p));
    if (!old) continue;
    const to = PREFIX + k.slice(old.length);
    out.push([k, present.has(to) ? "" : to]);
  }
  return out;
}

export function migrateStorage(store: Storage | undefined = typeof localStorage === "undefined" ? undefined : localStorage) {
  if (!store) return;
  try {
    const keys = Array.from({ length: store.length }, (_, i) => store.key(i)).filter((k): k is string => k !== null);
    for (const [from, to] of plan(keys)) {
      const v = store.getItem(from);
      if (to && v !== null) store.setItem(to, v);
      store.removeItem(from);
    }
  } catch {
    // Storage blocked or full: the app still runs with defaults, nothing to log yet.
  }
}

migrateStorage();
