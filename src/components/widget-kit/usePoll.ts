import { useContext, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";

export interface Polled<T> {
  data: T | undefined;
  error: string | null;
  loading: boolean;
}

/**
 * Runs `load` now and every `interval` ms while the widget is active, keeping
 * the last good value. `key` restarts it (e.g. when a setting changes).
 * Results are shared between widgets asking for the same key.
 */
const cache = new Map<string, { data: unknown; at: number }>();

// A key was saved or removed: every poll forgets its cache and runs again.
let epoch = 0;
const listeners = new Set<() => void>();
export function refreshPolls() {
  cache.clear();
  epoch++;
  listeners.forEach((l) => l());
}
const subscribe = (l: () => void) => (listeners.add(l), () => void listeners.delete(l));
const getEpoch = () => epoch;

export function usePoll<T>(key: string | null, load: () => Promise<T>, interval: number): Polled<T> {
  const { active } = useContext(WidgetRuntimeContext);
  const hit = key ? (cache.get(key) as { data: T; at: number } | undefined) : undefined;
  const [state, setState] = useState<Polled<T>>({ data: hit?.data, error: null, loading: !hit && !!key });
  const round = useSyncExternalStore(subscribe, getEpoch);
  const loadRef = useRef(load);
  loadRef.current = load;

  useEffect(() => {
    if (!key) {
      setState({ data: undefined, error: null, loading: false });
      return;
    }
    const cached = cache.get(key) as { data: T; at: number } | undefined;
    setState({ data: cached?.data, error: null, loading: !cached });
    if (!active) return;
    let alive = true;
    const run = () =>
      loadRef
        .current()
        .then((data) => {
          cache.set(key, { data, at: Date.now() });
          if (alive) setState({ data, error: null, loading: false });
        })
        .catch((e) => alive && setState((s) => ({ data: s.data, error: String(e?.message ?? e), loading: false })));
    // Fresh enough from another instance: wait for the next tick. The
    // interval starts after that first run, so the two never fire together.
    const age = cached ? Date.now() - cached.at : Infinity;
    let t: ReturnType<typeof setInterval> | undefined;
    const first = setTimeout(() => {
      void run();
      t = setInterval(run, interval);
    }, age < interval ? interval - age : 0);
    return () => {
      alive = false;
      clearTimeout(first);
      clearInterval(t);
    };
  }, [key, active, interval, round]);

  return state;
}
