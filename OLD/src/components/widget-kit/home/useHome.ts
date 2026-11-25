import { useSyncExternalStore } from "react";
import { isTauri } from "../../../lib/tauri";
import { log } from "../../../lib/log";
import { usePoll } from "../usePoll";
import { dropChange, getHeld, holdChange, home, subscribeHeld, withHeld, type Change, type HomeDevice, type HomeSnapshot } from "./api";

/** Devices on the LAN answer fast and cost nothing to ask: refresh often. */
export const HOME_INTERVAL = 20_000;

/**
 * The chosen devices (`ids`), or every device (`"all"`, for the picker).
 * Widgets and the panel asking for the same ids share one poll.
 */
export function useHomeDevices(ids: string[] | "all" | null) {
  const key = isTauri && ids && (ids === "all" || ids.length) ? `home:${ids === "all" ? "*" : ids.join(",")}` : null;
  return usePoll<HomeSnapshot>(key, () => home.devices(ids === "all" || !ids ? undefined : ids), HOME_INTERVAL);
}

/** The user's recent changes, laid over a reading. */
export function useHeld(devices: HomeDevice[] | undefined): HomeDevice[] | undefined {
  const held = useSyncExternalStore(subscribeHeld, getHeld);
  return devices && withHeld(devices, held, Date.now());
}

const timers = new Map<string, ReturnType<typeof setTimeout>>();
const pending = new Map<string, Change>();

/**
 * Switches or dims a device. The change shows at once; brightness steps
 * (scrolling, dragging a slider) are sent once they settle, so a drag is one
 * request, not twenty. `after` runs once the service took it (read again);
 * on failure the change is undone and `onError` says why.
 */
export function control(id: string, change: Change, after?: () => void, onError?: (message: string) => void) {
  holdChange(id, change);
  if (!isTauri) return;
  pending.set(id, { ...pending.get(id), ...change });
  clearTimeout(timers.get(id));
  timers.set(
    id,
    setTimeout(
      () => {
        timers.delete(id);
        const c = pending.get(id) ?? change;
        pending.delete(id);
        home
          .set(id, c)
          .then(() => setTimeout(() => after?.(), 600))
          .catch((e) => {
            const message = String(e);
            dropChange(id);
            log.warn(`smart home: ${id}`, message);
            onError?.(message);
          });
      },
      change.brightness !== undefined ? 250 : 0,
    ),
  );
}

export const toggle = (d: HomeDevice, after?: () => void, onError?: (message: string) => void) => control(d.id, { on: !d.on }, after, onError);
