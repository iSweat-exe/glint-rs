import type { ClaudeCost } from "../../data/types";
import { number } from "../../i18n/intl";

const HOUR = 3_600_000;
const DAY = 86_400_000;

export interface CostTotals {
  today: number;
  week: number;
  month: number;
  all: number;
  /** USD per local day, the last 30 days, oldest first. */
  days: number[];
}

/** Local midnight of `d`. */
const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();

/** Hours grouped by local calendar: today, this week (from Monday), this month, all time. */
export function totals(cost: ClaudeCost | null | undefined, now = new Date()): CostTotals {
  const today = dayStart(now);
  const monday = today - ((now.getDay() + 6) % 7) * DAY;
  const month = new Date(now.getFullYear(), now.getMonth(), 1).getTime();
  const out: CostTotals = { today: 0, week: 0, month: 0, all: 0, days: Array<number>(30).fill(0) };
  for (const [hour, usd] of cost?.hours ?? []) {
    const t = hour * HOUR;
    out.all += usd;
    if (t >= today) out.today += usd;
    if (t >= monday) out.week += usd;
    if (t >= month) out.month += usd;
    const back = Math.round((today - dayStart(new Date(t))) / DAY);
    if (back >= 0 && back < 30) out.days[29 - back]! += usd;
  }
  return out;
}

/** "$0.42", "$12.30", "$1,234", "$12.4K"; compact (narrow tiles): "$32", "$1.9K". */
export function usd(v: number, compact = false): string {
  if (compact && v >= 1000) return `$${(v / 1000).toFixed(1).replace(/\.0$/, "")}K`;
  if (compact && v >= 10) return `$${Math.round(v)}`;
  if (v >= 10_000) return `$${(v / 1000).toFixed(1).replace(/\.0$/, "")}K`;
  if (v >= 100) return `$${number(Math.round(v))}`;
  return `$${v.toFixed(2)}`;
}
