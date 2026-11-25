import { useNow } from "../../components/widget-kit/useNow";
import type { WidgetProps } from "../types";
import { useCalendarEvents } from "./data";
import { CalendarView } from "./view";

export default function CalendarWidget({ settings }: WidgetProps) {
  const { events, sources, status, error, updatedAt, retry } = useCalendarEvents(settings);
  const now = useNow("minute").getTime();
  const next = events.find((e) => e.end > now) ?? null;
  return <CalendarView event={next} sources={sources} now={now} empty={status} error={error} updatedAt={updatedAt} onRetry={retry} />;
}
