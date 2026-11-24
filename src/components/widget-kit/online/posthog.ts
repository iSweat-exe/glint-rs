import type { SettingField, WidgetSettings } from "../../../widgets/types";
import { dateTime, time } from "../../../i18n/intl";
import { fmt, getLocale, messages, strings } from "../../../i18n";
import { dayAgo } from "../ChartTip";
import { ui } from "./posthog.i18n";
import { useOnline } from "./useOnline";

/** The account, set up once for every PostHog widget. */
export const posthogAccount: SettingField[] = [
  {
    type: "select",
    key: "host",
    shared: "posthog.host",
    label: "Region",
    default: "us",
    options: [
      { value: "us", label: "US Cloud" },
      { value: "eu", label: "EU Cloud" },
    ],
  },
  { type: "string", key: "project", shared: "posthog.project", label: "Project ID", default: "", placeholder: "12345" },
  {
    type: "secret",
    key: "key",
    label: "Personal API key",
    default: "",
    secret: "posthog.key",
    placeholder: "phx_…",
    help: "PostHog > Settings > Personal API keys, with the Query (read) scope. The project ID is under Project settings.",
  },
];

export type Metric = "users" | "events" | "cumulative";
export type Period = "24h" | "7d" | "30d" | "all";
export const PERIODS: Period[] = ["24h", "7d", "30d", "all"];

/**
 * The account, then what this widget shows. The defaults are what the
 * widgets showed before they had a choice: `$pageview` over 7 days.
 */
export function posthogSettings(metric: Metric): SettingField[] {
  return [
    ...posthogAccount,
    { type: "string", key: "event", label: "Event", default: "$pageview", placeholder: "App Started (empty: all)" },
    {
      type: "select",
      key: "metric",
      label: "Measure",
      default: metric,
      options: [
        { value: "users", label: "Unique users" },
        { value: "events", label: "Number of events" },
        { value: "cumulative", label: "Users in total (cumulative)" },
      ],
    },
    {
      type: "select",
      key: "period",
      label: "Period",
      default: "7d",
      options: [
        { value: "24h", label: "24 hours" },
        { value: "7d", label: "7 days" },
        { value: "30d", label: "30 days" },
        { value: "all", label: "All time" },
      ],
    },
    { type: "string", key: "insight", label: "Insight (optional)", default: "", placeholder: "Its ID or link, used instead of the event" },
  ];
}

type Unit = "hour" | "day" | "week";
type Rows = [string | number | null, number][];

/** Rust's answer for an event: rows of [points back, value], and [total, before, users before the curve]. */
interface EventAnswer {
  mode: "event";
  unit: Unit;
  buckets: number;
  series: [number, number][] | null;
  totals: [number, number, number] | null;
  country?: Rows | null;
  os?: Rows | null;
}

interface InsightSeries {
  label: string | null;
  breakdown: unknown;
  data: number[];
  days: string[];
  count: number | null;
  aggregated: number | null;
}

/** A saved insight, trimmed by Rust to what is drawn. */
interface InsightAnswer {
  mode: "insight";
  name: string;
  display: string;
  series: InsightSeries[];
}

type Answer = EventAnswer | InsightAnswer;

export interface Slice {
  label: string;
  value: number;
}

export interface PostHogStats {
  /** The headline number. */
  value: number;
  /** Change in %, when there is something to compare with. */
  delta?: number;
  /** For "users in total": who arrived during the period. */
  gained?: number;
  /** The curve, oldest first, and what each point is. */
  curve: number[];
  labels: string[];
  unit: Unit;
  cumulative: boolean;
  /** An insight's name (nothing for an event). */
  insight?: string;
  /** An insight's breakdown, or where the users come from (panel only). */
  slices: Slice[];
  countries: Slice[] | null;
  systems: Slice[] | null;
}

const change = (now: number, before: number) => (before > 0 ? Math.round(((now - before) / before) * 100) : 0);
const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : Number(v) || 0);

let regions: Intl.DisplayNames | null = null;
let regionsLocale = "";
/** "FR" -> "France", in the language in use. */
export function countryName(code: string): string {
  if (!/^[A-Z]{2}$/.test(code)) return code;
  try {
    if (!regions || regionsLocale !== getLocale()) {
      regionsLocale = getLocale();
      regions = new Intl.DisplayNames([regionsLocale], { type: "region" });
    }
    return regions.of(code) ?? code;
  } catch {
    return code;
  }
}

/** What point `back` steps before now is called. */
function pointLabel(unit: Unit, back: number): string {
  const t = strings(ui);
  if (unit === "hour") {
    if (back === 0) return t.now;
    const d = new Date();
    d.setHours(d.getHours() - back, 0, 0, 0);
    return `${time(d)} · ${fmt(t.hoursAgo, { n: back })}`;
  }
  if (unit === "day") return back === 0 ? messages().common.today : dayAgo(back);
  const d = new Date();
  d.setDate(d.getDate() - back * 7);
  return fmt(t.weekOf, { date: dateTime(d, { month: "short", day: "numeric", year: "numeric" }) });
}

function slices(rows: Rows | null | undefined, country = false): Slice[] | null {
  if (!rows) return null;
  const unknown = strings(ui).unknown;
  return rows.map(([k, v]) => {
    const label = k === null || k === "" ? unknown : String(k);
    return { label: country ? countryName(label) : label, value: num(v) };
  });
}

function shapeEvent(a: EventAnswer, metric: Metric): PostHogStats | null {
  if (!a.totals) return null;
  const n = Math.max(2, a.buckets || 14);
  let curve = new Array<number>(n).fill(0);
  for (const [back, v] of a.series ?? []) if (back >= 0 && back < n) curve[n - 1 - back] = num(v);
  const [total, before, base] = a.totals.map(num) as [number, number, number];
  const cumulative = metric === "cumulative";
  if (cumulative) {
    let sum = base;
    curve = curve.map((v) => (sum += v));
  }
  // All time: start at the first week with something in it.
  let first = 0;
  if (a.unit === "week") {
    while (first < curve.length - 2 && curve[first] === 0) first++;
    curve = curve.slice(first);
  }
  const labels = curve.map((_, i) => pointLabel(a.unit, curve.length - 1 - i));
  return {
    value: total,
    delta: change(total, before),
    ...(cumulative ? { gained: total - before } : {}),
    curve,
    labels,
    unit: a.unit,
    cumulative,
    slices: [],
    countries: slices(a.country, true),
    systems: slices(a.os),
  };
}

function dayLabel(day: string): string {
  const d = new Date(day.includes(" ") || day.includes("T") ? day.replace(" ", "T") : `${day}T00:00:00`);
  if (Number.isNaN(d.getTime())) return day;
  const hourly = /[ T]\d{2}:\d{2}/.test(day) && !/[ T]00:00(:00)?$/.test(day);
  return hourly ? dateTime(d, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" }) : dateTime(d, { month: "short", day: "numeric" });
}

function shapeInsight(a: InsightAnswer): PostHogStats | null {
  const series = a.series ?? [];
  if (!series.length) return null;
  const cumulative = /Cumulative/i.test(a.display);
  const world = /WorldMap/i.test(a.display);
  const lastOf = (s: InsightSeries) => num(s.data.at(-1));
  const valueOf = (s: InsightSeries) => (cumulative && s.data.length ? lastOf(s) : s.aggregated != null ? num(s.aggregated) : s.count != null ? num(s.count) : s.data.reduce((x, y) => x + num(y), 0));
  // Several series: added up for the curve, one slice each.
  const width = Math.max(0, ...series.map((s) => s.data.length));
  const curve = width >= 2 ? Array.from({ length: width }, (_, i) => series.reduce((sum, s) => sum + num(s.data[i - (width - s.data.length)]), 0)) : [];
  const days = series.find((s) => s.data.length === width)?.days ?? [];
  const labels = curve.map((_, i) => (days[i] ? dayLabel(String(days[i])) : ""));
  const parts: Slice[] =
    series.length > 1
      ? series
          .map((s) => {
            const raw = s.breakdown != null && s.breakdown !== "" ? (Array.isArray(s.breakdown) ? s.breakdown.join(", ") : String(s.breakdown)) : (s.label ?? "");
            const label = raw === "$$_posthog_breakdown_null_$$" || raw === "" ? strings(ui).unknown : world ? countryName(raw) : raw;
            return { label, value: valueOf(s) };
          })
          .sort((x, y) => y.value - x.value)
      : [];
  const value = series.length > 1 ? parts.reduce((x, s) => x + s.value, 0) : valueOf(series[0]!);
  const delta = cumulative && curve.length >= 2 ? change(curve.at(-1)!, curve[0]!) : undefined;
  return {
    value,
    ...(delta !== undefined ? { delta } : {}),
    curve,
    labels,
    unit: "day",
    cumulative,
    insight: a.name || strings(ui).insight,
    slices: parts,
    countries: null,
    systems: null,
  };
}

export function shape(a: Answer | { days?: unknown; totals?: unknown }, metric: Metric = "users"): PostHogStats | null {
  if ("mode" in a && a.mode === "insight") return shapeInsight(a);
  if ("mode" in a && a.mode === "event") return shapeEvent(a, metric);
  return null;
}

/** What the widget asks Rust for, from its settings. */
export interface PostHogQuery {
  host: string;
  project: string;
  event: string;
  metric: Metric;
  period: Period;
  insight: string;
}

export function queryOf(settings: WidgetSettings, fallbackMetric: Metric = "users"): PostHogQuery {
  const metric = String(settings.metric ?? fallbackMetric);
  const period = String(settings.period ?? "7d");
  return {
    host: String(settings.host ?? "us"),
    project: String(settings.project ?? "").trim(),
    event: String(settings.event ?? "$pageview").trim(),
    metric: (["users", "events", "cumulative"].includes(metric) ? metric : fallbackMetric) as Metric,
    period: (PERIODS as string[]).includes(period) ? (period as Period) : "7d",
    insight: String(settings.insight ?? "").trim(),
  };
}

export function periodName(p: Period): string {
  const t = strings(ui);
  return { "24h": t.p24h, "7d": t.p7d, "30d": t.p30d, all: t.pAll }[p];
}

/** The line under the number: "visitors · 7 days" by default, "App Started · 30 days", an insight's name. */
export function caption(q: PostHogQuery, stats: PostHogStats | null): string {
  if (stats?.insight) return stats.insight;
  const t = strings(ui);
  if (q.metric === "cumulative") return t.totalUsers;
  if (q.metric === "users" && q.event === "$pageview" && q.period === "7d") return messages().widgets.visitors7;
  const what = q.metric === "users" ? t.users : q.event && q.event !== "$pageview" ? q.event : t.events;
  return `${what} · ${periodName(q.period)}`;
}

/**
 * One request per set of settings, shared by every PostHog widget that
 * shows the same thing. `detail` adds the countries and systems (the panel).
 */
export function usePostHog(settings: WidgetSettings, opts: { fallbackMetric?: Metric; detail?: boolean } = {}) {
  const q = queryOf(settings, opts.fallbackMetric);
  const params = q.project ? { host: q.host, project: q.project, event: q.event, metric: q.metric, period: q.period, insight: q.insight, ...(opts.detail ? { detail: "1" } : {}) } : null;
  const polled = useOnline<Answer>("posthog", params);
  return { ...polled, stats: polled.data ? shape(polled.data, q.metric) : null, project: q.project, query: q };
}

export interface InsightEntry {
  id: number;
  short_id: string;
  name: string;
}

/** The project's saved insights, for the panel's picker. */
export function usePostHogInsights(settings: WidgetSettings, enabled: boolean) {
  const q = queryOf(settings);
  const polled = useOnline<{ insights: InsightEntry[] }>("posthog", enabled && q.project ? { host: q.host, project: q.project, action: "insights" } : null, 30 * 60_000);
  return polled.data?.insights ?? [];
}

const SAMPLE_CURVE = [210, 236, 228, 250, 244, 230, 268, 274, 262, 290, 284, 302, 296, 318];

export const SAMPLE_STATS: PostHogStats = {
  value: 3_812,
  delta: 12,
  curve: SAMPLE_CURVE,
  labels: SAMPLE_CURVE.map((_, i) => dayAgo(SAMPLE_CURVE.length - 1 - i)),
  unit: "day",
  cumulative: false,
  slices: [],
  countries: [
    { label: "United States", value: 1_204 },
    { label: "France", value: 612 },
    { label: "Germany", value: 488 },
    { label: "Japan", value: 301 },
    { label: "Brazil", value: 197 },
  ],
  systems: [
    { label: "Windows", value: 3_102 },
    { label: "Linux", value: 488 },
    { label: "Mac OS X", value: 222 },
  ],
};

/** Pageviews for the chart widget's preview. */
export const SAMPLE_VIEWS: PostHogStats = { ...SAMPLE_STATS, value: 11_407, delta: 9, curve: [620, 700, 680, 760, 740, 690, 810, 830, 790, 880, 860, 920, 900, 960] };
