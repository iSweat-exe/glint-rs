import { useMemo } from "react";
import { usePoll } from "../../components/widget-kit/usePoll";
import { isTauri, web, type CalendarEvent } from "../../lib/tauri";
import type { WidgetSettings } from "../types";
import { messages } from "../../i18n";

/** Fetched calendars, plus "local": events added from the panel, stored in the widget's settings. */
export type CalSource = CalendarEvent["source"] | "local";

export interface CalEvent {
  id: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  source: CalSource;
  location?: string;
}

/** Shape persisted under `settings.localEvents`. */
export interface LocalEvent {
  id: string;
  title: string;
  start: number;
  end: number;
  allDay?: boolean;
}

/** Where an event comes from, as the agenda names it. */
export function sourceName(source: CalSource): string {
  const t = messages().calendar;
  return { google: t.google, outlook: "Outlook", icloud: "iCloud", ics: t.ics, local: t.thisPc }[source];
}

export function parseUrls(settings: WidgetSettings): string[] {
  return String(settings.urls ?? "")
    .split(/[\s,]+/)
    .map((u) => u.trim())
    .filter(Boolean);
}

export function readLocal(raw: unknown): LocalEvent[] {
  if (!Array.isArray(raw)) return [];
  return raw.filter(
    (e): e is LocalEvent => !!e && typeof e === "object" && typeof e.title === "string" && typeof e.start === "number" && typeof e.end === "number",
  );
}

/** Browser preview only (no shell to fetch iCal links): a believable month around today. */
function browserSample(): CalEvent[] {
  const at = (dayOffset: number, h: number, m = 0) => {
    const d = new Date();
    d.setDate(d.getDate() + dayOffset);
    d.setHours(h, m, 0, 0);
    return d.getTime();
  };
  const day = (dayOffset: number) => at(dayOffset, 0);
  const ev = messages().samples.events.split("|");
  const rows: Omit<CalEvent, "id">[] = [
    { title: ev[0] ?? "", start: at(0, 10), end: at(0, 10, 15), allDay: false, source: "google", location: "Zoom" },
    { title: ev[1] ?? "", start: at(0, 16, 5), end: at(0, 17), allDay: false, source: "google", location: messages().samples.room },
    { title: ev[2] ?? "", start: at(-6, 11), end: at(-6, 11, 30), allDay: false, source: "outlook", location: "Teams" },
    { title: ev[3] ?? "", start: at(-3, 9, 30), end: at(-3, 10, 15), allDay: false, source: "icloud" },
    { title: ev[4] ?? "", start: at(1, 9), end: at(1, 10), allDay: false, source: "google", location: "Zoom" },
    { title: ev[5] ?? "", start: at(2, 14), end: at(2, 15, 30), allDay: false, source: "outlook", location: messages().samples.boardRoom },
    { title: ev[6] ?? "", start: day(3), end: day(4), allDay: true, source: "ics" },
    { title: ev[7] ?? "", start: at(5, 20), end: at(5, 22), allDay: false, source: "icloud" },
    { title: ev[8] ?? "", start: day(8), end: day(9), allDay: true, source: "ics" },
    { title: ev[9] ?? "", start: at(8, 15), end: at(8, 15, 45), allDay: false, source: "google", location: "Meet" },
  ];
  return rows.map((r, i) => ({ ...r, id: `sample:${i}` }));
}

/**
 * Every event the calendar widget knows: its iCal links (fetched by Rust,
 * cached by key so the dock widget and the panel share one fetch) plus the
 * events added locally from the panel.
 */
export function useCalendarEvents(settings: WidgetSettings) {
  const urls = parseUrls(settings);
  const key = urls.length && isTauri ? `cal:${urls.join("|")}` : null;
  const { data, error, updatedAt, retry } = usePoll(key, () => web.calendar(urls), 10 * 60_000);
  const rawLocal = settings.localEvents;

  const local = useMemo(() => readLocal(rawLocal), [rawLocal]);
  const events = useMemo(() => {
    // The same event can come from two links (a shared Google calendar added
    // twice): keep one, so the agenda has no duplicate rows (or React keys).
    const seen = new Set<string>();
    const remote: CalEvent[] = isTauri
      ? (data ?? [])
          .map((e) => ({ ...e, id: `${e.source}:${e.start}:${e.end}:${e.title}` }))
          .filter((e) => (seen.has(e.id) ? false : (seen.add(e.id), true)))
      : browserSample();
    const mine: CalEvent[] = local.map((e) => ({ ...e, allDay: !!e.allDay, source: "local" }));
    return [...remote, ...mine].sort((a, b) => a.start - b.start || Number(b.allDay) - Number(a.allDay));
  }, [data, local]);

  const sources = useMemo(() => [...new Set(events.map((e) => e.source))], [events]);
  const hasRemote = !isTauri || urls.length > 0;
  const status = !hasRemote && !local.length ? messages().widgets.addIcal : error && !data ? messages().widgets.calendarFailed : data || !isTauri || !key ? messages().widgets.noUpcoming : messages().common.loading;

  return { events, local, sources, status, error, updatedAt, retry };
}
