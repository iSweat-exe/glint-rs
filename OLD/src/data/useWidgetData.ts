import { createContext, useCallback, useContext, useEffect, useSyncExternalStore } from "react";
import { acquire, getState, onChange } from "./store";
import type { DataSourceId, DataState, SourceDataMap } from "./types";

/**
 * Per-widget runtime flags provided by the host. When `active` is false
 * (dock hidden under a window, gallery preview, window hidden...)
 * widgets keep their last data but stop polling.
 */
export interface WidgetRuntime {
  active: boolean;
  refreshInterval?: number;
}

export const WidgetRuntimeContext = createContext<WidgetRuntime>({ active: true });

export interface UseWidgetDataOptions {
  /** Polling interval in ms (falls back to the manifest, then the source default). */
  interval?: number;
  /** Set false to pause this consumer explicitly. */
  enabled?: boolean;
}

/**
 * The data contract for widgets: one hook for every provider, Rust or remote.
 * Cached and shared between instances; returns `{ data, status, error, updatedAt }`.
 */
export function useWidgetData<S extends DataSourceId>(
  source: S,
  options: UseWidgetDataOptions = {},
): DataState<SourceDataMap[S]> {
  const runtime = useContext(WidgetRuntimeContext);
  const active = (options.enabled ?? true) && runtime.active;
  const interval = options.interval ?? runtime.refreshInterval;

  useEffect(() => {
    if (!active) return;
    return acquire(source, interval);
  }, [source, active, interval]);

  // A stable subscribe: a new function each render would make React
  // unsubscribe and resubscribe on every render of every widget.
  const subscribe = useCallback((cb: () => void) => onChange(source, cb), [source]);
  const snapshot = useCallback(() => getState(source), [source]);
  return useSyncExternalStore(subscribe, snapshot) as DataState<SourceDataMap[S]>;
}
