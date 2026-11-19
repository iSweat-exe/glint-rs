/**
 * Shared cache for data sources. One entry per source, however many widgets
 * read it. Polling is reference-counted: a source runs only while at least one
 * *active* widget holds it, at the fastest interval requested.
 */
import { invoke, isTauri, listen } from "../lib/tauri";
import { remoteStub, SOURCES, type SourceDef } from "./sources";
import type { DataSourceId, DataState } from "./types";

interface Entry {
  state: DataState<unknown>;
  listeners: Set<() => void>;
  consumers: Map<symbol, number>;
  interval?: number;
  stop?: () => void;
  /** Re-runs the current fetch immediately (js/remote sources). */
  refresh?: () => void;
}

const IDLE: DataState<unknown> = { data: undefined, status: "idle" };
const entries = new Map<DataSourceId, Entry>();

/** After a UI reload, Rust may still count old subscriptions: clear them first. */
const ready: Promise<void> = isTauri ? invoke<void>("provider_reset").catch(() => {}) : Promise.resolve();

function entry(id: DataSourceId): Entry {
  let e = entries.get(id);
  if (!e) {
    e = { state: IDLE, listeners: new Set(), consumers: new Map() };
    entries.set(id, e);
  }
  return e;
}

function set(id: DataSourceId, patch: Partial<DataState<unknown>>) {
  const e = entry(id);
  e.state = { ...e.state, ...patch };
  for (const l of e.listeners) l();
}

export function getState(id: DataSourceId): DataState<unknown> {
  return entries.get(id)?.state ?? IDLE;
}

export function onChange(id: DataSourceId, listener: () => void): () => void {
  const e = entry(id);
  e.listeners.add(listener);
  return () => e.listeners.delete(listener);
}

const online = () => typeof navigator === "undefined" || navigator.onLine !== false;

function startRust(id: DataSourceId, interval: number): () => void {
  if (!isTauri) return startDevFallback(id, interval);
  let disposed = false;
  const unlisteners: Array<() => void> = [];
  const snapshot = () =>
    invoke<{ data: unknown; ts: number }>("provider_snapshot", { source: id })
      .then((p) => set(id, { data: p.data, status: "ready", updatedAt: p.ts }))
      .catch((err) => set(id, { status: "error", error: String(err) }));
  currentRefresh?.(() => void snapshot());
  void ready.then(async () => {
    if (disposed) return;
    unlisteners.push(
      await listen<{ data: unknown; ts: number }>(`provider://${id}`, (p) =>
        set(id, { data: p.data, status: "ready", updatedAt: p.ts, error: undefined }),
      ),
      await listen<string>(`provider://${id}/error`, (error) => set(id, { status: "error", error })),
    );
    if (disposed) return unlisteners.forEach((u) => u());
    void snapshot();
    await invoke("provider_subscribe", { source: id, intervalMs: interval }).catch(() => {});
  });
  return () => {
    disposed = true;
    unlisteners.forEach((u) => u());
    void invoke("provider_unsubscribe", { source: id }).catch(() => {});
  };
}

let currentRefresh: ((run: () => void) => void) | null = null;

function startPolling(interval: number, run: () => Promise<void>): () => void {
  currentRefresh?.(() => void run());
  void run();
  const timer = setInterval(() => void run(), interval);
  const wake = () => void run();
  window.addEventListener("online", wake);
  window.addEventListener("offline", wake);
  return () => {
    clearInterval(timer);
    window.removeEventListener("online", wake);
    window.removeEventListener("offline", wake);
  };
}

function startJs(id: DataSourceId, def: Extract<SourceDef, { kind: "js" }>, interval: number) {
  return startPolling(interval, async () => {
    if (def.network && !online()) return set(id, { status: "offline" });
    try {
      set(id, { data: await def.fetch(), status: "ready", updatedAt: Date.now(), error: undefined });
    } catch (err) {
      const e = err as Error & { unconfigured?: boolean };
      if (e.unconfigured) set(id, { status: "unconfigured", data: undefined, error: e.message });
      else set(id, { status: online() ? "error" : "offline", error: String(err) });
    }
  });
}

function startRemote(id: DataSourceId, def: Extract<SourceDef, { kind: "remote" }>, interval: number) {
  return startPolling(interval, async () => {
    if (!online()) return set(id, { status: "offline" });
    try {
      await remoteStub(def);
    } catch (err) {
      const e = err as Error & { unconfigured?: boolean };
      set(id, { status: e.unconfigured ? "unconfigured" : "error", error: e.message });
    }
  });
}

/** Plausible fake data so the UI can be developed in a normal browser. */
function startDevFallback(id: DataSourceId, interval: number): () => void {
  let cpu = 18;
  return startPolling(interval, async () => {
    if (id === "system") {
      cpu = Math.max(3, Math.min(96, cpu + (Math.random() - 0.5) * 14));
      set(id, {
        status: "ready",
        updatedAt: Date.now(),
        data: {
          cpu,
          memory: { total: 16e9, used: 11.4e9, percent: 71.3 },
          battery: { present: true, percent: 88, charging: true, acOnline: true, saver: false, secondsLeft: null },
          disk: { drive: "C:", free: 24e9, total: 476e9 },
          net: { down: 40_000 + Math.random() * 180_000, up: 8_000 + Math.random() * 70_000 },
          temp: 52 + Math.random() * 8,
        },
      });
    } else if (id === "ai-usage") {
      const now = Date.now();
      set(id, {
        status: "ready",
        updatedAt: now,
        data: {
          now,
          claude: {
            session: { tokens: 18_400_000, startedAt: now - 3 * 3_600_000, resetsAt: now + 2 * 3_600_000 + 13 * 60_000 },
            sessionPeak: 54_000_000,
            week: { tokens: 236_000_000, previous: 310_000_000 },
            topModel: { name: "Opus 5.5", tokens: 43_100_000 },
            lastActivity: now - 60_000,
            limits: {
              fiveHour: { usedPercent: 41, resetsAt: now + 2 * 3_600_000 + 14 * 60_000 },
              sevenDay: { usedPercent: 37, resetsAt: now + 5 * 86_400_000 },
              updatedAt: now,
            },
          },
          codex: { plan: "plus", limits: [{ usedPercent: 31, windowMinutes: 300, resetsAt: now + 4_000_000 }, { usedPercent: 12, windowMinutes: 10_080, resetsAt: now + 400_000_000 }], updatedAt: now },
        },
      });
    } else if (id === "media") {
      set(id, {
        status: "ready",
        updatedAt: Date.now(),
        data: {
          session: {
            title: "Golden Hour Drive",
            artist: "Nova Lane",
            album: "",
            app: "Spotify",
            playing: true,
            positionMs: 42_000,
            durationMs: 214_000,
            updatedAt: Date.now() - 1000,
            artKey: "dev",
            canPlayPause: true,
            canNext: true,
            canPrevious: true,
            canSeek: true,
          },
        },
      });
    } else if (id === "screen-time") {
      const hours = Array.from({ length: 24 }, (_, h) => (h >= 9 && h <= 13 ? [0, 0, 0, 2400, 300, 0, 0, 600, 1500, 900][h - 4] ?? 0 : 0));
      set(id, { status: "ready", updatedAt: Date.now(), data: { total: 5880, hours, apps: [], week: [] } });
    } else if (id === "apps") {
      set(id, { status: "ready", updatedAt: Date.now(), data: {
          running: ["explorer.exe", "code.exe", "windowsterminal.exe", "discord.exe", "spotify.exe"],
          open: [
            { key: "code.exe", path: "C:\\Code.exe", name: "Visual Studio Code" },
            { key: "discord.exe", path: "C:\\Discord\\Discord.exe", name: "Discord" },
            { key: "spotify.exe", path: "C:\\Spotify\\Spotify.exe", name: "Spotify" },
          ],
        },
      });
    }
  });
}

function start(id: DataSourceId, interval: number): () => void {
  const def = SOURCES[id];
  if (getState(id).data === undefined) set(id, { status: "loading" });
  currentRefresh = (run) => {
    entry(id).refresh = run;
  };
  try {
    switch (def.kind) {
      case "rust":
        return startRust(id, interval);
      case "js":
        return startJs(id, def, interval);
      case "remote":
        return startRemote(id, def, interval);
    }
  } finally {
    currentRefresh = null;
  }
}

/** Fetches a source again now, e.g. after its configuration changed. */
export function refreshSource(id: DataSourceId, clear = false) {
  if (clear) set(id, { data: undefined, status: "loading" });
  entries.get(id)?.refresh?.();
}

function reconcile(id: DataSourceId) {
  const e = entry(id);
  if (e.consumers.size === 0) {
    e.stop?.();
    e.stop = undefined;
    e.interval = undefined;
    return;
  }
  const wanted = Math.min(...e.consumers.values());
  if (e.stop && e.interval === wanted) return;
  e.stop?.();
  e.interval = wanted;
  e.stop = start(id, wanted);
}

/** Declares interest in a source. Returns the release function. */
export function acquire(id: DataSourceId, interval?: number): () => void {
  const token = Symbol(id);
  const e = entry(id);
  e.consumers.set(token, Math.max(250, interval ?? SOURCES[id].defaultInterval));
  reconcile(id);
  return () => {
    e.consumers.delete(token);
    reconcile(id);
  };
}

/** Test helper. */
export function __resetDataStore() {
  for (const e of entries.values()) e.stop?.();
  entries.clear();
}
