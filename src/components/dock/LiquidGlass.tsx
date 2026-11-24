import { useEffect, useId, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import { attachSurface, gpuStatus, subscribeGpu, type SurfaceHandle } from "../../glass/gpu";
import { glassMaps, type GlassLook, type GlassMaps } from "../../glass/liquid";
import { nativeStatus, registerSurface, setNativeLook, subscribeNative, type NativeSurfaceHandle } from "../../glass/native";
import s from "./Dock.module.css";

/** A size settles for this long before its maps are rebuilt (they walk every pixel). */
const SETTLE_MS = 120;

/**
 * The article's filter, as its demos build it: blur the backdrop, refract it
 * through the displacement map, then lay a saturated copy of the refracted
 * backdrop on the rim (specular map as the mask), and the rim light itself,
 * faded to the specular opacity, over everything.
 */
function GlassFilter({ id, width, height, maps, look }: { id: string; width: number; height: number; maps: GlassMaps; look: GlassLook }) {
  return (
    <svg className={s.liquidDefs} colorInterpolationFilters="sRGB" aria-hidden>
      <defs>
        <filter id={id}>
          <feGaussianBlur in="SourceGraphic" stdDeviation={look.blur} result="blurred_source" />
          <feImage href={maps.displacement} x={0} y={0} width={width} height={height} result="displacement_map" />
          <feDisplacementMap in="blurred_source" in2="displacement_map" scale={maps.scale} xChannelSelector="R" yChannelSelector="G" result="displaced" />
          <feColorMatrix in="displaced" type="saturate" values={String(look.specularSaturation)} result="displaced_saturated" />
          <feImage href={maps.specular} x={0} y={0} width={width} height={height} result="specular_layer" />
          <feComposite in="displaced_saturated" in2="specular_layer" operator="in" result="specular_saturated" />
          <feComponentTransfer in="specular_layer" result="specular_faded">
            <feFuncA type="linear" slope={look.specularOpacity} />
          </feComponentTransfer>
          <feBlend in="specular_saturated" in2="displaced" mode="normal" result="withSaturation" />
          <feBlend in="specular_faded" in2="withSaturation" mode="normal" />
        </filter>
      </defs>
    </svg>
  );
}

/**
 * A glass surface. In the app, once the desktop capture is on the GPU, it is
 * drawn by WebGPU (src/glass/gpu.ts): per pixel, with dispersion, every frame.
 * Otherwise (no WebGPU, browser preview, landing page, or a GPU failure) it
 * is the SVG filter below.
 */
export function LiquidGlass({ radius, look }: { radius: number; look: GlassLook }) {
  const native = useSyncExternalStore(subscribeNative, nativeStatus, () => "off" as const) === "ready";
  const gpu = useSyncExternalStore(subscribeGpu, gpuStatus, () => "off" as const) === "ready";
  if (native) return <NativeGlass radius={radius} look={look} />;
  return gpu ? <GpuGlass radius={radius} look={look} /> : <SvgGlass radius={radius} look={look} />;
}

/**
 * The native glass (src/glass/native.ts): Rust draws it under the page, so
 * only the tint layer is here; its place goes to Rust when it moves.
 */
function NativeGlass({ radius, look }: { radius: number; look: GlassLook }) {
  const el = useRef<HTMLDivElement>(null);
  const handle = useRef<NativeSurfaceHandle | null>(null);
  const latest = useRef(radius);
  latest.current = radius;
  useEffect(() => {
    if (!el.current) return;
    const h = registerSurface(el.current, latest.current);
    handle.current = h;
    return () => {
      h.stop();
      handle.current = null;
    };
  }, []);
  useEffect(() => handle.current?.update(radius), [radius]);
  useEffect(() => setNativeLook(look), [look]);
  return <div ref={el} className={`${s.glass} ${s.liquid}`} aria-hidden data-glass="" />;
}

/** The GPU glass: its canvas sits under the tint layer, which keeps its colour, stroke and shadow. */
function GpuGlass({ radius, look }: { radius: number; look: GlassLook }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const handle = useRef<SurfaceHandle | null>(null);
  const latest = useRef({ radius, look });
  latest.current = { radius, look };
  useEffect(() => {
    if (!canvas.current) return;
    const h = attachSurface(canvas.current, latest.current.radius, latest.current.look);
    handle.current = h;
    return () => {
      h.stop();
      handle.current = null;
    };
  }, []);
  // A slider moving: same surface, new uniforms.
  useEffect(() => handle.current?.update(radius, look), [radius, look]);
  return (
    <>
      <canvas ref={canvas} className={s.gpuGlass} aria-hidden data-glass="" />
      <div className={`${s.glass} ${s.liquid}`} aria-hidden data-glass="" />
    </>
  );
}

/**
 * The SVG glass: the tint, refracting what is behind it through the filter
 * (backdrop-filter, Chromium only, which WebView2 is). The maps are built for
 * the surface's exact size, as the article requires.
 */
function SvgGlass({ radius, look }: { radius: number; look: GlassLook }) {
  const id = `lg${useId().replace(/:/g, "")}`;
  const el = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<{ w: number; h: number } | null>(null);
  const [maps, setMaps] = useState<{ w: number; h: number; maps: GlassMaps } | null>(null);

  useLayoutEffect(() => {
    const node = el.current;
    if (!node) return;
    const read = () => {
      const w = Math.round(node.offsetWidth);
      const h = Math.round(node.offsetHeight);
      setSize((p) => (p && p.w === w && p.h === h ? p : { w, h }));
    };
    read();
    const ro = new ResizeObserver(read);
    ro.observe(node);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    if (!size || size.w < 2 || size.h < 2) return;
    const build = () => setMaps({ ...size, maps: glassMaps(size.w, size.h, radius, look, window.devicePixelRatio || 1) });
    // First size: at once. Later ones (resizes, magnification): once they settle.
    if (!maps) return build();
    const t = setTimeout(build, SETTLE_MS);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [size, radius, look]);

  return (
    <>
      <div ref={el} className={`${s.glass} ${s.liquid}`} style={maps ? { backdropFilter: `url(#${id})` } : undefined} aria-hidden data-glass="" />
      {maps && <GlassFilter id={id} width={maps.w} height={maps.h} maps={maps.maps} look={look} />}
    </>
  );
}
