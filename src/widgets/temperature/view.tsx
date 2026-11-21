import s from "./styles.module.css";

const SIZE = 52;
const STROKE = 5;
/** Open gauge: 270° with the gap at the bottom for the "CPU" label. */
const SWEEP = 270;

function arc(fraction: number) {
  const r = (SIZE - STROKE) / 2;
  const c = 2 * Math.PI * r;
  const len = (c * SWEEP) / 360;
  return { r, c, len, dash: `${len * Math.max(0, Math.min(1, fraction))} ${c}` };
}

function tempColor(t: number) {
  if (t >= 85) return "var(--sys-red)";
  if (t >= 70) return "var(--sys-orange)";
  return "var(--sys-green)";
}

function Bar({ label, value }: { label: string; value: number | null }) {
  const v = value ?? 0;
  return (
    <div className={s.bar}>
      <span className={s.barLabel}>{label}</span>
      <span className={s.track}>
        <span className={s.fill} style={{ width: `${Math.max(4, Math.min(100, v))}%` }} />
      </span>
      <span className={`${s.pct} tnum`}>{value === null ? "—" : `${Math.round(v)}%`}</span>
    </div>
  );
}

/** Why there is no temperature, for the tooltip. */
export const NO_SENSOR = "This PC exposes no CPU temperature sensor to apps. Run LibreHardwareMonitor and Glint reads its sensors.";

export function TemperatureView({ temp, cpu, ram }: { temp: number | null; cpu: number | null; ram: number | null }) {
  const a = arc(temp === null ? 0 : (temp - 20) / 80);
  const rot = 90 + (360 - SWEEP) / 2;
  return (
    <div className={`surface ${s.root}`} title={temp === null ? NO_SENSOR : undefined}>
      <div className={s.gauge}>
        <svg width={SIZE} height={SIZE} viewBox={`0 0 ${SIZE} ${SIZE}`} style={{ transform: `rotate(${rot}deg)` }} aria-hidden>
          <circle cx={SIZE / 2} cy={SIZE / 2} r={a.r} fill="none" stroke="var(--c-fill-strong)" strokeWidth={STROKE} strokeLinecap="round" strokeDasharray={`${a.len} ${a.c}`} />
          {temp !== null && (
            <circle
              cx={SIZE / 2}
              cy={SIZE / 2}
              r={a.r}
              fill="none"
              stroke={tempColor(temp)}
              strokeWidth={STROKE}
              strokeLinecap="round"
              strokeDasharray={a.dash}
              style={{ transition: "stroke-dasharray 0.6s var(--ease)" }}
            />
          )}
        </svg>
        <span className={`${s.temp} tnum`}>{temp === null ? "—" : `${Math.round(temp)}°`}</span>
        <span className={s.cpuLabel}>{temp === null ? "No sensor" : "CPU"}</span>
      </div>
      <div className={s.bars}>
        <Bar label="CPU" value={cpu} />
        <Bar label="RAM" value={ram} />
      </div>
    </div>
  );
}
