import { useId, type ReactNode } from "react";
import { dayAgo, lerpAt, samplePos, TipText, useChartTip } from "../../components/widget-kit/ChartTip";
import { BarsDisc } from "../../components/widget-kit/online/logos";
import { Delta } from "../../components/widget-kit/tiles/Tiles";
import s from "./styles.module.css";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

/** Smooth line over a fading area, a dot on the last day. */
function Area({ values, width, height, color, unit, labels }: { values: number[]; width: number; height: number; color: string; unit: string; labels?: string[] }) {
  const tip = useChartTip();
  const fill = useId();
  const max = Math.max(...values) * 1.08;
  const min = Math.min(...values) * 0.7;
  const step = width / (values.length - 1);
  const pts = values.map((v, i) => [i * step, height - ((v - min) / (max - min)) * (height - 4) - 2] as const);
  const line = pts.map(([x, y], i) => (i ? `L${x.toFixed(1)} ${y.toFixed(1)}` : `M${x} ${y.toFixed(1)}`)).join(" ");
  const [lx, ly] = pts[pts.length - 1]!;
  return (
    <>
    {tip.node}
    <svg
      width="100%"
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      className={s.area}
      aria-hidden
      style={{ pointerEvents: "auto" }}
      onMouseMove={(e) => {
        const p = samplePos(e, values.length);
        const i = Math.round(p);
        tip.show(e, <TipText title={labels?.[i] ?? (i === values.length - 1 ? messages().common.today : dayAgo(values.length - 1 - i))} value={`${number(Math.round(lerpAt(values, p)))} ${unit ?? messages().widgets.visitorsUnit}`} />);
      }}
      onMouseLeave={tip.hide}
    >
      <defs>
        <linearGradient id={fill} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={color} stopOpacity="0.45" />
          <stop offset="1" stopColor={color} stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${line} L${width} ${height} L0 ${height}Z`} fill={`url(#${fill})`} />
      <path d={line} fill="none" stroke={color} strokeWidth="2" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
      <circle cx={lx} cy={ly} r="2.6" fill={color} />
    </svg>
    </>
  );
}

/** 14 days as an area chart under the week's total and its change (DataFast, PostHog). */
export function DataFastView({
  total,
  delta,
  days,
  logo = <BarsDisc size={17} />,
  title,
  unit = "visitors",
  color = "#ff7a3d",
  labels,
}: {
  total: number;
  delta?: number;
  days: number[];
  logo?: ReactNode;
  title?: string;
  unit?: string;
  color?: string;
  /** What each point is, for the tooltip (default: a day, the last one today). */
  labels?: string[];
}) {
  return (
    <div className={`surface ${s.root}`}>
      <div className={s.head}>
        <span className={s.title}>
          {logo}
          {title}
        </span>
        <span className={s.total}>
          <strong className="tnum">{number(total)}</strong>
          {delta !== undefined && <Delta value={delta} />}
        </span>
      </div>
      <Area values={days} width={180} height={24} color={color} unit={unit} labels={labels} />
    </div>
  );
}
