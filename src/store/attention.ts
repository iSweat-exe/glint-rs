/**
 * Apps asking for attention: the ones that flash their taskbar button (new
 * message, finished download, a dialog waiting). Rust relays the shell's
 * flash and activation notices; the dock bounces the icon and keeps a badge
 * on it until the app comes to the front.
 */
import { create } from "zustand";
import { isTauri, listen } from "../lib/tauri";

/** `C:\…\Discord.exe` → `discord.exe` (same keys as the running-apps list). */
export const fileKey = (p: string) => (p.split(/[\\/]/).pop() ?? p).toLowerCase();

interface AttentionState {
  keys: ReadonlySet<string>;
  set: (key: string, on: boolean) => void;
}

export const useAttention = create<AttentionState>()((set) => ({
  keys: new Set(),
  set: (key, on) =>
    set((s) => {
      if (s.keys.has(key) === on) return s;
      const keys = new Set(s.keys);
      if (on) keys.add(key);
      else keys.delete(key);
      return { keys };
    }),
}));

/** Does this app (its exe or any of its `match` names) want attention? */
export function useWantsAttention(app: { path: string; match?: string[] }): boolean {
  return useAttention((s) => s.keys.size > 0 && [app.path, ...(app.match ?? [])].some((p) => s.keys.has(fileKey(p))));
}

/** Follows the shell's notices. Returns the unsubscribe. */
export function startAttention(): () => void {
  if (!isTauri) return () => {};
  const off = listen<{ key: string; on: boolean }>("apps://attention", ({ key, on }) => useAttention.getState().set(key, on));
  return () => void off.then((f) => f());
}
