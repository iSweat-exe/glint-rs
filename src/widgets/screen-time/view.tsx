import { hm } from "../../components/widget-kit/format";
import s from "./styles.module.css";
import { messages } from "../../i18n";

const Watch = () => (
  <svg viewBox="0 0 28 40" width="24" height="34" aria-hidden>
    <path d="M8 1h12l1.6 6H6.4zM8 39h12l1.6-6H6.4z" fill="#0a64d2" />
    <rect x="2" y="6" width="24" height="28" rx="8" fill="#0a84ff" />
    <rect x="4.5" y="8.5" width="19" height="23" rx="6" fill="#0b4a8f" />
    <path d="M14 14v6.5l3.5 2.5" stroke="#fff" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" fill="none" />
    <rect x="25.5" y="15" width="2" height="5" rx="1" fill="#0a64d2" />
  </svg>
);

export function ScreenTimeView({ total, hours }: { total: number | null; hours: number[] }) {
  const max = Math.max(1, ...hours);
  return (
    <div className={`surface ${s.root}`}>
      <Watch />
      <div className={s.text}>
        <span className={s.label}>{messages().screenTime.title}</span>
        <span className={`${s.value} tnum`}>{total === null ? "—" : hm(total)}</span>
      </div>
      <div className={s.chart} aria-hidden>
        {Array.from({ length: 24 }, (_, h) => (
          <span key={h} className={s.col}>
            {hours[h]! > 0 && <span className={s.bar} style={{ height: `${Math.max(8, (hours[h]! / max) * 100)}%` }} />}
          </span>
        ))}
      </div>
    </div>
  );
}
