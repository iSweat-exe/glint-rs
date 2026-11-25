import { useEffect, useRef, type CSSProperties } from "react";
import { stateText, type HomeDevice } from "../../components/widget-kit/home/api";
import { DeviceIcon, House, onColor, onInk } from "../../components/widget-kit/home/icons";
import { StaleMark } from "../../components/widget-kit/Freshness";
import { editing, Press } from "../../components/widget-kit/tiles/Press";
import { fmt, useStrings } from "../../i18n";
import type { SizeKey } from "../types";
import { ui } from "./i18n";
import s from "./styles.module.css";

/** Devices shown per size: about one per grid unit. */
export const SLOTS: Record<SizeKey, number> = { small: 1, medium: 2, large: 3, xlarge: 5 };

/** A chosen device the service no longer lists (renamed, removed). */
export type Slot = HomeDevice | { id: string; missing: true };

const STEP = 10;

/**
 * One cell per device: a round button (switches it), the name and the state.
 * Scrolling over a dimmable light changes its brightness. A click anywhere
 * else opens the panel (the dock does that for widgets with a panel).
 */
export function HomeTiles({
  devices,
  still,
  onToggle,
  onBrightness,
  updatedAt,
  error,
}: {
  devices: Slot[];
  still?: boolean;
  onToggle?: (d: HomeDevice) => void;
  onBrightness?: (d: HomeDevice, value: number) => void;
  updatedAt?: number;
  error?: string | null;
}) {
  return (
    <div className={`surface ${s.root}`}>
      <StaleMark updatedAt={updatedAt} error={error} />
      {devices.map((d) => (
        <Cell key={d.id} slot={d} still={still} onToggle={onToggle} onBrightness={onBrightness} />
      ))}
    </div>
  );
}

function Cell({ slot, still, onToggle, onBrightness }: { slot: Slot; still?: boolean; onToggle?: (d: HomeDevice) => void; onBrightness?: (d: HomeDevice, value: number) => void }) {
  const root = useRef<HTMLDivElement | null>(null);
  const t = useStrings(ui);
  const latest = useRef({ slot, onBrightness });
  latest.current = { slot, onBrightness };
  const dimmable = !("missing" in slot) && slot.dimmable && slot.controllable && slot.reachable;

  // Native listener: React's wheel handler is passive and can't stop the dock scrolling.
  useEffect(() => {
    const el = root.current;
    if (!el || still || !dimmable) return;
    const onWheel = (e: WheelEvent) => {
      const { slot: d, onBrightness: set } = latest.current;
      if ("missing" in d || !set || editing()) return;
      e.preventDefault();
      e.stopPropagation();
      const now = d.on ? (d.brightness ?? 100) : 0;
      set(d, Math.max(0, Math.min(100, now + (e.deltaY < 0 ? STEP : -STEP))));
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  }, [still, dimmable]);

  if ("missing" in slot) {
    return (
      <div className={`${s.cell} ${s.dim}`} title={t.gone}>
        <span className={s.disc}>
          <House size={16} />
        </span>
        <span className={s.name}>{t.missing}</span>
        <span className={s.state}>—</span>
      </div>
    );
  }

  const d = slot;
  const on = d.on === true && d.reachable;
  const state = stateText(d);
  const reading = d.kind === "sensor" && d.reachable && d.value !== null;
  const style = on ? ({ "--home-on": onColor(d.kind), "--home-ink": onInk(d.kind) } as CSSProperties) : undefined;
  const label = fmt(t.label, {
    name: d.name,
    state,
    action: d.controllable ? (on ? t.turnOff : t.turnOn) : "",
    dim: dimmable ? t.scrollDim : "",
  });
  const glyph = reading ? <span className={`${s.reading} tnum`}>{shortValue(d.value!)}</span> : <DeviceIcon kind={d.kind} size={16} />;

  return (
    <div ref={root} className={`${s.cell} ${d.reachable ? "" : s.dim}`} title={label}>
      {d.controllable && d.reachable && onToggle ? (
        <Press still={still} label={label} onClick={() => onToggle(d)} className={`${s.disc} ${on ? s.on : ""}`} style={style}>
          {glyph}
        </Press>
      ) : (
        <span className={`${s.disc} ${on ? s.on : ""}`} style={style}>
          {glyph}
        </span>
      )}
      <span className={s.name}>{d.name}</span>
      <span className={`${s.state} tnum`}>{reading && d.unit ? d.unit : state}</span>
    </div>
  );
}

/** "21.46" → "21.5", "1234.5" → "1235": the disc has room for ~4 characters. */
function shortValue(v: string): string {
  const n = Number(v);
  if (!Number.isFinite(n)) return v.length > 4 ? `${v.slice(0, 3)}…` : v;
  return Math.abs(n) >= 100 ? String(Math.round(n)) : String(Math.round(n * 10) / 10);
}
