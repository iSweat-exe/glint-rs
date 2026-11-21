import { useEffect } from "react";
import { shell, type ShapeRect } from "./tauri";

/**
 * Tells Rust which rounded rectangles of the window are visible: the window
 * region is clipped to them (clicks elsewhere fall through to the desktop).
 * Measured from layout boxes (no transforms, so spring animations don't
 * shake the region), re-sent whenever an element resizes or the window does.
 * Elements marked `data-shape-bbox` are measured on screen instead (centred
 * with a transform, like the name bubble). The first element is the dock.
 * Re-sent on resize, on window resize, and when an element's style changes
 * (it moved); identical shapes are not re-sent.
 */
export function useShapeSync(
  elements: (HTMLElement | null)[],
  expanded: boolean,
  edge: "bottom" | "top",
  /**
   * Measure once (when the effect runs), then ignore resizes and moves. Set
   * while the dock magnifies: the zone already covers everything the icons
   * reach, so the region needn't follow the bar's width every frame.
   */
  frozen = false,
  /**
   * Hold the first shape back until the page is in its final state (saved
   * layout loaded, fonts ready). Rust shows the window on the first shape, so
   * this is what keeps the default layout or a fallback font from flashing.
   */
  ready = true,
) {
  useEffect(() => {
    if (!ready) return;
    const els = elements.filter((e): e is HTMLElement => !!e);
    let frame = 0;
    let last = "";

    const measure = () => {
      frame = 0;
      const H = window.innerHeight;
      const rects: ShapeRect[] = els.map((el) => {
        let x = 0;
        let y = 0;
        if (el.dataset.shapeBbox !== undefined) {
          const b = el.getBoundingClientRect();
          x = b.left;
          y = b.top;
        } else {
          for (let n: HTMLElement | null = el; n; n = n.offsetParent as HTMLElement | null) {
            x += n.offsetLeft;
            y += n.offsetTop;
          }
        }
        return {
          x,
          bottom: H - (y + el.offsetHeight),
          w: el.offsetWidth,
          h: el.offsetHeight,
          r: Number(el.dataset.shapeRadius ?? 0),
        };
      });
      // Only talk to Rust when something actually changed (style mutations
      // fire on every animation frame, but transforms don't move layout boxes).
      const key = JSON.stringify(rects);
      if (key === last) return;
      last = key;
      void shell.setShape({ expanded, edge, rects });
    };
    const schedule = () => {
      if (!frame) frame = requestAnimationFrame(measure);
    };
    // Frozen only spares the per-frame churn of the magnifying bar and its
    // name bubble. Surfaces marked `data-shape-live` (panels, previews, the
    // launcher) are still followed: one that opens over a magnified dock is
    // first measured before it has been placed, and freezing that first
    // measure left it outside the region (invisible but for the strip it
    // shares with the magnify zone).
    const live = (t: Node) => t instanceof HTMLElement && t.dataset.shapeLive !== undefined;
    const follow = (targets: Node[]) => {
      if (!frozen || targets.some(live)) schedule();
    };

    const ro = new ResizeObserver((entries) => follow(entries.map((e) => e.target)));
    els.forEach((e) => ro.observe(e));
    // An element that moves without resizing (the menu reopened elsewhere, a
    // popover re-anchored) changes only its style: re-measure then too, or the
    // window region would stay where it was and clip it.
    const mo = new MutationObserver((records) => follow(records.map((r) => r.target)));
    els.forEach((e) => mo.observe(e, { attributes: true, attributeFilter: ["style", "class"] }));
    window.addEventListener("resize", schedule);
    schedule();
    return () => {
      ro.disconnect();
      mo.disconnect();
      window.removeEventListener("resize", schedule);
      if (frame) cancelAnimationFrame(frame);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [expanded, edge, frozen, ready, ...elements]);
}
