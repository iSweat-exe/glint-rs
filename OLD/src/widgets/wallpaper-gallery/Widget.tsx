import { useEffect, useState } from "react";
import { Press } from "../../components/widget-kit/tiles/Press";
import { forgetPoll, usePoll } from "../../components/widget-kit/usePoll";
import { isTauri, system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";

/** Same name as the panel's (components/dock/panels/WallpaperPanel.tsx). */
const WALLPAPER_CHANGED = "glint:wallpaper-changed";
import { Mist } from "./Mist";
import s from "./styles.module.css";
import { messages } from "../../i18n";
import { useWallpaperEngine } from "./useWallpaperEngine";

export function WallpaperView({
  size,
  src,
  busy,
  onNext,
  still,
  badge = messages().wallpaper.ofTheDay,
}: {
  size: SizeKey;
  src: string | null;
  busy?: boolean;
  onNext?: () => void;
  still?: boolean;
  badge?: string;
}) {
  return (
    <Press still={still} className={`surface ${s.root} ${s[size]} ${busy ? s.busy : ""}`} label={messages().widgets.wallpaperGallery} onClick={onNext}>
      {src ? <img src={src} alt="" draggable={false} /> : <Mist />}
      {size !== "small" && <span className={s.badge}>{badge}</span>}
    </Press>
  );
}

export default function Widget({ size }: WidgetProps) {
  const [tick, setTick] = useState(0);
  const { data } = usePoll(isTauri ? `wallpaper:${tick}` : null, () => system.wallpaper(), 60_000);
  // A new picture (from here or the panel): fetch it under the next key, drop the old one.
  const refresh = () =>
    setTick((t) => {
      forgetPoll(`wallpaper:${t}`);
      return t + 1;
    });
  useEffect(() => {
    window.addEventListener(WALLPAPER_CHANGED, refresh);
    return () => window.removeEventListener(WALLPAPER_CHANGED, refresh);
  }, []);
  // While Wallpaper Engine runs, its wallpaper is what's on the desktop.
  const { engine, preview } = useWallpaperEngine();
  // A click opens the panel (pick from the last eight days), so the tile is not a button.
  if (engine) return <WallpaperView size={size} src={preview} badge="Wallpaper Engine" />;
  return <WallpaperView size={size} src={data ?? null} />;
}
