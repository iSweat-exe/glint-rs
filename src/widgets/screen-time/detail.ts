import type { ScreenTimeDay } from "../../data/types";
import { fmt, messages } from "../../i18n";
import { dateTime, weekday } from "../../i18n/intl";

export interface AppTotal {
  key: string;
  seconds: number;
}

/** Every app over several days, biggest first. */
export function sumApps(days: ScreenTimeDay[]): AppTotal[] {
  const by = new Map<string, number>();
  for (const d of days) for (const a of d.apps) by.set(a.key, (by.get(a.key) ?? 0) + a.seconds);
  return [...by].map(([key, seconds]) => ({ key, seconds })).sort((a, b) => b.seconds - a.seconds);
}

/** Average over the days that have any use (a day the PC stayed off doesn't count). */
export function dailyAverage(days: ScreenTimeDay[]): number {
  const used = days.filter((d) => d.seconds > 0);
  return used.length ? used.reduce((n, d) => n + d.seconds, 0) / used.length : 0;
}

/** First and last hour with any use, or null. */
export function activeSpan(hours: number[]): { first: number; last: number } | null {
  const first = hours.findIndex((v) => v > 0);
  if (first < 0) return null;
  let last = hours.length - 1;
  while (last > first && !(hours[last]! > 0)) last--;
  return { first, last };
}

/** Index of the busiest entry, or null when all are zero. */
export function peak(values: number[]): number | null {
  let best = -1;
  values.forEach((v, i) => {
    if (v > 0 && (best < 0 || v > values[best]!)) best = i;
  });
  return best < 0 ? null : best;
}

/** One bar of the chart: a stack of segments, bottom first. */
export interface Bar {
  total: number;
  segments: { key: string; seconds: number }[];
}

const OTHER = "__other";

/**
 * Bars split into the `top` apps (in that order, bottom first) and the rest.
 * With `only`, just that app's time.
 */
export function stackBars(parts: { key: string; seconds: number }[][], top: string[], only?: string | null): Bar[] {
  return parts.map((list) => {
    if (only) {
      const s = list.find((a) => a.key === only)?.seconds ?? 0;
      return { total: s, segments: s ? [{ key: only, seconds: s }] : [] };
    }
    const total = list.reduce((n, a) => n + a.seconds, 0);
    const segments = top.map((key) => ({ key, seconds: list.find((a) => a.key === key)?.seconds ?? 0 })).filter((x) => x.seconds > 0);
    const rest = total - segments.reduce((n, x) => n + x.seconds, 0);
    if (rest > 0) segments.push({ key: OTHER, seconds: rest });
    return { total, segments };
  });
}

export const isOther = (key: string) => key === OTHER;

/** "Today", "Yesterday", or "Monday 17". */
export function dayLabel(iso: string, todayIso: string): string {
  const t = messages().common;
  if (iso === todayIso) return t.today;
  const d = new Date(`${iso}T12:00:00`);
  const y = new Date(`${todayIso}T12:00:00`);
  y.setDate(y.getDate() - 1);
  if (d.toDateString() === y.toDateString()) return t.yesterday;
  return fmt(t.dayDate, { weekday: weekday(d, "long"), day: String(d.getDate()) });
}

/** "9 AM", "12 PM" ("9 h", "21 Uhr"... as the language writes an hour). */
export const hourLabel = (h: number) => dateTime(new Date(2024, 0, 1, h), { hour: "numeric" });

/** Percent change from `base` to `value`, or null when there is nothing to compare with. */
export function change(value: number, base: number): number | null {
  return base > 0 ? ((value - base) / base) * 100 : null;
}
