import { useEffect, useState, useSyncExternalStore } from "react";
import { usePoll } from "../components/widget-kit/usePoll";
import { wallpaperAccents } from "./accentColor";
import { invoke, isTauri } from "./tauri";

/**
 * "Accent from wallpaper" (Settings › Appearance › Color): the accent follows
 * the desktop picture. Rust picks the picture's main vivid colour
 * (src-tauri/src/accent.rs), accentColor.ts makes a light and a dark accent of
 * it that stay readable, and `applyAccent` puts them on :root.
 */

/** Same name as the panel's (components/dock/panels/WallpaperPanel.tsx). */
const WALLPAPER_CHANGED = "glint:wallpaper-changed";
/** Same pace as the Wallpaper Gallery widget, for pictures changed outside Glint (slideshow, Settings). */
const POLL_MS = 60_000;

/** The picture's main colour (`#rrggbb`), via Rust. No source: the desktop picture. */
export const pictureAccent = (source?: string | null) => invoke<string | null>("wallpaper_accent", { source: source ?? null });

/** Short, stable tag for a source, to key the poll by (a data URL is far too long for a key). */
function tag(source: string): string {
  let h = 5381;
  for (let i = 0; i < source.length; i++) h = ((h << 5) + h + source.charCodeAt(i)) | 0;
  return (h >>> 0).toString(36);
}

/**
 * The wallpaper's colour while `enabled`, else null (and null when the
 * picture has no clear colour). The last answer is kept between launches, so
 * the accent is right from the first frame instead of flashing blue first.
 *
 * `source` is any picture (data URL or file path) to take the colour from
 * instead of the desktop picture. Wallpaper Engine plugs in here, in App:
 * `useWallpaperAccent(on, useWallpaperEngine().preview)`.
 */
export function useWallpaperAccent(enabled: boolean, source?: string | null): string | null {
  const key = enabled && isTauri ? `wallpaper-accent${source ? `:${tag(source)}` : ""}` : null;
  const { data, retry } = usePoll(key, () => pictureAccent(source), POLL_MS);
  // A new key (another source) starts empty: keep showing the last colour until it answers.
  const [shown, setShown] = useState<string | null>(() => (key ? (data ?? null) : null));
  useEffect(() => {
    if (!key) setShown(null);
    else if (data !== undefined) setShown(data);
  }, [key, data]);
  // A picture set from Glint: read it now, not on the next tick.
  useEffect(() => {
    if (!retry) return;
    window.addEventListener(WALLPAPER_CHANGED, retry);
    return () => window.removeEventListener(WALLPAPER_CHANGED, retry);
  }, [retry]);
  return key ? shown : null;
}

/* ---- applying it ---- */

/** How long :root keeps the accent transition after a change (see [data-accent-fade] in global.css). */
const FADE_MS = 700;
let fadeTimer: ReturnType<typeof setTimeout> | undefined;
/** What is on screen: an accent id, or the wallpaper colour. Undefined before the first paint. */
let applied: string | undefined;
/** The wallpaper colour in use (null: the user's accent), for Settings. */
let active: string | null = null;
const listeners = new Set<() => void>();

/** Cross-fades the next accent change; Reduce Motion snaps instead. */
function fadeAccent(root: HTMLElement) {
  if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
  root.dataset.accentFade = "";
  clearTimeout(fadeTimer);
  fadeTimer = setTimeout(() => delete root.dataset.accentFade, FADE_MS);
}

/**
 * Puts the accent on :root: the wallpaper's colour when there is one, else
 * the accent picked in Settings (so turning the option off, or a picture
 * without colour, falls back to it). Changes after the first one fade.
 */
export function applyAccent(accent: string, wallpaper: string | null, root: HTMLElement = document.documentElement) {
  const pair = wallpaper ? wallpaperAccents(wallpaper) : null;
  if (pair) {
    root.style.setProperty("--accent-wallpaper-light", pair.light);
    root.style.setProperty("--accent-wallpaper-dark", pair.dark);
  } else {
    root.style.removeProperty("--accent-wallpaper-light");
    root.style.removeProperty("--accent-wallpaper-dark");
  }
  const next = pair ? `wallpaper:${wallpaper}` : accent;
  if (applied !== undefined && applied !== next) fadeAccent(root);
  applied = next;
  root.dataset.accent = pair ? "wallpaper" : accent;
  const now = pair ? wallpaper : null;
  if (now !== active) {
    active = now;
    listeners.forEach((l) => l());
  }
}

const subscribe = (l: () => void) => (listeners.add(l), () => void listeners.delete(l));
const getActive = () => active;

/** The wallpaper colour the accent comes from right now, or null when it is the picked accent. */
export function useActiveWallpaperAccent(): string | null {
  return useSyncExternalStore(subscribe, getActive);
}
