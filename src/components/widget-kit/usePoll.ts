import { useContext, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { forgetLast, loadLast, pruneLast, saveLast } from "../../data/persist";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { recall, remember } from "../../lib/lru";
import { log } from "../../lib/log";

export interface Polled<T> {
  data: T | undefined;
  error: string | null;
  loading: boolean;
  /** Unix ms of the fetch `data` comes from (may be from a previous launch). */
  updatedAt?: number;
  /** Failed fetches in a row (0 while it works). */
  failures?: number;
  /** Asks again now, for a "Retry" button. */
  retry?: () => void;
}

/** After a failure the next try waits longer (2×, 4×… the interval), up to this. */
export const MAX_BACKOFF = 30 * 60_000;

/**
 * Wait before the next fetch. A service that is down (or blocking us) is not
 * hammered every 30 s by every Glint in the world at once: the delay doubles
 * per failure, capped, with ±10 % jitter so clients drift apart.
 */
export function nextDelay(interval: number, failures: number, random = Math.random): number {
  if (failures <= 0) return interval;
  const base = Math.min(interval * 2 ** Math.min(failures, 10), Math.max(interval, MAX_BACKOFF));
  return Math.round(base * (0.9 + random() * 0.2));
}

/**
 * Runs `load` now and every `interval` ms while the widget is active, keeping
 * the last good value. `key` restarts it (e.g. when a setting changes).
 * Results are shared between widgets asking for the same key, and the last
 * one is kept between launches: a widget shows it at once, then refreshes.
 */
const cache = new Map<string, { data: unknown; at: number }>();
const PERSIST = "poll:";
/**
 * Keys carry their parameters (a user name, a symbol, calendar links, the
 * wallpaper widget's refresh count), so every value a widget ever asked for
 * used to stay here for good. The most recent ones are enough to share
 * between instances; older ones come back from storage if needed.
 */
const CACHE_MAX = 48;
/** Saved values nobody refreshed in this long are dropped at launch. */
const SAVED_MAX_AGE = 30 * 24 * 3600_000;
pruneLast(PERSIST, SAVED_MAX_AGE);

function cached<T>(key: string): { data: T; at: number } | undefined {
  let hit = recall(cache, key) as { data: T; at: number } | undefined;
  if (!hit) {
    hit = loadLast<T>(PERSIST + key);
    if (hit) remember(cache, key, hit, CACHE_MAX);
  }
  return hit;
}

/** Drops one key's value (a widget about to ask for a newer one under another key). */
export function forgetPoll(key: string) {
  cache.delete(key);
  forgetLast(PERSIST + key);
}

// A key was saved or removed: every poll forgets its cache and runs again.
let epoch = 0;
const listeners = new Set<() => void>();
export function refreshPolls() {
  cache.clear();
  // Values fetched with the old credentials must not come back on next launch.
  forgetLast(PERSIST);
  epoch++;
  listeners.forEach((l) => l());
}
const subscribe = (l: () => void) => (listeners.add(l), () => void listeners.delete(l));
const getEpoch = () => epoch;

export function usePoll<T>(key: string | null, load: () => Promise<T>, interval: number): Polled<T> {
  const { active } = useContext(WidgetRuntimeContext);
  const [state, setState] = useState<Polled<T>>(() => {
    const hit = key ? cached<T>(key) : undefined;
    return { data: hit?.data, error: null, loading: !hit && !!key, updatedAt: hit?.at };
  });
  const round = useSyncExternalStore(subscribe, getEpoch);
  const loadRef = useRef(load);
  loadRef.current = load;

  useEffect(() => {
    if (!key) {
      setState({ data: undefined, error: null, loading: false });
      return;
    }
    const hit = cached<T>(key);
    setState({ data: hit?.data, error: null, loading: !hit, updatedAt: hit?.at });
    if (!active) return;
    let alive = true;
    let failures = 0;
    let t: ReturnType<typeof setTimeout> | undefined;
    const schedule = (ms: number) => {
      clearTimeout(t);
      t = setTimeout(run, ms);
    };
    const retry = () => void (alive && schedule(0));
    function run() {
      void loadRef
        .current()
        .then((data) => {
          const at = Date.now();
          remember(cache, key!, { data, at }, CACHE_MAX);
          saveLast(PERSIST + key, data, at);
          if (failures) log.info(`${key}: back after ${failures} failed tr${failures > 1 ? "ies" : "y"}`);
          failures = 0;
          if (alive) setState({ data, error: null, loading: false, updatedAt: at, failures: 0, retry });
        })
        .catch((e) => {
          failures++;
          const error = String(e?.message ?? e);
          log.warn(`${key} failed`, error);
          if (alive) setState((s) => ({ ...s, error, loading: false, failures, retry }));
        })
        .finally(() => alive && schedule(nextDelay(interval, failures)));
    }
    // Fresh enough from another instance: wait for the next tick.
    const age = hit ? Date.now() - hit.at : Infinity;
    schedule(age < interval ? interval - age : 0);
    // Back online: no need to wait out a long backoff.
    const wake = () => void (failures && retry());
    window.addEventListener("online", wake);
    return () => {
      alive = false;
      clearTimeout(t);
      window.removeEventListener("online", wake);
    };
  }, [key, active, interval, round]);

  return state;
}
