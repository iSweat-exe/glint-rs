/**
 * Native Clear Glass (experimental): the glass is drawn by Rust, on the GPU,
 * in a DirectComposition layer under the page (src-tauri/src/glass/native.rs).
 * No desktop pixels come to the page any more; it only tells Rust where its
 * glass surfaces are (when they move) and the look (when it changes).
 *
 * Order of preference: native, then WebGPU (gpu.ts), then the SVG filter.
 * `localStorage["glint.glass.native"] = "0"` turns the native path off.
 */
import { displacementProfile, SURFACES } from "./liquid";
import type { GpuLook } from "./gpu";
import { invoke, isTauri, listen } from "../lib/tauri";
import { log } from "../lib/log";

export type NativeStatus = "off" | "starting" | "ready" | "failed";

let status: NativeStatus = "off";
let failure = "";
const listeners = new Set<() => void>();

function setStatus(s: NativeStatus) {
  if (status === s) return;
  status = s;
  listeners.forEach((l) => l());
  if (s === "ready") schedule();
}

export const nativeStatus = () => status;
export const nativeFailure = () => failure;
export function subscribeNative(l: () => void): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}

/** The native path is tried in the app, unless turned off. */
export function nativeWanted(): boolean {
  if (!isTauri) return false;
  try {
    return localStorage.getItem("glint.glass.native") !== "0";
  } catch {
    return true;
  }
}

/** Gives up on the native path for this session: the WebGPU path takes over. */
function fail(why: unknown) {
  failure = why instanceof Error ? why.message : String(why);
  log.warn("glass: native renderer off, back to WebGPU", why);
  setStatus("failed");
}

if (isTauri) void listen<string>("glass://native-failed", fail);

/**
 * The capture session the page wants now. Answers for older sessions (React's
 * dev double effect starts, stops and starts again) are ignored: a late "ok"
 * for a replaced session used to turn a failed native path "ready" again,
 * which restarted it in a loop.
 */
let current = 0;

/** Starts the native capture + renderer for this capture session. */
export async function startNative(session: number, fps: number): Promise<void> {
  if (status === "failed") return;
  current = session;
  setStatus("starting");
  try {
    await invoke("glass_native_start", { fps, session });
    if (session !== current || status !== "starting") return;
    lastLook = "";
    lastSent = "";
    setStatus("ready");
  } catch (e) {
    if (session === current) fail(e);
  }
}

export function stopNative(session: number): void {
  void invoke("glass_stop", { session }).catch(() => {});
  if (session !== current) return;
  current = 0;
  if (status !== "failed") setStatus("off");
}

/* ───────── Look ───────── */

let lastLook = "";
let pendingLook: GpuLook | null = null;

/** Sends the look when it changed (a Settings slider). */
export function setNativeLook(look: GpuLook): void {
  pendingLook = look;
  if (status !== "ready") return;
  const key = JSON.stringify(look);
  if (key === lastLook) return;
  lastLook = key;
  void invoke("glass_native_look", {
    look: {
      bezel: look.bezel,
      refraction: look.refraction,
      dispersion: look.dispersion ?? 0.06,
      blur: look.blur,
      specularOpacity: look.specularOpacity,
      specularSaturation: look.specularSaturation,
      lightAngle: look.lightAngle,
      profile: displacementProfile(look.floor, look.height, SURFACES[look.surface], look.ior, 128),
    },
  }).catch(fail);
}

/* ───────── Surfaces ───────── */

interface Entry {
  radius: number;
}

const surfaces = new Map<HTMLElement, Entry>();
let frame = 0;
let lastSent = "";

export interface NativeSurfaceHandle {
  update(radius: number): void;
  stop(): void;
}

/** A glass surface whose glass Rust draws: `el` is its tint layer, exactly over it. */
export function registerSurface(el: HTMLElement, radius: number): NativeSurfaceHandle {
  const entry: Entry = { radius };
  surfaces.set(el, entry);
  schedule();
  return {
    update(r) {
      entry.radius = r;
    },
    stop() {
      surfaces.delete(el);
      // The last surface gone: tell Rust to draw nothing.
      if (!surfaces.size) send();
    },
  };
}

/** CSS opacity of the element and every ancestor (popovers fade in and out). */
function opacityOf(el: HTMLElement): number {
  let o = 1;
  for (let n: Element | null = el; n && n !== document.documentElement; n = n.parentElement) {
    const v = parseFloat(getComputedStyle(n).opacity);
    if (!Number.isNaN(v)) o *= v;
    if (o <= 0) return 0;
  }
  return o;
}

/**
 * Reads every surface's place, once per animation frame while any exists
 * (magnification and motion move them without resizing), and sends the
 * list to Rust only when it changed: a few dozen bytes, not a frame.
 */
function send() {
  const dpr = window.devicePixelRatio || 1;
  const list = [...surfaces.entries()]
    // Document order: later surfaces (popovers) draw over earlier ones.
    .sort(([a], [b]) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1))
    .map(([el, e]) => {
      const r = el.getBoundingClientRect();
      // A transformed surface (magnified) scales its corners too.
      const scale = el.offsetWidth ? r.width / el.offsetWidth : 1;
      return { x: r.left, y: r.top, w: r.width, h: r.height, r: e.radius * scale, opacity: opacityOf(el) };
    })
    .filter((s) => s.w > 0 && s.h > 0);
  const key = `${dpr}|${list.map((s) => `${s.x.toFixed(2)},${s.y.toFixed(2)},${s.w.toFixed(2)},${s.h.toFixed(2)},${s.r.toFixed(2)},${s.opacity.toFixed(3)}`).join(";")}`;
  if (key === lastSent) return;
  lastSent = key;
  void invoke("glass_native_surfaces", { surfaces: list, dpr }).catch(fail);
}

function schedule() {
  if (!frame && surfaces.size && status === "ready") frame = requestAnimationFrame(tick);
}

function tick() {
  frame = 0;
  if (status !== "ready") return;
  if (pendingLook) setNativeLook(pendingLook);
  send();
  schedule();
}
