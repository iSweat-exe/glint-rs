/** "24 GB", "512 MB" — decimal units, like Windows Explorer's rounded sizes. */
export function bytes(n: number): { value: string; unit: string } {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let v = n;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return { value: v >= 100 || i === 0 ? Math.round(v).toString() : v >= 10 ? Math.round(v).toString() : v.toFixed(1), unit: units[i]! };
}

/** "150 KB/s". */
export function speed(bps: number): string {
  const b = bytes(Math.max(0, bps));
  return `${b.value} ${b.unit}/s`;
}

/** "1h 38m", "42m", "0m". */
export function hm(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const h = Math.floor(m / 60);
  return h ? `${h}h ${m % 60}m` : `${m}m`;
}

/** "in 23 min", "in 2 h", "now". */
export function relative(ms: number): string {
  const min = Math.round(ms / 60_000);
  if (min <= 0) return "now";
  if (min < 60) return `in ${min} min`;
  const h = Math.round(min / 60);
  if (h < 24) return `in ${h} h`;
  const d = Math.round(h / 24);
  return `in ${d} day${d > 1 ? "s" : ""}`;
}
