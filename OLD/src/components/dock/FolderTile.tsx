import { motion, type MotionValue } from "motion/react";
import { memo } from "react";
import { useLayout } from "../../store/layout";
import type { FolderItem } from "../../store/layoutModel";
import { AppImage } from "./AppIcon";
import s from "./Popover.module.css";

/** Dock tile of a folder: its first four apps in a 2×2 grid on a frosted squircle. */
export const FolderTile = memo(function FolderTile({ folder, open, scale }: { folder: FolderItem; open: boolean; scale?: MotionValue<number> }) {
  const shown = folder.apps.slice(0, 4);
  const top = useLayout((l) => l.settings.position === "top");
  return (
    <div className={s.folderRoot}>
      <motion.div className={`${s.folderTile} ${open ? s.folderOpen : ""}`} style={{ scale, transformOrigin: top ? "50% 0%" : "50% 100%" }}>
        {shown.map((a, i) => (
          <AppImage key={`${a.path}-${i}`} path={a.path} name={a.name} className={s.folderMini} />
        ))}
        {shown.length === 0 && (
          <svg className={s.folderEmpty} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
            <path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" />
          </svg>
        )}
      </motion.div>
    </div>
  );
});
