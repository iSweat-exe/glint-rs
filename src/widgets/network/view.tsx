import { speed } from "../../components/widget-kit/format";
import s from "./styles.module.css";

const W = 180;
const H = 22;

function path(values: number[], max: number) {
  if (values.length < 2) return "";
  const step = W / (values.length - 1);
  return values.map((v, i) => `${i ? "L" : "M"}${(i * step).toFixed(1)},${(H - 1.5 - (v / max) * (H - 3)).toFixed(1)}`).join(" ");
}

export function NetworkView({ down, up, history }: { down: number | null; up: number | null; history: { down: number; up: number }[] }) {
  const max = Math.max(1024, ...history.map((h) => Math.max(h.down, h.up)));
  return (
    <div className={`surface ${s.root}`}>
      <div className={s.row}>
        <span className={s.side}>
          <svg className={s.down} viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
            <path d="M12 4v15M5.5 12.5 12 19l6.5-6.5" />
          </svg>
          <span className="tnum">{down === null ? "—" : speed(down)}</span>
        </span>
        <span className={s.side}>
          <span className="tnum">{up === null ? "—" : speed(up)}</span>
          <svg className={s.up} viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
            <path d="M12 20V5M5.5 11.5 12 5l6.5 6.5" />
          </svg>
        </span>
      </div>
      <svg className={s.chart} viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" aria-hidden>
        <path d={path(history.map((h) => h.up), max)} className={s.lineUp} />
        <path d={path(history.map((h) => h.down), max)} className={s.lineDown} />
      </svg>
    </div>
  );
}
