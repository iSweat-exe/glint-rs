import { fmt, messages } from "../../i18n";
import { number } from "../../i18n/intl";
/** "24 GB", "512 MB" — decimal units, like Windows Explorer's rounded sizes. */
export function bytes(n: number): { value: string; unit: string } {
  // Unit symbols are the same in every language Glint speaks; only the number is localized.
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let v = n;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return { value: v >= 10 || i === 0 ? number(Math.round(v)) : number(v, { minimumFractionDigits: 1, maximumFractionDigits: 1 }), unit: units[i]! };
}

/** "150 KB/s". */
export function speed(bps: number): string {
  const b = bytes(Math.max(0, bps));
  return `${b.value} ${b.unit}/s`;
}

/** "1h 38m", "42m", "0m" (in the language in use: "1 h 38 min"...). */
export function hm(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const h = Math.floor(m / 60);
  const t = messages().common;
  return h ? fmt(t.hoursMinutes, { h, m: m % 60 }) : fmt(t.minutes, { m });
}

/** "in 23 min", "in 2 h", "now". */
export function relative(ms: number): string {
  const t = messages().common;
  const min = Math.round(ms / 60_000);
  if (min <= 0) return t.now;
  if (min < 60) return fmt(t.inMinutes, { n: min });
  const h = Math.round(min / 60);
  if (h < 24) return fmt(t.inHours, { n: h });
  return fmt(t.inDays, { n: Math.round(h / 24) });
}
