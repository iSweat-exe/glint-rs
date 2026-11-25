/**
 * Auto-update state for the UI. Checks a few seconds after start and then
 * every 6 hours; installing streams download progress, then the installer
 * replaces the app and starts it again.
 */
import { Channel } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { create } from "zustand";
import { invoke, isTauri } from "./tauri";
import { logged } from "./log";

export interface UpdateInfo {
  version: string;
  current: string;
  notes: string | null;
  date: string | null;
}

type Progress =
  | { kind: "started"; total: number | null }
  | { kind: "chunk"; downloaded: number; total: number | null }
  | { kind: "installing" };

export type UpdateStatus = "idle" | "checking" | "upToDate" | "available" | "downloading" | "installing" | "error";

interface UpdateState {
  status: UpdateStatus;
  current: string | null;
  info: UpdateInfo | null;
  /** 0..1 while downloading, null when the size is unknown. */
  progress: number | null;
  error: string | null;
  checkedAt: number | null;
  check: (manual?: boolean) => Promise<void>;
  install: () => Promise<void>;
}

export const useUpdates = create<UpdateState>()((set, get) => ({
  status: "idle",
  current: null,
  info: null,
  progress: null,
  error: null,
  checkedAt: null,

  async check(manual = false) {
    if (!isTauri) return;
    const s = get().status;
    if (s === "checking" || s === "downloading" || s === "installing") return;
    if (!get().current) set({ current: await getVersion().catch(logged("app version", null)) });
    set({ status: "checking", error: null });
    try {
      const info = await invoke<UpdateInfo | null>("update_check");
      set({ status: info ? "available" : "upToDate", info, checkedAt: Date.now() });
    } catch (e) {
      // A silent background check that fails (offline, feed not published yet)
      // stays quiet; only a manual check reports the error.
      set({ status: manual ? "error" : "idle", error: String(e), checkedAt: Date.now() });
    }
  },

  async install() {
    if (!isTauri || get().status !== "available") return;
    // The new version shows these notes once, right after it starts.
    const info = get().info;
    if (info) rememberWhatsNew(info.version, info.notes);
    set({ status: "downloading", progress: 0, error: null });
    const channel = new Channel<Progress>();
    channel.onmessage = (p) => {
      if (p.kind === "installing") set({ status: "installing", progress: 1 });
      else if (p.kind === "chunk") set({ progress: p.total ? p.downloaded / p.total : null });
    };
    try {
      await invoke<void>("update_install", { onProgress: channel });
    } catch (e) {
      set({ status: "error", error: String(e) });
    }
  },
}));

// ---- What's new ---------------------------------------------------------------

const WHATS_NEW_KEY = "glint:whats-new";

export interface WhatsNew {
  version: string;
  notes: string | null;
  shown: boolean;
}

function rememberWhatsNew(version: string, notes: string | null) {
  try {
    localStorage.setItem(WHATS_NEW_KEY, JSON.stringify({ version, notes, shown: false } satisfies WhatsNew));
  } catch {
    /* no storage: the update still installs, the card just won't show */
  }
}

/** Notes for the version now running, if it was just installed and not shown yet. */
export async function pendingWhatsNew(): Promise<WhatsNew | null> {
  if (!isTauri) return null;
  try {
    const raw = localStorage.getItem(WHATS_NEW_KEY);
    if (!raw) return null;
    const saved = JSON.parse(raw) as WhatsNew;
    const current = await getVersion().catch(logged("app version", null));
    return saved && !saved.shown && saved.version === current ? saved : null;
  } catch {
    return null;
  }
}

export function markWhatsNewShown() {
  try {
    const raw = localStorage.getItem(WHATS_NEW_KEY);
    if (raw) localStorage.setItem(WHATS_NEW_KEY, JSON.stringify({ ...(JSON.parse(raw) as WhatsNew), shown: true }));
  } catch {
    /* nothing to mark */
  }
}

const EVERY = 6 * 60 * 60_000;

/** Background checks: once shortly after launch, then every 6 hours. */
export function startUpdateChecks(): () => void {
  if (!isTauri) return () => {};
  const first = setTimeout(() => void useUpdates.getState().check(), 15_000);
  const t = setInterval(() => void useUpdates.getState().check(), EVERY);
  return () => {
    clearTimeout(first);
    clearInterval(t);
  };
}
