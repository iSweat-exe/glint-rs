import { useMotionValueEvent } from "motion/react";
import { forwardRef, useEffect, useLayoutEffect, useRef, useState } from "react";
import { dockPointer, magnifyLift, useMagnifyMax, useMagnifyZone } from "../../lib/magnify";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import s from "./Popover.module.css";

/** Room above (or below) the bar kept in the window strip for the name bubble. */
export const TIP_ROOM = 44;

/**
 * Name bubble over the hovered app or folder, like the macOS Dock. Measured
 * on screen (`data-shape-bbox`) because it is centred with a transform.
 */
export const DockTip = forwardRef<HTMLDivElement>(function DockTip(_, ref) {
  // Window previews took over this item: they carry the name themselves.
  const tip = useUi((u) => (u.tip && u.previewFor === u.tip.anchorId ? null : u.tip));
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const [x, setX] = useState<number | null>(null);
  const magnifying = useMagnifyZone((z) => z.zone !== null);
  const lift = magnifyLift(useMagnifyMax());
  const frame = useRef(0);

  const measure = () => {
    frame.current = 0;
    if (!tip) return setX(null);
    const el = document.querySelector<HTMLElement>(`[data-anchor="${CSS.escape(tip.anchorId)}"]`);
    const b = el?.getBoundingClientRect();
    setX(b ? Math.round(b.left + b.width / 2) : null);
  };
  useLayoutEffect(measure, [tip]);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  // Magnifying moves the icons with the cursor: the bubble follows its icon.
  useMotionValueEvent(dockPointer, "change", () => {
    if (tip && !frame.current) frame.current = requestAnimationFrame(measure);
  });

  if (!tip || x === null) return null;
  // Above the magnified icon, as on macOS.
  const offset = bar.bottom + bar.height + 8 + (magnifying ? Math.ceil(lift * bar.scale) : 0);
  return (
    <div
      key={tip.anchorId}
      ref={ref}
      className={s.tip}
      // The item's own accessible name already says this: no double reading.
      aria-hidden
      data-shape-bbox
      data-shape-radius={7}
      style={{ left: x, ...(top ? { top: offset } : { bottom: offset }) }}
    >
      {tip.label}
    </div>
  );
});
