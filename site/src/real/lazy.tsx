/**
 * Lazy doors to the real components (Real.tsx). The app's code (dock, widgets,
 * launcher, registry) is most of the site's JavaScript; loading it in its own
 * chunk lets the page's text and layout paint first. Each stand-in keeps the
 * same box, so nothing moves when the real thing arrives.
 *
 * Below the fold, a component mounts only when it comes near the screen, so a
 * phone doesn't spend its first seconds rendering widgets nobody sees yet.
 */
import { lazy, Suspense, useEffect, useState, type ComponentProps, type CSSProperties, type ReactNode } from "react";
import type { StripItem } from "./Real";
import "./kit.css";

// At build time (prerender) the app's code never loads: the stand-ins are rendered,
// and the browser fills them in after it takes over the page.
const SERVER = typeof window === "undefined";
const load = () => (SERVER ? new Promise<never>(() => {}) : import("./Real"));

const LazyHeroDock = lazy(() => load().then((m) => ({ default: m.HeroDock })));
const LazyScope = lazy(() => load().then((m) => ({ default: m.Scope })));
const LazyStrip = lazy(() => load().then((m) => ({ default: m.WidgetStrip })));
const LazyLauncher = lazy(() => load().then((m) => ({ default: m.RealLauncher })));

export type { StripItem };

/** Keeps a Suspense boundary on its fallback until `near` turns true. */
const never = new Promise<never>(() => {});
function Wait(): null {
  throw never;
}

/** True once the element is within ~600 px of the viewport (then stays true). */
function useNear(): [(el: Element | null) => void, boolean] {
  const [el, setEl] = useState<Element | null>(null);
  const [near, setNear] = useState(false);
  useEffect(() => {
    if (!el || near) return;
    const io = new IntersectionObserver((entries) => entries.some((e) => e.isIntersecting) && setNear(true), { rootMargin: "600px 0px" });
    io.observe(el);
    return () => io.disconnect();
  }, [el, near]);
  return [setEl, near];
}

export function HeroDock() {
  // Above the fold: always.
  return (
    <Suspense fallback={null}>
      <LazyHeroDock />
    </Suspense>
  );
}

export function Scope({ children, className = "", style }: { children: ReactNode; className?: string; style?: CSSProperties }) {
  const [ref, near] = useNear();
  return (
    <Suspense
      fallback={
        <div ref={ref} className={"gk " + className} style={style}>
          {children}
        </div>
      }
    >
      {near ? (
        <LazyScope className={className} style={style}>
          {children}
        </LazyScope>
      ) : (
        <Wait />
      )}
    </Suspense>
  );
}

/** Dock height (unit 64 + padding 2×8), or the bare widget height. */
export function WidgetStrip(props: ComponentProps<typeof LazyStrip>) {
  const [ref, near] = useNear();
  const h = (props.bare ? 64 : 80) * (props.zoom ?? 1);
  return <Suspense fallback={<div ref={ref} style={{ height: h }} aria-hidden />}>{near ? <LazyStrip {...props} /> : <Wait />}</Suspense>;
}

export function RealLauncher() {
  const [ref, near] = useNear();
  return (
    <Suspense
      fallback={
        <div ref={ref} style={{ flex: 1, display: "flex" }}>
          <div className="gk-wall gk-wall-warm gk-launch" />
        </div>
      }
    >
      {near ? <LazyLauncher /> : <Wait />}
    </Suspense>
  );
}
