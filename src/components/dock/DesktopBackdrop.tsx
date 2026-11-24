import { Channel } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { feedDesktop, gpuStatus, stopDesktop, subscribeGpu } from "../../glass/gpu";
import { nativeStatus, nativeWanted, startNative, stopNative, subscribeNative } from "../../glass/native";
import { invoke } from "../../lib/tauri";
import { useLayout } from "../../store/layout";
import { GLASS_FPS_DISPLAY, glassFpsFor } from "../../store/layoutModel";
import s from "./Dock.module.css";
import { log } from "../../lib/log";

/**
 * Header of a frame from Rust (src-tauri/src/glass): u32 width, u32 height,
 * i32 x, i32 y of the whole capture, then u32 x, y, width, height of the part
 * that changed, followed by that part's RGBA pixels.
 */
const HEADER = 32;

/**
 * Capture sessions, increasing even across page reloads. Tauri may deliver
 * glass_start / glass_stop out of order (React's dev double effect sends
 * start, stop, start): Rust only stops the session a stop names and ignores
 * an older start, so the capture can't end up stopped by a stale command.
 */
let lastSession = 0;
const nextSession = () => (lastSession = Math.max(lastSession + 1, Date.now() * 1000));

/**
 * The desktop under the dock, as Rust captures it (only when something behind
 * the glass changes). It goes to the GPU renderer (src/glass/gpu.ts) and,
 * until that renderer has taken over, into a canvas under the page for the
 * SVG filter (a backdrop-filter only sees what the page itself draws).
 *
 * If the GPU renderer fails, the capture keeps running and sends its next
 * frame whole (glass_full_frame), so the canvas the SVG filter needs is
 * complete again. (It used to be stopped and restarted, which could leave it
 * stopped if the two commands crossed.)
 */
export function DesktopBackdrop() {
  // Native first (Rust draws the glass under the page, no frames over IPC);
  // the web capture below takes over if it can't run or fails later.
  const native = useSyncExternalStore(subscribeNative, nativeStatus);
  if (nativeWanted() && native !== "failed") return <NativeBackdrop />;
  return <WebBackdrop />;
}

/** Native glass: starts Rust's capture + renderer, sends nothing per frame. */
function NativeBackdrop() {
  useEffect(() => {
    const session = nextSession();
    void startNative(session, 30);
    return () => stopNative(session);
  }, []);
  const chosen = useLayout((l) => glassFpsFor(l.settings, true));
  const refresh = useRefreshRate();
  const fps = chosen === GLASS_FPS_DISPLAY ? refresh : chosen;
  useEffect(() => void invoke("glass_set_fps", { fps }).catch(() => {}), [fps]);
  return null;
}

function WebBackdrop() {
  const status = useSyncExternalStore(subscribeGpu, gpuStatus);
  const failed = status === "failed";
  useEffect(() => {
    if (failed) void invoke("glass_full_frame").catch(() => {});
  }, [failed]);
  return <Capture gpu={status === "ready"} />;
}

function Capture({ gpu }: { gpu: boolean }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const gpuRef = useRef(gpu);
  gpuRef.current = gpu;

  useEffect(() => {
    const channel = new Channel<ArrayBuffer>();
    // Rust sends the next frame only once this one is handled and acknowledged:
    // frames never queue up (they used to, by the gigabyte, in the app process).
    const ack = () => void invoke("glass_ack").catch(() => {});
    channel.onmessage = (buf) => {
      const c = canvas.current;
      if (!c || buf.byteLength < HEADER) return ack();
      const v = new DataView(buf);
      const u = (o: number) => v.getUint32(o, true);
      const [w, h, x, y] = [u(0), u(4), v.getInt32(8, true), v.getInt32(12, true)];
      const [px, py, pw, ph] = [u(16), u(20), u(24), u(28)];
      if (!w || !h || !pw || !ph || buf.byteLength < HEADER + pw * ph * 4) return ack();
      // Once the GPU draws the glass, the canvas is not needed: skip the CPU copy,
      // so the frame is acknowledged sooner and the next one comes sooner.
      if (!gpuRef.current) {
        const dpr = window.devicePixelRatio || 1;
        if (c.width !== w || c.height !== h) {
          c.width = w;
          c.height = h;
          c.style.width = `${w / dpr}px`;
          c.style.height = `${h / dpr}px`;
        }
        c.style.left = `${x / dpr}px`;
        c.style.top = `${y / dpr}px`;
        c.getContext("2d")?.putImageData(new ImageData(new Uint8ClampedArray(buf, HEADER, pw * ph * 4), pw, ph), px, py);
      }
      feedDesktop(buf, c);
      ack();
    };
    const session = nextSession();
    void invoke("glass_start", { onFrame: channel, fps: 30, session }).catch((e) => log.warn("glass: desktop capture unavailable", e));
    return () => {
      // A frame still on its way for this stopped session: just release Rust's
      // one-frame gate (IN_FLIGHT), or the next session would wait for it.
      channel.onmessage = () => ack();
      stopDesktop();
      void invoke("glass_stop", { session }).catch(() => {});
    };
  }, []);

  // The rate is a cap: Rust captures when Windows has a new frame behind the
  // glass, and sleeps (for free) while nothing changes. Auto follows the
  // screen's refresh rate when the GPU draws the glass.
  const chosen = useLayout((l) => glassFpsFor(l.settings, gpu));
  const refresh = useRefreshRate();
  // "Display" is sent as the measured rate, never as Rust's VSync mode: that one
  // waits on DwmFlush, which blocks while nothing on screen is redrawn, and the
  // capture would stall (no frames, no glass).
  const fps = chosen === GLASS_FPS_DISPLAY ? refresh : chosen;
  useEffect(() => void invoke("glass_set_fps", { fps }).catch(() => {}), [fps]);

  return <canvas ref={canvas} className={s.desktop} style={gpu ? { visibility: "hidden" } : undefined} aria-hidden />;
}

/**
 * The screen's refresh rate, measured from animation frames (60, 120, 144…).
 * 60 until measured; measured again when the window changes screens.
 */
function useRefreshRate(): number {
  const [hz, setHz] = useState(60);
  useEffect(() => {
    let raf = 0;
    let last = 0;
    const gaps: number[] = [];
    const measure = (t: number) => {
      if (last) gaps.push(t - last);
      last = t;
      if (gaps.length < 40) {
        raf = requestAnimationFrame(measure);
        return;
      }
      gaps.sort((a, b) => a - b);
      const median = gaps[gaps.length >> 1] ?? 16.7;
      // Snap to a common rate, within 240 (Rust's cap).
      const raw = 1000 / median;
      const common = [60, 75, 90, 100, 120, 144, 165, 180, 240];
      const snapped = common.reduce((a, b) => (Math.abs(b - raw) < Math.abs(a - raw) ? b : a), 60);
      setHz(Math.min(240, snapped));
    };
    const start = () => {
      cancelAnimationFrame(raf);
      last = 0;
      gaps.length = 0;
      raf = requestAnimationFrame(measure);
    };
    start();
    const mq = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    mq.addEventListener("change", start);
    return () => {
      cancelAnimationFrame(raf);
      mq.removeEventListener("change", start);
    };
  }, []);
  return hz;
}
