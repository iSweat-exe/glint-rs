/**
 * Auto-update state for the UI. Checks a few seconds after start and then
 * every 6 hours; installing streams download progress, then the installer
 * replaces the app and starts it again.
 */
import { Channel } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { create } from "zustand";
import { invoke, isTauri } from "./tauri";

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
    if (!get().current) set({ current: await getVersion().catch(() => null) });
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
