/**
 * Zustand persistence adapter: a JSON file through tauri-plugin-store
 * (%APPDATA%/dev.opendock.app/layout.json), localStorage in a plain browser.
 * Only layout data goes here — never secrets (see src-tauri/src/secrets.rs).
 */
import { load, type Store } from "@tauri-apps/plugin-store";
import type { StateStorage } from "zustand/middleware";
import { isTauri } from "../lib/tauri";

const FILE = "layout.json";

let storePromise: Promise<Store> | null = null;

function store(): Promise<Store> {
  storePromise ??= load(FILE, { autoSave: 400, defaults: {} });
  return storePromise;
}

const browserStorage: StateStorage = {
  getItem: (k) => {
    try {
      return localStorage.getItem(k);
    } catch {
      return null;
    }
  },
  setItem: (k, v) => {
    try {
      localStorage.setItem(k, v);
    } catch {
      /* private mode: layout simply isn't remembered */
    }
  },
  removeItem: (k) => {
    try {
      localStorage.removeItem(k);
    } catch {
      /* ignore */
    }
  },
};

const tauriStorage: StateStorage = {
  getItem: async (k) => (await (await store()).get<string>(k)) ?? null,
  setItem: async (k, v) => {
    await (await store()).set(k, v);
  },
  removeItem: async (k) => {
    await (await store()).delete(k);
  },
};

export const layoutStorage: StateStorage = isTauri ? tauriStorage : browserStorage;
