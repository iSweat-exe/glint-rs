/**
 * One ping loop per target, shared by every Ping widget showing it. The loop
 * runs only while at least one of them is visible: hidden dock, gallery or
 * closed widget means no echo leaves the PC.
 */
import { useCallback, useContext, useEffect, useSyncExternalStore } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { invoke } from "../../lib/tauri";
import type { Sample } from "./stats";

/** One echo a second: plenty for a graph, negligible for the network. */
export const PERIOD = 1000;
/** Three minutes of history for the graph. */
export const KEEP = 180;
/** After a pause this long the old samples would draw a misleading line. */
const STALE = 10_000;

export interface PingState {
  samples: Sample[];
  /** The address Windows actually pinged (the router's, the host's). */
  address: string | null;
  /** Why no echo could be sent at all (bad host, no router). */
  error: string | null;
}

interface Loop {
  state: PingState;
  users: number;
  /** An echo is on its way; its reply schedules the next one. */
  busy: boolean;
  timer?: ReturnType<typeof setTimeout>;
  listeners: Set<() => void>;
}

const EMPTY: PingState = { samples: [], address: null, error: null };
const loops = new Map<string, Loop>();

function loopFor(target: string): Loop {
  let l = loops.get(target);
  if (!l) loops.set(target, (l = { state: EMPTY, users: 0, busy: false, listeners: new Set() }));
  return l;
}

function set(l: Loop, next: Partial<PingState>) {
  l.state = { ...l.state, ...next };
  l.listeners.forEach((f) => f());
}

function tick(target: string, l: Loop) {
  const at = Date.now();
  l.busy = true;
  invoke<{ address: string; rtt: number | null }>("ping_send", { target })
    .then((r) => set(l, { samples: [...l.state.samples, { at, rtt: r.rtt }].slice(-KEEP), address: r.address, error: null }))
    .catch((e) => set(l, { error: String(e?.message ?? e) }))
    .finally(() => {
      l.busy = false;
      if (!l.users) return;
      // A lost echo already waited for the timeout: send the next one right away.
      l.timer = setTimeout(() => tick(target, l), Math.max(0, at + PERIOD - Date.now()));
    });
}

function start(target: string): () => void {
  const l = loopFor(target);
  if (l.users++ === 0) {
    const last = l.state.samples.at(-1);
    if (last && Date.now() - last.at > STALE) set(l, { samples: [] });
    // Hidden and shown again while an echo was out: its reply keeps the loop going.
    if (!l.busy) tick(target, l);
  }
  return () => {
    if (--l.users === 0) {
      clearTimeout(l.timer);
      l.timer = undefined;
    }
  };
}

/** Maps the widget's settings to what Rust accepts: "gateway" or a host. */
export function targetOf(choice: unknown, host: unknown): string | null {
  if (choice === "gateway") return "gateway";
  if (choice === "cloudflare") return "1.1.1.1";
  const h = typeof host === "string" ? host.trim() : "";
  return h || null;
}

export function usePing(target: string | null): PingState {
  const { active } = useContext(WidgetRuntimeContext);
  useEffect(() => {
    if (!target || !active) return;
    return start(target);
  }, [target, active]);
  // Stable callbacks: new ones each render would resubscribe every second.
  const subscribe = useCallback(
    (cb: () => void) => {
      if (!target) return () => {};
      const l = loopFor(target);
      l.listeners.add(cb);
      return () => void l.listeners.delete(cb);
    },
    [target],
  );
  const snapshot = useCallback(() => (target ? loopFor(target).state : EMPTY), [target]);
  return useSyncExternalStore(subscribe, snapshot);
}
