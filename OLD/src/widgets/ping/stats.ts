/**
 * Pure maths for the Ping widget, kept apart from React so it can be tested.
 * A sample is one echo: its round trip in ms, or `null` when it was lost.
 */
export interface Sample {
  /** Unix ms the echo was sent. */
  at: number;
  rtt: number | null;
}

export type Quality = "good" | "fair" | "poor" | "down";

const received = (samples: Sample[]) => samples.flatMap((s) => (s.rtt === null ? [] : [s.rtt]));

/** Mean round trip of the answered echoes, or null when none answered. */
export function average(samples: Sample[]): number | null {
  const r = received(samples);
  return r.length ? r.reduce((a, b) => a + b, 0) / r.length : null;
}

/**
 * Jitter: the mean change in round trip from one answered echo to the next
 * (what games and VoIP tools call jitter). Lost echoes are skipped rather
 * than counted as a jump, since loss is reported on its own.
 */
export function jitter(samples: Sample[]): number | null {
  const r = received(samples);
  if (r.length < 2) return null;
  let sum = 0;
  for (let i = 1; i < r.length; i++) sum += Math.abs(r[i]! - r[i - 1]!);
  return sum / (r.length - 1);
}

/** Share of echoes that got no answer, in percent; null before the first one. */
export function loss(samples: Sample[]): number | null {
  if (!samples.length) return null;
  const lost = samples.filter((s) => s.rtt === null).length;
  return (lost / samples.length) * 100;
}

/**
 * Thresholds a player would feel: under 60 ms with little jitter and no loss
 * is fine for any game, past 120 ms or with a few percent loss shooters and
 * fighting games suffer. The worst of the three decides.
 */
export function quality(latency: number | null, jit: number | null, lossPct: number | null): Quality {
  if (latency === null) return "down";
  const j = jit ?? 0;
  const l = lossPct ?? 0;
  if (latency < 60 && j < 15 && l < 1) return "good";
  if (latency < 120 && j < 30 && l < 5) return "fair";
  return "poor";
}

/** "23 ms", "<1 ms" (Windows reports whole milliseconds), "—". */
export function ms(v: number | null): string {
  if (v === null) return "—";
  if (v < 1) return "<1 ms";
  return `${Math.round(v)} ms`;
}

/** "0 %", "1.7 %", "12 %". */
export function pct(v: number | null): string {
  if (v === null) return "—";
  if (v === 0 || v >= 10) return `${Math.round(v)} %`;
  return `${v.toFixed(1)} %`;
}
