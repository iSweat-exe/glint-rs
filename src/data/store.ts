/**
 * Shared cache for data sources. One entry per source, however many widgets
 * read it. Polling is reference-counted: a source runs only while at least one
 * *active* widget holds it, at the fastest interval requested.
 */
import { invoke, isTauri, listen } from "../lib/tauri";
import { log } from "../lib/log";
import { nextDelay } from "../components/widget-kit/usePoll";
import { forgetLast, loadLast, saveLast } from "./persist";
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

/**
 * Sources whose first answer can take seconds (network, or a slow API behind
 * Rust): their last value is kept between launches and shown until the first
 * fresh one arrives. Local sources answer in milliseconds and change every
 * second, so saving them would only cost writes.
 */
const KEEP_BETWEEN_LAUNCHES = new Set<DataSourceId>(["weather", "github", "stripe", "ai-usage"]);
const persistKey = (id: DataSourceId) => `source:${id}`;

function set(id: DataSourceId, patch: Partial<DataState<unknown>>) {
  const e = entry(id);
  e.state = { ...e.state, ...patch };
  if (KEEP_BETWEEN_LAUNCHES.has(id) && "data" in patch) {
    if (patch.data === undefined) forgetLast(persistKey(id));
    else if (patch.status === "ready") saveLast(persistKey(id), patch.data, patch.updatedAt ?? Date.now());
  }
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
      .catch((err) => {
        log.warn(`source ${id} snapshot failed`, err);
        set(id, { status: "error", error: String(err) });
      });
  currentRefresh?.(() => void snapshot());
  void ready.then(async () => {
    if (disposed) return;
    unlisteners.push(
      await listen<{ data: unknown; ts: number }>(`provider://${id}`, (p) =>
        set(id, { data: p.data, status: "ready", updatedAt: p.ts, error: undefined }),
      ),
      await listen<string>(`provider://${id}/error`, (error) => {
        log.warn(`source ${id} failed`, error);
        set(id, { status: "error", error });
      }),
    );
    if (disposed) return unlisteners.forEach((u) => u());
    void snapshot();
    await invoke("provider_subscribe", { source: id, intervalMs: interval }).catch((e) => log.error(`source ${id} subscribe failed`, e));
  });
  return () => {
    disposed = true;
    unlisteners.forEach((u) => u());
    void invoke("provider_unsubscribe", { source: id }).catch((e) => log.warn(`source ${id} unsubscribe failed`, e));
  };
}

let currentRefresh: ((run: () => void) => void) | null = null;

/**
 * Runs `run` now, then again after `interval`, or later after failures
 * (`nextDelay`: doubling, capped, jittered) so a service that is down is not
 * hammered. Coming back online asks again at once.
 */
function startPolling(interval: number, run: () => Promise<boolean | void>): () => void {
  let failures = 0;
  let disposed = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const tick = async () => {
    clearTimeout(timer);
    const ok = await run();
    failures = ok === false ? failures + 1 : 0;
    if (!disposed) timer = setTimeout(() => void tick(), nextDelay(interval, failures));
  };
  currentRefresh?.(() => void tick());
  void tick();
  const wake = () => void tick();
  window.addEventListener("online", wake);
  window.addEventListener("offline", wake);
  return () => {
    disposed = true;
    clearTimeout(timer);
    window.removeEventListener("online", wake);
    window.removeEventListener("offline", wake);
  };
}

function startJs(id: DataSourceId, def: Extract<SourceDef, { kind: "js" }>, interval: number) {
  return startPolling(interval, async () => {
    if (def.network && !online()) {
      set(id, { status: "offline" });
      return true; // not a failure of the service: no backoff
    }
    try {
      set(id, { data: await def.fetch(), status: "ready", updatedAt: Date.now(), error: undefined });
      return true;
    } catch (err) {
      const e = err as Error & { unconfigured?: boolean };
      if (e.unconfigured) {
        set(id, { status: "unconfigured", data: undefined, error: e.message });
        return true;
      }
      log.warn(`source ${id} failed`, err);
      set(id, { status: online() ? "error" : "offline", error: String(err) });
      return false;
    }
  });
}

function startRemote(id: DataSourceId, def: Extract<SourceDef, { kind: "remote" }>, interval: number) {
  return startPolling(interval, async () => {
    if (!online()) {
      set(id, { status: "offline" });
      return true;
    }
    try {
      await remoteStub(def);
      return true;
    } catch (err) {
      const e = err as Error & { unconfigured?: boolean };
      set(id, { status: e.unconfigured ? "unconfigured" : "error", error: e.message });
      return !!e.unconfigured;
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
          tempSource: "monitor",
          gpu: { name: "AMD Radeon RX 6650 XT", load: 12 + Math.random() * 30, memoryUsed: 1.9e9, memoryTotal: 8.5e9, temp: 46 },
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
          players: [
            { key: "spotify", app: "Spotify", title: "Midnight Static", artist: "The Paper Lanterns", playing: true },
            { key: "brave", app: "Brave", title: "Lo-fi beats to code to", artist: "Study Channel", playing: false },
          ],
          sources: [],
        },
      });
    } else if (id === "screen-time") {
      // A week of invented use, so the App Usage panel has something to show.
      const names: Record<string, string> = { "code.exe": "Visual Studio Code", "chrome.exe": "Google Chrome", "discord.exe": "Discord", "windowsterminal.exe": "Terminal", "spotify.exe": "Spotify", "explorer.exe": "File Explorer" };
      const keys = Object.keys(names);
      const days = Array.from({ length: 7 }, (_, back) => {
        const d = new Date();
        d.setDate(d.getDate() - (6 - back));
        const date = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
        const hourApps = Array.from({ length: 24 }, (_, h) =>
          h < 9 || h > 22 || (h + back) % 5 === 0 ? [] : keys.map((key, i) => ({ key, seconds: Math.max(0, Math.round(((h * 7 + back * 3 + i * 11) % 13) * 140 - i * 260)) })).filter((a) => a.seconds > 0),
        );
        const totals = new Map<string, number>();
        hourApps.flat().forEach((a) => totals.set(a.key, (totals.get(a.key) ?? 0) + a.seconds));
        const hoursOf = hourApps.map((l) => l.reduce((n, a) => n + Math.min(3600, a.seconds), 0)).map((v) => Math.min(3600, v));
        return { date, seconds: hoursOf.reduce((a, b) => a + b, 0), hours: hoursOf, apps: [...totals].map(([key, seconds]) => ({ key, seconds })).sort((a, b) => b.seconds - a.seconds), hourApps };
      });
      const today = days[6]!;
      const appInfo = Object.fromEntries(keys.map((k) => [k, { name: names[k]!, path: `C:\${k}` }]));
      set(id, {
        status: "ready",
        updatedAt: Date.now(),
        data: { total: today.seconds, hours: today.hours, apps: today.apps.slice(0, 8).map((a) => ({ ...a, name: names[a.key]! })), week: days.map((d) => ({ date: d.date, seconds: d.seconds })), hourApps: today.hourApps, days, appInfo },
      });
    } else if (id === "controls") {
      set(id, {
        status: "ready",
        updatedAt: Date.now(),
        data: { language: "ENG", languageName: "English (United States)", theme: "dark", dnd: false, output: { name: "Speakers", percent: 62, muted: false }, micMuted: false, brightness: 70, bin: { items: 12, bytes: 48_000_000 } },
      });
    } else if (id === "processes") {
      set(id, {
        status: "ready",
        updatedAt: Date.now(),
        data: {
          ready: true,
          cpu: [
            { key: "chrome", path: "C:/Chrome/chrome.exe", name: "Google Chrome", value: 12 + Math.random() * 6 },
            { key: "code", path: "C:/Code.exe", name: "Visual Studio Code", value: 6.2 },
            { key: "spotify", path: "C:/Spotify/Spotify.exe", name: "Spotify", value: 1.4 },
          ],
          ram: [
            { key: "chrome", path: "C:/Chrome/chrome.exe", name: "Google Chrome", value: 2.4e9 },
            { key: "code", path: "C:/Code.exe", name: "Visual Studio Code", value: 812e6 },
            { key: "spotify", path: "C:/Spotify/Spotify.exe", name: "Spotify", value: 340e6 },
          ],
        },
      });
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
  if (getState(id).data === undefined) {
    // Last launch's value, marked with its real age, until the first fetch.
    const last = KEEP_BETWEEN_LAUNCHES.has(id) ? loadLast(persistKey(id)) : undefined;
    if (last) {
      const e = entry(id);
      e.state = { ...e.state, data: last.data, status: "ready", updatedAt: last.at };
      for (const l of e.listeners) l();
    } else set(id, { status: "loading" });
  }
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
  forgetLast();
}
