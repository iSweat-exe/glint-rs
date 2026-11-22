import { memo, type ReactNode } from "react";
import type { SizeKey } from "../../../widgets/types";
import s from "./usage.module.css";
import { fmt, messages } from "../../../i18n";
import { weekday } from "../../../i18n/intl";

export interface UsageRow {
  label: string;
  /** Small icon before the label (AI Limits). */
  icon?: ReactNode;
  /** Small grey text, e.g. reset countdown. */
  detail?: string;
  value: string;
  /** 0..1 for a bar, null for none. */
  fraction: number | null;
}

interface Props {
  size: SizeKey;
  /** Big tile on the left; omitted by list-style widgets. */
  logo?: ReactNode;
  /** Row shown big in the compact size. */
  primary: UsageRow;
  /** Rows of the wide size. */
  rows: UsageRow[];
  empty?: string;
}

function barColor(f: number) {
  return f >= 0.9 ? "var(--sys-red)" : f >= 0.75 ? "var(--sys-orange)" : "var(--sys-green)";
}

function Bar({ fraction }: { fraction: number }) {
  const f = Math.max(0, Math.min(1, fraction));
  return (
    <div className={s.bar}>
      <div className={s.barFill} style={{ width: `${Math.max(f * 100, f > 0 ? 3 : 0)}%`, background: barColor(f) }} />
    </div>
  );
}

/** Logo tile + usage rows, shared by the AI usage widgets (layout of the reference designs). */
export const UsageView = memo(function UsageView({ size, logo, primary, rows, empty }: Props) {
  // Compact card up to 3 units; the multi-row "plan" layout needs the 5-unit width.
  const wide = size === "xlarge";
  return (
    <div className={`surface ${s.root} ${wide ? s.wide : s.compact} ${logo ? "" : s.noLogo}`}>
      {logo && <div className={s.logo}>{logo}</div>}
      {empty ? (
        <span className={s.empty}>{empty}</span>
      ) : wide ? (
        <div className={s.rows}>
          {rows.map((r) => (
            <div key={r.label} className={`${s.row} ${r.icon ? s.rowWithIcon : ""}`}>
              <span className={s.rowLabel}>
                {r.icon}
                <span>{r.label}</span>
              </span>
              {r.fraction !== null ? <Bar fraction={r.fraction} /> : <span />}
              <span className={s.rowDetail}>{r.detail}</span>
              <span className={s.rowValue}>{r.value}</span>
            </div>
          ))}
        </div>
      ) : (
        <div className={s.main}>
          <div className={s.head}>
            <span className={s.label}>{primary.label}</span>
            <span className={s.detail}>{primary.detail}</span>
          </div>
          <span className={s.value}>{primary.value}</span>
          {primary.fraction !== null && <Bar fraction={primary.fraction} />}
        </div>
      )}
    </div>
  );
});

/** 88_561_335 → "88.6M". */
export function tokens(n: number): string {
  if (n < 1000) return String(n);
  // Pick the unit after rounding, so 999_999 reads "1.0M", not "1000K".
  for (const [div, unit] of [[1e9, "B"], [1e6, "M"], [1e3, "K"]] as const) {
    const v = n / div;
    const digits = v >= 99.95 ? 0 : 1;
    if (Number(v.toFixed(digits)) >= 1) {
      const r = v.toFixed(digits);
      if (unit !== "B" && Number(r) >= 1000) continue;
      return `${r}${unit}`;
    }
  }
  return String(n);
}

/** Time until `at`: "2h 13m" under a day, "6 Tue" beyond (like the reference). */
export function until(at: number | null, now: number): string {
  if (!at) return "";
  const ms = at - now;
  if (ms <= 0) return messages().kit.reset;
  if (ms < 86_400_000) {
    const h = Math.floor(ms / 3_600_000);
    const m = Math.floor((ms % 3_600_000) / 60_000);
    const t = messages().common;
    return h ? fmt(t.hoursMinutes, { h, m }) : fmt(t.minutes, { m });
  }
  const d = new Date(at);
  return `${d.getDate()} ${weekday(d)}`;
}
