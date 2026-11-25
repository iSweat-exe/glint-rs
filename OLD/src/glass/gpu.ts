/**
 * Clear Glass on the GPU (WebGPU). One device and one texture of the desktop
 * behind the dock, shared by every glass surface; each surface has its own
 * canvas and draws GLASS_WGSL over that texture.
 *
 * Reliability first: the SVG filter (components/dock/LiquidGlass.tsx) stays
 * the fallback. The GPU path only takes over once a desktop frame is on the
 * GPU, and hands back for good if anything fails (no WebGPU, no adapter,
 * device lost, a validation error). Outside Tauri there is no desktop
 * capture, so the browser preview and the landing page keep the SVG filter.
 */
import { displacementProfile, SURFACES, type GlassLook } from "./liquid";
import { GLASS_WGSL, UNIFORM_FLOATS } from "./shader";
import { log } from "../lib/log";

export type GpuStatus = "off" | "starting" | "ready" | "failed";

/** Optional look settings that only the GPU renderer has. */
export interface GpuLook extends GlassLook {
  /** Relative spread of red and blue at the rim (0 = none). */
  dispersion?: number;
}

/** Spread used when a look doesn't set one: a thin colour fringe on the rim. */
const DEFAULT_DISPERSION = 0.06;

/** The capture header from Rust (src-tauri/src/glass): see DesktopBackdrop. */
const HEADER = 32;

interface Gpu {
  device: GPUDevice;
  format: GPUTextureFormat;
  pipeline: GPURenderPipeline;
  sampler: GPUSampler;
}

let gpu: Gpu | null = null;
let status: GpuStatus = "off";
const listeners = new Set<() => void>();

let desktop: GPUTexture | null = null;
/** Capture origin relative to the window client area, device pixels. */
let origin = { x: 0, y: 0 };
/** Bumped on every desktop update, so surfaces know to redraw. */
let version = 0;

function setStatus(s: GpuStatus) {
  if (status === s) return;
  status = s;
  listeners.forEach((l) => l());
}

export const gpuStatus = () => status;
/** Why the GPU renderer stopped, if it did (shown in Settings). */
let failure = "";
export const gpuFailure = () => failure;
export function subscribeGpu(l: () => void): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}

/** Gives up on the GPU path for this session; the SVG filter takes over. */
function fail(why: unknown) {
  log.warn("glass: GPU renderer off, back to the SVG filter", why);
  failure = why instanceof Error ? why.message : String(why);
  desktop?.destroy();
  desktop = null;
  gpu = null;
  setStatus("failed");
}

async function start(): Promise<void> {
  setStatus("starting");
  try {
    if (!("gpu" in navigator) || !navigator.gpu) throw new Error("WebGPU is not available");
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: "low-power" });
    if (!adapter) throw new Error("no GPU adapter");
    const device = await adapter.requestDevice();
    void device.lost.then((info) => fail(`device lost: ${info.message}`));
    device.addEventListener("uncapturederror", (e) => fail((e as GPUUncapturedErrorEvent).error.message));
    const format = navigator.gpu.getPreferredCanvasFormat();
    const module = device.createShaderModule({ code: GLASS_WGSL });
    const info = await module.getCompilationInfo();
    const errors = info.messages.filter((m) => m.type === "error");
    if (errors.length) throw new Error(errors.map((m) => `${m.lineNum}:${m.linePos} ${m.message}`).join("; "));
    const pipeline = await device.createRenderPipelineAsync({
      layout: "auto",
      vertex: { module, entryPoint: "vs" },
      fragment: { module, entryPoint: "fs", targets: [{ format }] },
      primitive: { topology: "triangle-list" },
    });
    const sampler = device.createSampler({ magFilter: "linear", minFilter: "linear", addressModeU: "clamp-to-edge", addressModeV: "clamp-to-edge" });
    gpu = { device, format, pipeline, sampler };
    // "ready" waits for the first desktop frame (feedDesktop).
  } catch (e) {
    fail(e);
  }
}

/**
 * A frame from the desktop capture. Only the part that changed is uploaded.
 * A new texture (first frame, new size) needs the whole picture: Rust sends
 * it whole after a change of size; otherwise (the frame that switches to the
 * GPU) it comes from DesktopBackdrop's canvas, which is complete until then.
 * The glass is redrawn right away, not at the next animation frame.
 */
export function feedDesktop(buf: ArrayBuffer, canvas: HTMLCanvasElement): void {
  if (status === "failed") return;
  if (status === "off") {
    void start();
    return;
  }
  if (!gpu || buf.byteLength < HEADER) return;
  const v = new DataView(buf);
  const u = (o: number) => v.getUint32(o, true);
  const [w, h] = [u(0), u(4)];
  const [px, py, pw, ph] = [u(16), u(20), u(24), u(28)];
  if (!w || !h) return;
  try {
    origin = { x: v.getInt32(8, true), y: v.getInt32(12, true) };
    if (!desktop || desktop.width !== w || desktop.height !== h) {
      desktop?.destroy();
      desktop = gpu.device.createTexture({
        size: [w, h],
        format: "rgba8unorm",
        usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT,
      });
      const whole = px === 0 && py === 0 && pw === w && ph === h && buf.byteLength >= HEADER + w * h * 4;
      if (whole) gpu.device.queue.writeTexture({ texture: desktop }, buf, { offset: HEADER, bytesPerRow: w * 4, rowsPerImage: h }, [w, h]);
      else gpu.device.queue.copyExternalImageToTexture({ source: canvas }, { texture: desktop }, [w, h]);
      surfaces.forEach((s) => (s.bind = null));
    } else if (pw && ph && buf.byteLength >= HEADER + pw * ph * 4) {
      gpu.device.queue.writeTexture({ texture: desktop, origin: [px, py] }, buf, { offset: HEADER, bytesPerRow: pw * 4, rowsPerImage: ph }, [pw, ph]);
    }
    version++;
    setStatus("ready");
    drawNow();
  } catch (e) {
    fail(e);
  }
}

/** The capture stopped (DesktopBackdrop unmounted): surfaces go back to SVG. */
export function stopDesktop(): void {
  desktop?.destroy();
  desktop = null;
  if (status === "ready") setStatus(gpu ? "starting" : "off");
}

/* ───────── Surfaces ───────── */

interface Surface {
  canvas: HTMLCanvasElement;
  ctx: GPUCanvasContext | null;
  radius: number;
  look: GpuLook;
  profile: Float32Array;
  uniforms: GPUBuffer | null;
  bind: GPUBindGroup | null;
  /** What was drawn last, to skip frames where nothing changed. */
  drawn: string;
}

const surfaces = new Set<Surface>();
let frame = 0;

function profileOf(look: GpuLook): Float32Array {
  return Float32Array.from(displacementProfile(look.floor, look.height, SURFACES[look.surface], look.ior, 128));
}

export interface SurfaceHandle {
  /** New radius or look (a Settings slider): redrawn on the next frame. */
  update(radius: number, look: GpuLook): void;
  stop(): void;
}

/**
 * Draws a glass surface into `canvas` while the GPU path is ready. The canvas
 * must sit exactly over the surface.
 */
export function attachSurface(canvas: HTMLCanvasElement, radius: number, look: GpuLook): SurfaceHandle {
  const s: Surface = { canvas, ctx: null, radius, look, profile: profileOf(look), uniforms: null, bind: null, drawn: "" };
  surfaces.add(s);
  schedule();
  return {
    update(r, l) {
      if (l !== s.look) s.profile = profileOf(l);
      s.radius = r;
      s.look = l;
      s.drawn = "";
      schedule();
    },
    stop() {
      surfaces.delete(s);
      s.uniforms?.destroy();
      s.ctx?.unconfigure();
    },
  };
}

/** Surfaces move (magnification, animations): keep drawing while any exists. */
function schedule() {
  if (!frame && surfaces.size) frame = requestAnimationFrame(tick);
}

/** A new desktop frame: draw it now (it shows at the next composition) and keep the loop going. */
function drawNow() {
  if (frame) cancelAnimationFrame(frame);
  frame = 0;
  tick();
}

function tick() {
  frame = 0;
  if (status !== "ready" || !gpu || !desktop) return;
  try {
    for (const s of surfaces) draw(gpu, desktop, s);
  } catch (e) {
    fail(e);
    return;
  }
  schedule();
}

function draw(g: Gpu, tex: GPUTexture, s: Surface) {
  const rect = s.canvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  const w = Math.max(1, Math.round(rect.width * dpr));
  const h = Math.max(1, Math.round(rect.height * dpr));
  const ox = rect.left * dpr - origin.x;
  const oy = rect.top * dpr - origin.y;
  const key = `${version}|${w}x${h}|${ox.toFixed(1)},${oy.toFixed(1)}|${dpr}`;
  if (key === s.drawn) return;

  if (s.canvas.width !== w || s.canvas.height !== h) {
    s.canvas.width = w;
    s.canvas.height = h;
  }
  if (!s.ctx) {
    s.ctx = s.canvas.getContext("webgpu");
    if (!s.ctx) throw new Error("no webgpu canvas context");
    s.ctx.configure({ device: g.device, format: g.format, alphaMode: "premultiplied" });
  }
  if (!s.uniforms) s.uniforms = g.device.createBuffer({ size: UNIFORM_FLOATS * 4, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
  if (!s.bind) {
    s.bind = g.device.createBindGroup({
      layout: g.pipeline.getBindGroupLayout(0),
      entries: [
        { binding: 0, resource: { buffer: s.uniforms } },
        { binding: 1, resource: tex.createView() },
        { binding: 2, resource: g.sampler },
      ],
    });
  }

  const look = s.look;
  const data = new Float32Array(UNIFORM_FLOATS);
  data.set([ox, oy, w, h, tex.width, tex.height]);
  data[6] = s.radius * dpr;
  data[7] = look.bezel * dpr;
  // feDisplacementMap moves by scale x (channel - 0.5): half the profile, at the filter's refraction level.
  data[8] = look.refraction * 0.5 * dpr;
  data[9] = look.dispersion ?? DEFAULT_DISPERSION;
  data[10] = look.blur * 2 * dpr;
  data[11] = look.specularOpacity;
  data[12] = look.specularSaturation;
  data[13] = dpr;
  data[14] = Math.cos(look.lightAngle);
  data[15] = Math.sin(look.lightAngle);
  data.set(s.profile, 16);
  g.device.queue.writeBuffer(s.uniforms, 0, data);

  const enc = g.device.createCommandEncoder();
  const pass = enc.beginRenderPass({
    colorAttachments: [{ view: s.ctx.getCurrentTexture().createView(), loadOp: "clear", storeOp: "store", clearValue: { r: 0, g: 0, b: 0, a: 0 } }],
  });
  pass.setPipeline(g.pipeline);
  pass.setBindGroup(0, s.bind);
  pass.draw(3);
  pass.end();
  g.device.queue.submit([enc.finish()]);
  s.drawn = key;
}
