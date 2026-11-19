import { motion, type MotionValue } from "motion/react";
import { memo, useEffect, useId, useState } from "react";
import { useLayout } from "../../store/layout";
import { apps, isTauri } from "../../lib/tauri";
import type { AppRef } from "../../store/layoutModel";
import s from "./AppIcon.module.css";

const START = "shell:start";
const cache = new Map<string, Promise<string | null>>();

export function loadIcon(path: string): Promise<string | null> {
  if (!isTauri || path === START) return Promise.resolve(null);
  let p = cache.get(path);
  if (!p) {
    const mine = apps.icon(path).catch(() => null);
    p = mine;
    cache.set(path, mine);
    // No icon yet (shell not ready after login, app just installed): forget
    // the miss so the next mount asks again instead of keeping the letter tile.
    void mine.then((v) => {
      if (v === null && cache.get(path) === mine) cache.delete(path);
    });
  }
  return p;
}

/** Just the picture of an app (folders, tray): no running dot, no skeleton box. */
export function AppImage({ path, name, className }: { path: string; name: string; className?: string }) {
  const [src, setSrc] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    let alive = true;
    void loadIcon(path).then((v) => alive && setSrc(v));
    return () => {
      alive = false;
    };
  }, [path]);
  if (path === START) return <div className={className}><StartTile fill /></div>;
  if (src) return <img className={className} src={src} alt="" draggable={false} />;
  return (
    <div className={className}>
      <div className={s.letterFill}>{src === undefined ? "" : name.trim().charAt(0).toUpperCase() || "?"}</div>
    </div>
  );
}

/** The Windows 11 logo: four panes with Microsoft's light-to-deep blue gradient. */
function StartTile({ fill = false }: { fill?: boolean }) {
  const id = useId();
  return (
    <div className={s.start} style={fill ? { width: "100%", height: "100%" } : undefined}>
      <svg viewBox="0 0 88 88" width="100%" height="100%" aria-hidden>
        <defs>
          <linearGradient id={id} x1="0" y1="0" x2="88" y2="88" gradientUnits="userSpaceOnUse">
            <stop offset="0" stopColor="#52c6ff" />
            <stop offset="0.5" stopColor="#1b8ff2" />
            <stop offset="1" stopColor="#0058c4" />
          </linearGradient>
        </defs>
        <g fill={`url(#${CSS.escape(id)})`}>
          <rect x="0" y="0" width="42" height="42" rx="1.5" />
          <rect x="46" y="0" width="42" height="42" rx="1.5" />
          <rect x="0" y="46" width="42" height="42" rx="1.5" />
          <rect x="46" y="46" width="42" height="42" rx="1.5" />
        </g>
      </svg>
    </div>
  );
}

/** Fallback when the shell has no icon: a neutral tile with the app's initial. */
function LetterTile({ name }: { name: string }) {
  return <div className={s.letter}>{name.trim().charAt(0).toUpperCase() || "?"}</div>;
}

/**
 * App tile in the dock. `scale` (magnification) grows the picture only, from
 * its base edge: the running dot stays put, as on macOS.
 */
export const AppIcon = memo(function AppIcon({ app, running, scale }: { app: AppRef; running: boolean; scale?: MotionValue<number> }) {
  const top = useLayout((l) => l.settings.position === "top");
  const [src, setSrc] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    let alive = true;
    void loadIcon(app.path).then((v) => alive && setSrc(v));
    return () => {
      alive = false;
    };
  }, [app.path]);

  return (
    <div className={s.root}>
      <motion.div className={s.lens} style={{ scale, transformOrigin: top ? "50% 0%" : "50% 100%" }}>
      {app.path === START ? (
        <StartTile />
      ) : src ? (
        <img className={s.img} src={src} alt="" draggable={false} />
      ) : src === null ? (
        <LetterTile name={app.name} />
      ) : (
        <div className={s.skeleton} />
      )}
      </motion.div>
      <span className={`${s.dot} ${running ? s.dotOn : ""}`} />
    </div>
  );
});
