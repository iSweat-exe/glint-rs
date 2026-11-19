import { useState } from "react";
import { Press } from "../../components/widget-kit/tiles/Press";
import { usePoll } from "../../components/widget-kit/usePoll";
import { isTauri, system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import { Mist } from "./Mist";
import s from "./styles.module.css";

export function WallpaperView({ size, src, busy, onNext, still }: { size: SizeKey; src: string | null; busy?: boolean; onNext?: () => void; still?: boolean }) {
  return (
    <Press still={still} className={`surface ${s.root} ${s[size]} ${busy ? s.busy : ""}`} label="Next wallpaper" onClick={onNext}>
      {src ? <img src={src} alt="" draggable={false} /> : <Mist />}
      {size !== "small" && <span className={s.badge}>Picture of the day</span>}
    </Press>
  );
}

export default function Widget({ size }: WidgetProps) {
  const [tick, setTick] = useState(0);
  const [busy, setBusy] = useState(false);
  const { data } = usePoll(isTauri ? `wallpaper:${tick}` : null, () => system.wallpaper(), 60_000);
  const next = () => {
    if (busy) return;
    setBusy(true);
    void system.act("wallpaper-next").finally(() => {
      setBusy(false);
      setTick((t) => t + 1);
    });
  };
  return <WallpaperView size={size} src={data ?? null} busy={busy} onNext={next} />;
}
