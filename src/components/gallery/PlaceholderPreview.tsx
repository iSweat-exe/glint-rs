import { memo } from "react";
import type { WidgetManifest } from "../../widgets/types";
import s from "./Placeholder.module.css";

/**
 * Widgets that are registered but not built yet: pure skeleton UI, no icon,
 * no text (the card's name below says what it is).
 * - small: one rounded tile;
 * - medium: tile + two lines;
 * - large (and wider): tile + two lines, and a block of content on the right.
 */
export const PlaceholderPreview = memo(function PlaceholderPreview({ manifest }: { manifest: WidgetManifest }) {
  const size = manifest.defaultSize;
  if (size === "small") {
    return (
      <div className={`surface ${s.root} ${s.small}`} aria-hidden>
        <span className={`${s.bone} ${s.tile}`} />
      </div>
    );
  }
  return (
    <div className={`surface ${s.root} ${size === "medium" ? s.medium : s.large}`} aria-hidden>
      <span className={`${s.bone} ${s.tile}`} />
      <span className={s.lines}>
        <span className={s.bone} style={{ width: "72%" }} />
        <span className={`${s.bone} ${s.thin}`} style={{ width: "48%" }} />
      </span>
      {size !== "medium" && (
        <span className={s.block}>
          <span className={s.bone} style={{ width: "100%" }} />
          <span className={`${s.bone} ${s.thin}`} style={{ width: "70%" }} />
          <span className={`${s.bone} ${s.thin}`} style={{ width: "86%" }} />
        </span>
      )}
    </div>
  );
});
