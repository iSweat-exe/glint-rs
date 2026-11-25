import { memo, useEffect, useRef, useState } from "react";
import type { SizeKey } from "../../widgets/types";
import { Ring } from "./Ring";
import { Sparkline } from "./Sparkline";
import s from "./Meter.module.css";

export interface MeterViewProps {
  size: SizeKey;
  /** 0..100, or null while loading. */
  value: number | null;
  label: string;
  /** Secondary line in larger sizes, e.g. "11.0 of 15.3 GB". */
  detail?: string;
  history?: number[];
  color?: string;
}

/** Ring meter: small = ring with label + value; medium = ring + label/value/sparkline. */
export const MeterView = memo(function MeterView({ size, value, label, detail, history = [], color }: MeterViewProps) {
  const v = value ?? 0;
  const text = value === null ? "--" : Math.round(v);
  const tint = color ?? (v >= 90 ? "var(--sys-red)" : v >= 75 ? "var(--sys-orange)" : "var(--c-accent)");

  if (size === "small") {
    return (
      <div className={`surface ${s.root} ${s.small}`}>
        <Ring value={v} size={50} stroke={4.5} color={tint}>
          <div className={s.center}>
            <span className={s.tag}>{label}</span>
            <span className={`${s.value} tnum`}>{text}</span>
          </div>
        </Ring>
      </div>
    );
  }

  return (
    <div className={`surface ${s.root} ${s.medium}`}>
      <Ring value={v} size={46} stroke={4.5} color={tint} />
      <div className={s.info}>
        <span className={s.label}>{label}</span>
        <span className={`${s.big} tnum`}>
          {text}
          <small>%</small>
        </span>
        {detail ? <span className={`${s.detail} tnum`}>{detail}</span> : <Sparkline values={history} width={62} height={12} color={tint} />}
      </div>
    </div>
  );
});

/** Keeps the last `n` values of a number for sparklines. */
export function useHistory(value: number | null | undefined, n = 24): number[] {
  const [hist, setHist] = useState<number[]>([]);
  const last = useRef<number | null>(null);
  useEffect(() => {
    if (value === null || value === undefined || value === last.current) return;
    last.current = value;
    setHist((h) => [...h.slice(-(n - 1)), value]);
  }, [value, n]);
  return hist;
}
