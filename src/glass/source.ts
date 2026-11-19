/**
 * The backdrop behind the glass, shared by every glass surface.
 * - Tauri: live capture of the screen under the dock (src-tauri/src/glass.rs).
 * - Browser dev: a generated "fake desktop" with high-frequency detail, which
 *   is also painted as the page background so refraction can be judged.
 */
import { Channel } from "@tauri-apps/api/core";
import { invoke, isTauri } from "../lib/tauri";

export type Backdrop =
  | { kind: "pixels"; width: number; height: number; x: number; y: number; data: Uint8Array }
  | { kind: "canvas"; width: number; height: number; x: number; y: number; canvas: HTMLCanvasElement };

type Listener = (b: Backdrop) => void;

const listeners = new Set<Listener>();
let current: Backdrop | null = null;
let stop: (() => void) | null = null;
/** Capture rate (Settings › Dock › Liquid Glass › Frame rate). */
let fps = 30;

/** Sets the capture rate; a running capture follows it live. */
export function setCaptureFps(next: number) {
  if (next === fps) return;
  fps = next;
  if (stop && isTauri) void invoke("glass_set_fps", { fps }).catch(() => {});
}

function emit(b: Backdrop) {
  current = b;
  for (const l of listeners) l(b);
}

/** Parses a frame from Rust: u32 w, u32 h, i32 x, i32 y, then BGRA pixels. */
export function parseFrame(buf: ArrayBuffer): Backdrop | null {
  if (buf.byteLength < 16) return null;
  const v = new DataView(buf);
  const width = v.getUint32(0, true);
  const height = v.getUint32(4, true);
  if (buf.byteLength < 16 + width * height * 4) return null;
  return {
    kind: "pixels",
    width,
    height,
    x: v.getInt32(8, true),
    y: v.getInt32(12, true),
    data: new Uint8Array(buf, 16, width * height * 4),
  };
}

function startCapture(): () => void {
  const channel = new Channel<ArrayBuffer>();
  channel.onmessage = (buf) => {
    const frame = parseFrame(buf);
    if (frame) emit(frame);
  };
  void invoke("glass_start", { onFrame: channel, fps }).catch((e) =>
    console.warn("[glass] capture unavailable, keeping the plain tint:", e),
  );
  return () => void invoke("glass_stop").catch(() => {});
}

// ---- browser dev backdrop -------------------------------------------------------

let devCanvas: HTMLCanvasElement | null = null;

export function devDesktop(): HTMLCanvasElement {
  const dpr = window.devicePixelRatio || 1;
  const w = Math.round(window.innerWidth * dpr);
  const h = Math.round(window.innerHeight * dpr);
  if (devCanvas && devCanvas.width === w && devCanvas.height === h) return devCanvas;
  devCanvas ??= document.createElement("canvas");
  devCanvas.width = w;
  devCanvas.height = h;
  const g = devCanvas.getContext("2d")!;
  const bg = g.createLinearGradient(0, 0, w, h);
  bg.addColorStop(0, "#0b3d4a");
  bg.addColorStop(0.5, "#1c7a7f");
  bg.addColorStop(1, "#f2a65a");
  g.fillStyle = bg;
  g.fillRect(0, 0, w, h);
  // Diagonal bands and a grid: refraction bends straight lines visibly.
  g.globalAlpha = 0.5;
  for (let i = -h; i < w; i += 70 * dpr) {
    g.fillStyle = i % (140 * dpr) === 0 ? "#ff5e3a" : "#ffd23f";
    g.beginPath();
    g.moveTo(i, h);
    g.lineTo(i + 28 * dpr, h);
    g.lineTo(i + h + 28 * dpr, 0);
    g.lineTo(i + h, 0);
    g.fill();
  }
  g.globalAlpha = 0.35;
  g.strokeStyle = "#ffffff";
  g.lineWidth = dpr;
  for (let x = 0; x < w; x += 24 * dpr) g.strokeRect(x, 0, 0, h);
  for (let y = 0; y < h; y += 24 * dpr) g.strokeRect(0, y, w, 0);
  g.globalAlpha = 1;
  g.fillStyle = "#ffffff";
  g.font = `800 ${96 * dpr}px Inter Variable, sans-serif`;
  g.textAlign = "center";
  g.fillText("Liquid Glass", w / 2, h - 40 * dpr);
  return devCanvas;
}

function startDev(): () => void {
  const push = () => {
    const c = devDesktop();
    emit({ kind: "canvas", canvas: c, width: c.width, height: c.height, x: 0, y: 0 });
  };
  push();
  window.addEventListener("resize", push);
  return () => window.removeEventListener("resize", push);
}

/** Subscribes to backdrop frames; capture runs only while someone listens. */
export function subscribeBackdrop(l: Listener): () => void {
  listeners.add(l);
  if (current) l(current);
  if (listeners.size === 1) stop = isTauri ? startCapture() : startDev();
  return () => {
    listeners.delete(l);
    if (listeners.size === 0) {
      stop?.();
      stop = null;
      current = null;
    }
  };
}
