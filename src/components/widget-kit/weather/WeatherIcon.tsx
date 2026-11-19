import { memo, useId } from "react";
import type { WeatherCondition } from "../../../data/types";

/**
 * Multicolour weather glyphs in the spirit of SF Symbols' multicolor set:
 * yellow sun, pale moon, white clouds, blue rain, white snow, yellow bolt.
 */
interface Props {
  condition: WeatherCondition;
  isDay?: boolean;
  size?: number;
}

const SUN = "#FFD60A";
const MOON = "#F2F2F7";
const RAIN = "#64D2FF";

function Cloud({ id, x = 0, y = 0, s = 1, dim = false }: { id: string; x?: number; y?: number; s?: number; dim?: boolean }) {
  return (
    <g transform={`translate(${x} ${y}) scale(${s})`}>
      <path
        d="M7.2 20h11.3a4.5 4.5 0 0 0 .6-8.96A6.2 6.2 0 0 0 7.3 9.6 5.2 5.2 0 0 0 7.2 20Z"
        fill={`url(#${id})`}
        opacity={dim ? 0.85 : 1}
      />
    </g>
  );
}

function Sun({ cx = 12, cy = 12, r = 4.6, rays = true }: { cx?: number; cy?: number; r?: number; rays?: boolean }) {
  return (
    <g>
      {rays &&
        Array.from({ length: 8 }, (_, i) => {
          const a = (i * Math.PI) / 4;
          const r1 = r + 2.2;
          const r2 = r + 4.1;
          return (
            <line
              key={i}
              x1={cx + Math.cos(a) * r1}
              y1={cy + Math.sin(a) * r1}
              x2={cx + Math.cos(a) * r2}
              y2={cy + Math.sin(a) * r2}
              stroke={SUN}
              strokeWidth={1.8}
              strokeLinecap="round"
            />
          );
        })}
      <circle cx={cx} cy={cy} r={r} fill={SUN} />
    </g>
  );
}

function Moon({ cx = 12, cy = 12, r = 5.5 }: { cx?: number; cy?: number; r?: number }) {
  return <path d={`M${cx + r * 0.25} ${cy - r} a${r} ${r} 0 1 0 ${r * 0.75} ${r * 1.55} a${r * 0.82} ${r * 0.82} 0 0 1 -${r * 0.75} -${r * 1.55}Z`} fill={MOON} />;
}

export const WeatherIcon = memo(function WeatherIcon({ condition, isDay = true, size = 24 }: Props) {
  const id = `wc${useId().replace(/:/g, "")}`;
  const body = (() => {
    switch (condition) {
      case "clear":
        return isDay ? <Sun /> : <Moon cx={11} cy={12} r={6.5} />;
      case "mostly-clear":
        return (
          <>
            {isDay ? <Sun cx={10} cy={9.5} r={4} /> : <Moon cx={9} cy={9} r={5} />}
            <Cloud id={id} x={6} y={8} s={0.7} />
          </>
        );
      case "partly-cloudy":
        return (
          <>
            {isDay ? <Sun cx={9} cy={8.5} r={3.8} /> : <Moon cx={8.5} cy={8} r={4.8} />}
            <Cloud id={id} x={2.5} y={4} s={0.88} />
          </>
        );
      case "cloudy":
        return (
          <>
            <Cloud id={id} x={5} y={-1.5} s={0.72} dim />
            <Cloud id={id} x={0} y={2} s={0.95} />
          </>
        );
      case "fog":
        return (
          <>
            <Cloud id={id} x={1} y={-2} s={0.9} />
            {[17.5, 20.5].map((y, i) => (
              <line key={y} x1={4 + i * 2} y1={y} x2={20 - i * 2} y2={y} stroke="#E5E5EA" strokeWidth={1.6} strokeLinecap="round" />
            ))}
          </>
        );
      case "drizzle":
      case "rain":
      case "heavy-rain": {
        const drops = condition === "drizzle" ? [8, 14] : condition === "rain" ? [7, 12, 17] : [6, 10, 14, 18];
        return (
          <>
            <Cloud id={id} x={0.5} y={-3} s={0.95} />
            {drops.map((x, i) => (
              <line
                key={x}
                x1={x + 1}
                y1={18 + (i % 2)}
                x2={x - 0.6}
                y2={condition === "drizzle" ? 20.5 + (i % 2) : 22.5 + (i % 2)}
                stroke={RAIN}
                strokeWidth={1.7}
                strokeLinecap="round"
              />
            ))}
          </>
        );
      }
      case "snow":
        return (
          <>
            <Cloud id={id} x={0.5} y={-3} s={0.95} />
            {[7.5, 12, 16.5].map((x, i) => (
              <circle key={x} cx={x} cy={19.5 + (i % 2) * 1.8} r={1.25} fill="#FFFFFF" />
            ))}
          </>
        );
      case "storm":
        return (
          <>
            <Cloud id={id} x={0.5} y={-3.5} s={0.95} />
            <path d="M12.6 15.2 9.6 19.4h2.6l-1.3 3.8 4-5.2h-2.7l1.4-2.8Z" fill={SUN} />
            <line x1={6.8} y1={17.5} x2={6} y2={20} stroke={RAIN} strokeWidth={1.6} strokeLinecap="round" />
            <line x1={17.8} y1={17.5} x2={17} y2={20} stroke={RAIN} strokeWidth={1.6} strokeLinecap="round" />
          </>
        );
    }
  })();
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden style={{ display: "block", flex: "none", overflow: "visible" }}>
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#FFFFFF" />
          <stop offset="1" stopColor="#D8DEE8" />
        </linearGradient>
      </defs>
      {body}
    </svg>
  );
});
