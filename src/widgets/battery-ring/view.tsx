import { Bolt } from "../../components/widget-kit/tiles/icons";
import type { SizeKey } from "../types";
import { batteryColor, batteryLine, type BatteryReading } from "./useBattery";
import s from "./styles.module.css";

const SIZE = 50;
const STROKE = 5.5;

export function BatteryRingView({ size, reading }: { size: SizeKey; reading: BatteryReading }) {
  const p = reading.percent ?? 100;
  const r = (SIZE - STROKE) / 2;
  const c = 2 * Math.PI * r;
  const color = batteryColor(reading);
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <div className={s.ring}>
        <svg width={SIZE} height={SIZE} viewBox={`0 0 ${SIZE} ${SIZE}`} aria-hidden>
          <circle cx={SIZE / 2} cy={SIZE / 2} r={r} fill="none" stroke="var(--c-fill-strong)" strokeWidth={STROKE} />
          <circle
            cx={SIZE / 2}
            cy={SIZE / 2}
            r={r}
            fill="none"
            stroke={color}
            strokeWidth={STROKE}
            strokeLinecap="round"
            strokeDasharray={c}
            strokeDashoffset={c * (1 - p / 100)}
            transform={`rotate(-90 ${SIZE / 2} ${SIZE / 2})`}
            style={{ transition: "stroke-dashoffset 0.6s var(--ease)" }}
          />
          {reading.plugged && reading.percent !== null && (
            <g className={s.spark}>
              {[0.25, 0.4, 0.6, 1].map((o, i) => (
                <circle key={i} cx={SIZE / 2 + r * Math.sin((i - 3) * 0.16)} cy={SIZE / 2 - r * Math.cos((i - 3) * 0.16)} r={i === 3 ? 2.6 : 1.4 + i * 0.25} fill="#fff" opacity={o} />
              ))}
            </g>
          )}
        </svg>
        <span className={s.num}>
          {reading.charging && <Bolt size={11} />}
          <span className="tnum">{reading.percent ?? "AC"}</span>
        </span>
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
