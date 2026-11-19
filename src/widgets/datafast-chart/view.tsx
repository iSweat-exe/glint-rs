import { BarsDisc } from "../../components/widget-kit/online/logos";
import { Delta } from "../../components/widget-kit/tiles/Tiles";
import s from "./styles.module.css";

/** Smooth orange line over a fading area, a dot on the last day. */
function Area({ values, width, height }: { values: number[]; width: number; height: number }) {
  const max = Math.max(...values) * 1.08;
  const min = Math.min(...values) * 0.7;
  const step = width / (values.length - 1);
  const pts = values.map((v, i) => [i * step, height - ((v - min) / (max - min)) * (height - 4) - 2] as const);
  const line = pts.map(([x, y], i) => (i ? `L${x.toFixed(1)} ${y.toFixed(1)}` : `M${x} ${y.toFixed(1)}`)).join(" ");
  const [lx, ly] = pts[pts.length - 1]!;
  return (
    <svg width="100%" height={height} viewBox={`0 0 ${width} ${height}`} preserveAspectRatio="none" className={s.area} aria-hidden>
      <defs>
        <linearGradient id="df-fill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#ff7a3d" stopOpacity="0.45" />
          <stop offset="1" stopColor="#ff7a3d" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${line} L${width} ${height} L0 ${height}Z`} fill="url(#df-fill)" />
      <path d={line} fill="none" stroke="#ff7a3d" strokeWidth="2" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
      <circle cx={lx} cy={ly} r="2.6" fill="#ff7a3d" />
    </svg>
  );
}

export function DataFastView({ total, delta, days }: { total: number; delta: number; days: number[] }) {
  return (
    <div className={`surface ${s.root}`}>
      <div className={s.head}>
        <span className={s.title}>
          <BarsDisc size={17} />
          Visitors
        </span>
        <span className={s.total}>
          <strong className="tnum">{total.toLocaleString("en-US")}</strong>
          <Delta value={delta} />
        </span>
      </div>
      <Area values={days} width={180} height={24} />
    </div>
  );
}
