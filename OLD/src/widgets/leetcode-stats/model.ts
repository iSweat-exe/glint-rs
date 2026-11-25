/** LeetCode's answer (the parts we use). */
export interface LeetAnswer {
  data?: {
    matchedUser: {
      submitStatsGlobal: { acSubmissionNum: { difficulty: string; count: number }[] };
      userCalendar: { streak: number; submissionCalendar: string };
    } | null;
  };
}

const DAY = 86_400_000;

/** Submissions per UTC day, the last `n` days, oldest first. */
export function lastDays(calendar: Record<string, number>, n: number, now = Date.now()): number[] {
  const byDay = new Map<number, number>();
  for (const [ts, c] of Object.entries(calendar)) byDay.set(Math.floor((Number(ts) * 1000) / DAY), (byDay.get(Math.floor((Number(ts) * 1000) / DAY)) ?? 0) + c);
  const today = Math.floor(now / DAY);
  return Array.from({ length: n }, (_, i) => byDay.get(today - (n - 1 - i)) ?? 0);
}

/** Days in a row with a submission, ending today (or yesterday, if today has none yet). */
export function currentStreak(days: number[]): number {
  let i = days.length - 1;
  if (days[i] === 0) i--;
  let n = 0;
  while (i >= 0 && days[i]! > 0) {
    n++;
    i--;
  }
  return n;
}

export const level = (c: number) => (c === 0 ? 0 : c === 1 ? 1 : c <= 3 ? 2 : c <= 6 ? 3 : 4);
