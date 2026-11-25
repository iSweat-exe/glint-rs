import { memo } from "react";
import type { WeatherData } from "../../data/types";
import { WeatherCard, WeatherEmpty, minutes } from "../../components/widget-kit/weather/WeatherCard";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

function SunGlyph({ rising }: { rising?: boolean }) {
  return (
    <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden>
      <path d="M3 17h18" stroke="rgba(255,255,255,0.7)" strokeWidth="1.6" strokeLinecap="round" />
      <path d="M7 17a5 5 0 0 1 10 0" fill="#FFD60A" />
      <path
        d={rising ? "M12 3v5M9.5 5.5 12 3l2.5 2.5" : "M12 3v5M9.5 5.5 12 8l2.5-2.5"}
        stroke="#fff"
        strokeWidth="1.6"
        fill="none"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export interface ViewProps {
  size: SizeKey;
  data: WeatherData;
}

export const SunView = memo(function SunView({ size, data }: ViewProps) {
  const rise = minutes(data.sunrise);
  const set = minutes(data.sunset);
  const now = minutes(data.now);
  const length = Math.max(0, set - rise);
  const daylight = `${Math.floor(length / 60)}h ${String(length % 60).padStart(2, "0")}m`;
  const t = Math.min(1, Math.max(0, (now - rise) / Math.max(1, length)));
  const up = now >= rise && now <= set;

  if (size === "medium") {
    return (
      <WeatherCard condition="clear" isDay={up} className={`${s.root} ${s.medium}`}>
        <div className={s.row}>
          <SunGlyph rising />
          <span className={s.time}>{data.sunrise}</span>
        </div>
        <div className={s.row}>
          <SunGlyph />
          <span className={s.time}>{data.sunset}</span>
        </div>
        <span className={s.len}>{daylight} of daylight</span>
      </WeatherCard>
    );
  }

  // Quadratic arc from horizon to horizon; the sun rides it by time of day.
  const W = 120;
  const H = 30;
  const sx = 4 + (W - 8) * t;
  const sy = (1 - t) * (1 - t) * H + 2 * (1 - t) * t * -22 + t * t * H;
  return (
    <WeatherCard condition="clear" isDay={up} className={`${s.root} ${s.large}`}>
      <div className={s.side}>
        <span className={s.label}>{messages().clock.sunrise}</span>
        <span className={s.time}>{data.sunrise}</span>
      </div>
      <div className={s.arcBox}>
        <svg viewBox={`0 0 ${W} ${H + 6}`} width={W} height={H + 6} aria-hidden>
          <line x1={0} y1={H} x2={W} y2={H} stroke="rgba(255,255,255,0.35)" strokeWidth={1} />
          <path d={`M4 ${H} Q ${W / 2} -22 ${W - 4} ${H}`} fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth={1.4} strokeDasharray="2 3" />
          {up && <circle cx={sx} cy={sy} r={7} fill="rgba(255,214,10,0.25)" />}
          <circle cx={sx} cy={up ? sy : H} r={4} fill={up ? "#FFD60A" : "rgba(255,255,255,0.6)"} />
        </svg>
        <span className={s.len}>{daylight}</span>
      </div>
      <div className={`${s.side} ${s.sideEnd}`}>
        <span className={s.label}>{messages().clock.sunset}</span>
        <span className={s.time}>{data.sunset}</span>
      </div>
    </WeatherCard>
  );
});

export default function Live({ size }: WidgetProps) {
  const { data, status, error } = useWeather();
  if (!data) return <WeatherEmpty status={status} error={error} compact={false} />;
  return <SunView size={size} data={data} />;
}
