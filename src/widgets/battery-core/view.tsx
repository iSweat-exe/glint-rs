import type { SizeKey } from "../types";
import { batteryColor, batteryLine, type BatteryReading } from "../battery-ring/useBattery";
import s from "../battery-ring/styles.module.css";
import c from "./styles.module.css";

const CELLS = 12;

/** Arc of cell `i` (clockwise from 12 o'clock) on a circle of radius r. */
function cell(i: number, r: number, cx: number) {
  const gap = 0.16;
  const a0 = (i / CELLS) * 2 * Math.PI + gap;
  const a1 = ((i + 1) / CELLS) * 2 * Math.PI - gap;
  const p = (a: number) => `${(cx + r * Math.sin(a)).toFixed(2)} ${(cx - r * Math.cos(a)).toFixed(2)}`;
  return `M${p(a0)} A${r} ${r} 0 0 1 ${p(a1)}`;
}

export function BatteryCoreView({ size, reading }: { size: SizeKey; reading: BatteryReading }) {
  const p = reading.percent ?? 100;
  const lit = Math.round((p / 100) * CELLS);
  const color = batteryColor(reading);
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <div className={c.core} style={{ color }}>
        <svg width={54} height={54} viewBox="0 0 54 54" aria-hidden>
          {Array.from({ length: CELLS }, (_, i) => (
            <path key={i} d={cell(i, 24, 27)} fill="none" stroke={i < lit ? "currentColor" : "var(--c-fill-strong)"} strokeWidth={3.4} strokeLinecap="round" />
          ))}
          <circle cx={27} cy={27} r={15.5} className={c.glow} stroke="currentColor" strokeWidth={2.2} />
        </svg>
        <span className={`${c.num} tnum`}>{reading.percent ?? "AC"}</span>
      </div>
      {size !== "small" && (
        <span className={s.text}>
          <strong className="tnum">{reading.percent === null ? "AC" : `${p}%`}</strong>
          <span>{batteryLine(reading)}</span>
        </span>
      )}
    </div>
  );
}
