import { memo, useLayoutEffect, useRef, useState } from "react";

/**
 * Outline of the parent card that "burns down" with time: a full ring at
 * `progress` 1, nothing at 0. It starts at the top centre and the remaining
 * stroke retracts counter-clockwise, over a faint track of what was consumed.
 * The parent must be `position: relative`; its border-radius is followed.
 */
export const ProgressBorder = memo(function ProgressBorder({ progress, width = 2 }: { progress: number; width?: number }) {
  const ref = useRef<SVGSVGElement>(null);
  const [box, setBox] = useState<{ w: number; h: number; r: number } | null>(null);

  useLayoutEffect(() => {
    const host = ref.current?.parentElement;
    if (!host) return;
    const measure = () => {
      const r = parseFloat(getComputedStyle(host).borderTopLeftRadius) || 0;
      setBox({ w: host.clientWidth, h: host.clientHeight, r });
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(host);
    return () => ro.disconnect();
  }, []);

  const p = Math.min(1, Math.max(0, progress));
  let d = "";
  if (box && box.w > 0 && box.h > 0) {
    const i = width / 2;
    const w = box.w - i;
    const h = box.h - i;
    const r = Math.max(0, Math.min(box.r - i, (w - i) / 2, (h - i) / 2));
    const mid = box.w / 2;
    d = [
      `M${mid} ${i}`,
      `H${w - r}`,
      `A${r} ${r} 0 0 1 ${w} ${i + r}`,
      `V${h - r}`,
      `A${r} ${r} 0 0 1 ${w - r} ${h}`,
      `H${i + r}`,
      `A${r} ${r} 0 0 1 ${i} ${h - r}`,
      `V${i + r}`,
      `A${r} ${r} 0 0 1 ${i + r} ${i}`,
      `Z`,
    ].join(" ");
  }

  return (
    <svg
      ref={ref}
      aria-hidden
      width="100%"
      height="100%"
      style={{ position: "absolute", inset: 0, pointerEvents: "none", overflow: "visible" }}
    >
      {d && (
        <>
          <path d={d} fill="none" stroke="var(--accent, var(--c-accent))" strokeOpacity={0.18} strokeWidth={width} />
          <path
            d={d}
            fill="none"
            stroke="var(--accent, var(--c-accent))"
            strokeWidth={width}
            strokeLinecap="round"
            pathLength={1}
            strokeDasharray={`${p} 1`}
            style={{ opacity: p > 0 ? 1 : 0, transition: "stroke-dasharray 0.3s linear, opacity 0.2s" }}
          />
        </>
      )}
    </svg>
  );
});
