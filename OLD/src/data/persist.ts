/**
 * Last good value of network-backed data, kept between launches so a widget
 * paints its last number right away (then updates) instead of a "—" while the
 * first request is in flight. Per-machine convenience only: anything can be
 * missing (cleared storage, quota), and every call fails quietly.
 */
const PREFIX = "glint:last:";
/** Values bigger than this (serialized) are not worth a synchronous write. */
const MAX_CHARS = 150_000;
/** At most one write per key in this window: fast polls don't hammer storage. */
const WRITE_EVERY_MS = 30_000;

export interface Persisted<T> {
  data: T;
  /** Unix ms of the successful fetch the value comes from. */
  at: number;
}

const lastWrite = new Map<string, number>();

export function loadLast<T>(key: string): Persisted<T> | undefined {
  try {
    const raw = localStorage.getItem(PREFIX + key);
    if (!raw) return undefined;
    const v = JSON.parse(raw) as Persisted<T>;
    return typeof v?.at === "number" && v.data !== undefined ? v : undefined;
  } catch {
    return undefined;
  }
}

export function saveLast(key: string, data: unknown, at: number) {
  const prev = lastWrite.get(key);
  if (prev !== undefined && at - prev < WRITE_EVERY_MS) return;
  try {
    const raw = JSON.stringify({ data, at });
    if (raw.length > MAX_CHARS) return;
    localStorage.setItem(PREFIX + key, raw);
    lastWrite.set(key, at);
  } catch {
    /* storage unavailable or full: the next launch just starts empty */
  }
}

/** Forgets saved values under `prefix` last written more than `maxAge` ms ago. */
export function pruneLast(prefix: string, maxAge: number) {
  try {
    const now = Date.now();
    const doomed: string[] = [];
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i);
      if (!k?.startsWith(PREFIX + prefix)) continue;
      const at = (() => {
        try {
          return (JSON.parse(localStorage.getItem(k) ?? "null") as Persisted<unknown> | null)?.at;
        } catch {
          return undefined;
        }
      })();
      if (typeof at !== "number" || now - at > maxAge) doomed.push(k);
    }
    doomed.forEach((k) => localStorage.removeItem(k));
  } catch {
    /* storage unavailable */
  }
}

/** Forgets saved values whose key starts with `prefix` (all of them by default). */
export function forgetLast(prefix = "") {
  try {
    const doomed: string[] = [];
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i);
      if (k?.startsWith(PREFIX + prefix)) doomed.push(k);
    }
    doomed.forEach((k) => localStorage.removeItem(k));
  } catch {
    /* nothing to forget */
  }
  for (const k of [...lastWrite.keys()]) if (k.startsWith(prefix)) lastWrite.delete(k);
}
