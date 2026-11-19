import type { ContributionDay } from "../../lib/tauri";

export interface Activity {
  today: number;
  week: number;
  streak: number;
  /** Last 3 × columns days, oldest first. */
  levels: number[];
}

/** Today / last 7 days / current streak, from GitHub's calendar. Pure. */
export function summarize(days: ContributionDay[], todayIso: string, columns = 14): Activity {
  const cells = columns * 3;
  const upto = days.filter((d) => d.date <= todayIso);
  const last = upto.slice(-cells);
  const today = upto.at(-1)?.date === todayIso ? upto.at(-1)!.count : 0;
  const week = upto.slice(-7).reduce((a, d) => a + d.count, 0);
  // A streak survives an empty "today" (the day isn't over yet).
  let i = upto.length - 1;
  if (i >= 0 && upto[i]!.date === todayIso && upto[i]!.count === 0) i--;
  let streak = 0;
  for (; i >= 0 && upto[i]!.count > 0; i--) streak++;
  const levels = last.map((d) => d.level);
  while (levels.length < cells) levels.unshift(0);
  return { today, week, streak, levels };
}

export const isoDay = (d = new Date()) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
