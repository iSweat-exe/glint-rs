import { useEffect, useRef } from "react";
import { Ring } from "../../components/widget-kit/Ring";
import { Speaker } from "../../components/widget-kit/tiles/icons";
import { SliderCard } from "../../components/widget-kit/tiles/Tiles";
import { editing } from "../../components/widget-kit/tiles/Press";
import type { SizeKey } from "../types";
import s from "./styles.module.css";
import { fmt, messages } from "../../i18n";
import { percent } from "../../i18n/intl";

/** Wheel step (percent) on the small and medium sizes. */
const STEP = 2;

/**
 * Speaker in every size:
 * - small: a ring around the speaker (the volume); the wheel changes it.
 * - medium: the speaker, the volume and a slim bar; the wheel changes it.
 * - large / xlarge: the full slider with the device name.
 * A click outside the slider opens the per-app volume panel.
 */
export function SpeakerView({
  size,
  name,
  value,
  muted,
  onChange,
  still,
}: {
  size: SizeKey;
  name: string;
  /** 0..100 (0 while muted), null = no device. */
  value: number | null;
  muted: boolean;
  onChange?: (v: number) => void;
  still?: boolean;
}) {
  const root = useRef<HTMLDivElement | null>(null);
  const latest = useRef({ value, onChange });
  latest.current = { value, onChange };

  // Native listener: React's wheel handler is passive and can't stop the dock scrolling.
  useEffect(() => {
    const el = root.current;
    if (!el || still || size === "large" || size === "xlarge") return;
    const onWheel = (e: WheelEvent) => {
      const { value: v, onChange: set } = latest.current;
      if (v === null || !set || editing()) return;
      e.preventDefault();
      e.stopPropagation();
      set(Math.max(0, Math.min(100, Math.round(v + (e.deltaY < 0 ? STEP : -STEP)))));
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  }, [size, still]);

  const pct = value === null ? "—" : muted ? messages().audio.muted : percent(value / 100);
  const label = fmt(messages().widgets.scrollVolume, { name, pct });

  if (size === "small") {
    return (
      <div ref={root} className={`surface ${s.small}`} title={label} aria-label={label}>
        <Ring value={value ?? 0} size={44} stroke={4} color={muted ? "var(--c-text-tertiary)" : "var(--sys-blue)"}>
          <span className={s.ringIcon}>
            <Speaker size={16} muted={muted} />
          </span>
        </Ring>
      </div>
    );
  }

  if (size === "medium") {
    return (
      <div ref={root} className={`surface ${s.medium}`} title={label} aria-label={label}>
        <span className={`${s.disc} ${muted ? s.discMuted : ""}`}>
          <Speaker size={15} muted={muted} />
        </span>
        <span className={s.text}>
          <strong className="tnum">{pct}</strong>
          <span className={s.bar}>
            <span style={{ width: `${value ?? 0}%` }} />
          </span>
        </span>
      </div>
    );
  }

  return <SliderCard icon={<Speaker size={13} muted={muted} />} iconRound title={name} value={value} color="var(--sys-blue)" onChange={onChange} still={still} />;
}
