/**
 * The look the visitor picks in Personalize: dock style, theme and accent.
 * Kept on the site side so the page renders without the app's code; the real
 * components (real/Real.tsx) follow it once they have loaded.
 */
import { create } from "zustand";
import type { DockStyle } from "../../src/store/layoutModel";
import { dockStyles, type AccentId } from "../../src/styles/tokens";

export interface Look {
  style: DockStyle;
  /** The theme in effect (the solid styles force theirs). */
  theme: "light" | "dark";
  accent: AccentId;
}

interface LookStore {
  style: DockStyle;
  /** The theme the visitor chose; used by Clear, which follows it. */
  chosen: "light" | "dark";
  accent: AccentId;
  set: (patch: Partial<{ style: DockStyle; theme: "light" | "dark"; accent: AccentId }>) => void;
}

export const useLookStore = create<LookStore>((set) => ({
  style: "clear",
  chosen: "light",
  accent: "blue",
  set: (p) =>
    set((s) => ({
      style: p.style ?? s.style,
      chosen: p.theme ?? s.chosen,
      accent: p.accent ?? s.accent,
    })),
}));

export function lookOf(s: Pick<LookStore, "style" | "chosen" | "accent">): Look {
  return { style: s.style, theme: dockStyles[s.style].theme ?? s.chosen, accent: s.accent };
}

export function useLook(): Look {
  const style = useLookStore((s) => s.style);
  const chosen = useLookStore((s) => s.chosen);
  const accent = useLookStore((s) => s.accent);
  return lookOf({ style, chosen, accent });
}

export const setLook = (patch: Parameters<LookStore["set"]>[0]) => useLookStore.getState().set(patch);
