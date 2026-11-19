import type { SizeKey } from "../types";
import { batteryLine, type BatteryReading } from "../battery-ring/useBattery";
import b from "../battery-ring/styles.module.css";
import s from "./styles.module.css";

const CX = 27;
const CY = 25;
const R = 18;
/** The dial runs from E (lower left) to F (lower right), over the top. */
const A0 = -125;
const A1 = 125;
const at = (deg: number, r: number) => {
  const a = (deg * Math.PI) / 180;
  return [CX + r * Math.sin(a), CY - r * Math.cos(a)] as const;
};

export function BatteryGaugeView({ size, reading }: { size: SizeKey; reading: BatteryReading }) {
  const p = reading.percent ?? 100;
  const needle = A0 + ((A1 - A0) * p) / 100;
  const [nx, ny] = at(needle, R - 3);
  const [rx0, ry0] = at(A0, R);
  const [rx1, ry1] = at(A0 + 32, R);
  return (
    <div className={`surface ${b.root} ${b[size]}`}>
      <div className={s.gauge}>
        <svg width={54} height={34} viewBox="0 0 54 34" aria-hidden>
          <path d={`M${rx0} ${ry0} A${R} ${R} 0 0 1 ${rx1} ${ry1}`} fill="none" stroke="var(--sys-red)" strokeWidth={2.6} strokeLinecap="round" />
          {[0, 1, 2, 3, 4, 5, 6].map((i) => {
            const deg = A0 + 45 + ((A1 - A0 - 45) * i) / 6;
            const [x0, y0] = at(deg, R - 2.4);
            const [x1, y1] = at(deg, R + 1.2);
            return <line key={i} x1={x0} y1={y0} x2={x1} y2={y1} stroke="var(--c-text)" strokeOpacity={0.85} strokeWidth={1.5} strokeLinecap="round" />;
          })}
          <text x={CX - 12.5} y={CY + 6.5} className={s.label}>E</text>
          <text x={CX + 8.5} y={CY + 6.5} className={s.label}>F</text>
          <line x1={CX} y1={CY} x2={nx} y2={ny} stroke="var(--sys-orange)" strokeWidth={1.8} strokeLinecap="round" style={{ transition: "all 0.6s var(--ease)" }} />
          <circle cx={CX} cy={CY} r={2.8} fill="var(--c-surface)" stroke="var(--c-text-secondary)" strokeWidth={1.4} />
        </svg>
        <span className={s.reading}>
          <strong className="tnum">{reading.percent ?? "AC"}</strong>
          <i style={{ background: reading.percent !== null && reading.percent <= 20 && !reading.charging ? "var(--sys-red)" : "var(--sys-green)" }} />
        </span>
      </div>
      {size !== "small" && (
        <span className={b.text}>
          <strong className="tnum">{reading.percent === null ? "AC" : `${p}%`}</strong>
          <span>{batteryLine(reading)}</span>
        </span>
      )}
    </div>
  );
}
