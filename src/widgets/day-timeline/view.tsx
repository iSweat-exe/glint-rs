import { memo } from "react";
import type { SizeKey } from "../types";
import { KINDS, type HourStack } from "./kinds";
import s from "./styles.module.css";

/** The line covers 6:00 to midnight. */
const FROM = 6;
const TO = 24;

export interface DayTimelineProps {
  size: SizeKey;
  date: Date;
  /** Hours since midnight, fractional. */
  now: number;
  hours: HourStack[];
  totalSeconds: number;
  rounds: { start: number; end: number }[];
  meetings: number[];
  sunrise: number | null;
  sunset: number | null;
}

const dur = (sec: number) => {
  const m = Math.round(sec / 60);
  return m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`;
};

export const DayTimelineView = memo(function DayTimelineView({ size, date, now, hours, totalSeconds, rounds, meetings, sunrise, sunset }: DayTimelineProps) {
  const W = size === "xlarge" ? 328 : 184;
  const H = 34;
  const slot = W / (TO - FROM);
  const x = (h: number) => (Math.min(TO, Math.max(FROM, h)) - FROM) * slot;
  const base = 25;
  const maxBar = 17;
  const inRange = (h: number | null): h is number => h !== null && h >= FROM && h <= TO;
  const label = `${date.toLocaleDateString("en-GB", { weekday: "short" })} ${date.getDate()} ${date.toLocaleDateString("en-GB", { month: "short" })}`;

  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <div className={s.head}>
        <strong>{label}</strong>
        <span>
          {dur(totalSeconds)} on the PC
          {rounds.length > 0 && (
            <>
              {" · "}
              <em>
                {rounds.length} {rounds.length === 1 ? "round" : "rounds"}
              </em>
            </>
          )}
        </span>
      </div>
      <svg className={s.line} width={W} height={H} viewBox={`0 0 ${W} ${H}`} aria-hidden>
        {/* empty hours: a short dash on the baseline */}
        {Array.from({ length: TO - FROM }, (_, i) => {
          const h = FROM + i;
          const total = Object.values(hours[h]?.kinds ?? {}).reduce((a, b) => a + (b ?? 0), 0);
          if (total > 60) return null;
          return <rect key={i} x={i * slot + slot * 0.12} y={base - 0.75} width={slot * 0.76} height={1.5} rx={0.75} fill="var(--c-fill-strong)" />;
        })}
        {/* used hours: stacked bars by kind of app */}
        {Array.from({ length: TO - FROM }, (_, i) => {
          const h = FROM + i;
          const kinds = hours[h]?.kinds ?? {};
          const total = Object.values(kinds).reduce((a, b) => a + (b ?? 0), 0);
          if (total <= 60) return null;
          const height = Math.max(3, Math.min(1, total / 3600) * maxBar);
          let y = base;
          return (
            <g key={i}>
              {KINDS.map((k) => {
                const v = kinds[k.id] ?? 0;
                if (!v) return null;
                const hh = (v / total) * height;
                y -= hh;
                return <rect key={k.id} x={i * slot + slot * 0.09} y={y} width={slot * 0.82} height={hh} fill={k.color} />;
              })}
            </g>
          );
        })}
        {/* focus rounds, under the bars */}
        {rounds.map((r, i) => (
          <rect key={i} x={x(r.start) + 1} y={base + 3.5} width={Math.max(3, x(r.end) - x(r.start) - 2)} height={2} rx={1} fill="var(--sys-red)" opacity={0.85} />
        ))}
        {/* meetings */}
        {meetings.filter(inRange).map((h, i) => (
          <circle key={i} cx={x(h)} cy={3} r={2.4} fill="var(--sys-blue)" />
        ))}
        {/* sunrise and sunset */}
        {inRange(sunrise) && <rect x={x(sunrise) - 2.6} y={0.4} width={5.2} height={5.2} rx={1.6} fill="var(--c-text)" />}
        {inRange(sunset) && <circle cx={x(sunset)} cy={3} r={2.3} fill="none" stroke="var(--sys-orange)" strokeWidth={1.3} />}
        {/* now */}
        {now >= FROM && now <= TO && <rect x={x(now) - 0.6} y={base - maxBar - 2} width={1.2} height={maxBar + 10} rx={0.6} fill="var(--sys-blue)" />}
      </svg>
    </div>
  );
});
