import type { SettingField, WidgetSettings } from "../../../widgets/types";
import { useOnline } from "./useOnline";

/** Settings of every PostHog widget: the account is set up once for all of them. */
export const posthogSettings: SettingField[] = [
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

/** Rust's answer: rows of [day, pageviews, visitors], and [visitors 7d, visitors before, views 7d, views before]. */
interface Answer {
  days: [string, number, number][] | null;
  totals: [number, number, number, number] | null;
}

export interface PostHogStats {
  visitors: number;
  visitorsDelta: number;
  views: number;
  viewsDelta: number;
  /** The last 14 days, oldest first; days without traffic count 0. */
  dailyViews: number[];
  dailyVisitors: number[];
}

const change = (now: number, before: number) => (before > 0 ? Math.round(((now - before) / before) * 100) : 0);

function localDay(t: Date) {
  return `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, "0")}-${String(t.getDate()).padStart(2, "0")}`;
}

export function shape(a: Answer): PostHogStats | null {
  if (!a.totals) return null;
  const byDay = new Map((a.days ?? []).map(([d, views, visitors]) => [String(d).slice(0, 10), [views, visitors] as const]));
  const dailyViews: number[] = [];
  const dailyVisitors: number[] = [];
  for (let back = 13; back >= 0; back--) {
    const d = new Date();
    d.setDate(d.getDate() - back);
    const [views, visitors] = byDay.get(localDay(d)) ?? [0, 0];
    dailyViews.push(views);
    dailyVisitors.push(visitors);
  }
  const [visitors, visitorsBefore, views, viewsBefore] = a.totals;
  return { visitors, visitorsDelta: change(visitors, visitorsBefore), views, viewsDelta: change(views, viewsBefore), dailyViews, dailyVisitors };
}

/** One request per project, shared by every PostHog widget. */
export function usePostHog(settings: WidgetSettings) {
  const project = String(settings.project ?? "").trim();
  const host = String(settings.host ?? "us");
  const polled = useOnline<Answer>("posthog", project ? { host, project } : null);
  return { ...polled, stats: polled.data ? shape(polled.data) : null, project };
}

export const SAMPLE_STATS: PostHogStats = {
  visitors: 3_812,
  visitorsDelta: 12,
  views: 11_407,
  viewsDelta: 9,
  dailyViews: [620, 700, 680, 760, 740, 690, 810, 830, 790, 880, 860, 920, 900, 960],
  dailyVisitors: [210, 236, 228, 250, 244, 230, 268, 274, 262, 290, 284, 302, 296, 318],
};
