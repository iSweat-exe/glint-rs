import type { ClaudeUsage, CodexUsage } from "../../../data/types";
import { tokens, until, type UsageRow } from "./UsageView";

interface Window {
  usedPercent: number;
  resetsAt: number | null;
}

/** A plan window as a row; an expired window reads as reset (0 %). */
function windowRow(label: string, w: Window, now: number): UsageRow {
  const expired = w.resetsAt !== null && w.resetsAt <= now;
  const used = expired ? 0 : w.usedPercent;
  return { label, detail: expired ? "reset" : until(w.resetsAt, now), value: `${Math.round(used)}%`, fraction: used / 100 };
}

/**
 * Claude. With plan limits from the status-line bridge: real session (5 h)
 * and weekly percentages. Without: local tokens, session compared with the
 * 14-day peak and the week with the previous one.
 */
export function claudeRows(c: ClaudeUsage, now: number): { primary: UsageRow; rows: UsageRow[] } {
  const model: UsageRow[] = c.topModel
    ? [{ label: c.topModel.name, detail: "most used", value: tokens(c.topModel.tokens), fraction: null }]
    : [];

  const lim = c.limits;
  // A window that reset after the reading was taken, with Claude used since, has an
  // unknown percentage: show tokens rather than a false "0 %". (A reset with
  // no activity since really is 0 %.)
  const stale = (w: { resetsAt: number | null } | null | undefined) =>
    !!w && w.resetsAt !== null && w.resetsAt <= now && (lim?.updatedAt ?? 0) < w.resetsAt && (c.lastActivity ?? 0) > w.resetsAt;
  if (lim?.fiveHour && !stale(lim.fiveHour)) {
    const session = windowRow("Session", lim.fiveHour, now);
    const rows = [session];
    if (lim.sevenDay && !stale(lim.sevenDay)) rows.push(windowRow("Weekly", lim.sevenDay, now));
    return { primary: session, rows: [...rows, ...model] };
  }

  const live = c.session.resetsAt !== null && c.session.resetsAt > now;
  const sessionTokens = live ? c.session.tokens : 0;
  const session: UsageRow = {
    label: "Session",
    detail: live ? until(c.session.resetsAt, now) : "idle",
    value: tokens(sessionTokens),
    fraction: c.sessionPeak > 0 ? sessionTokens / c.sessionPeak : 0,
  };
  const delta = c.week.previous > 0 ? Math.round(((c.week.tokens - c.week.previous) / c.week.previous) * 100) : null;
  const week: UsageRow = {
    label: "7 days",
    detail: delta === null ? "" : `${delta >= 0 ? "+" : "−"}${Math.abs(delta)}% wk`,
    value: tokens(c.week.tokens),
    fraction: c.week.tokens / Math.max(1, c.week.tokens, c.week.previous),
  };
  return { primary: session, rows: [session, week, ...model] };
}

export function windowLabel(minutes: number): string {
  if (minutes === 300) return "Session";
  if (minutes === 10_080) return "Weekly";
  if (minutes === 43_200) return "Monthly";
  return minutes % 1440 === 0 ? `${minutes / 1440} days` : `${Math.round(minutes / 60)} hours`;
}

/** Codex / ChatGPT: the plan's real rate-limit windows, plus the plan name. */
export function codexRows(c: CodexUsage, now: number): { primary: UsageRow; rows: UsageRow[] } {
  const rows = c.limits.map((l) => windowRow(windowLabel(l.windowMinutes), l, now));
  if (c.plan) rows.push({ label: "Plan", detail: "", value: c.plan[0]!.toUpperCase() + c.plan.slice(1), fraction: null });
  return { primary: rows[0]!, rows };
}

/** AI Limits: the most pressing window of each assistant (highest percentage), one row each. */
export function limitsRow(label: string, c: ClaudeUsage | CodexUsage | null | undefined, now: number): Omit<UsageRow, "icon"> {
  if (!c) return { label, detail: "", value: "—", fraction: null };
  const { primary, rows } = "limits" in c && Array.isArray(c.limits) ? codexRows(c as CodexUsage, now) : claudeRows(c as ClaudeUsage, now);
  const percent = rows.filter((r) => r.fraction !== null && r.value.endsWith("%"));
  const worst = percent.reduce<UsageRow | null>((a, r) => (!a || (r.fraction ?? 0) > (a.fraction ?? 0) ? r : a), null);
  return { ...(worst ?? primary), label };
}
