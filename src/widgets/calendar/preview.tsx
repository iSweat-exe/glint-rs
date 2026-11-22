import type { WidgetProps } from "../types";
import { CalendarView } from "./view";
import { messages } from "../../i18n";

export default function CalendarPreview(_: WidgetProps) {
  const now = new Date(2025, 0, 21, 15, 42).getTime(); // a Tuesday
  return (
    <CalendarView
      event={{ title: messages().samples.events.split("|")[1] ?? "", start: now + 23 * 60_000, end: now + 83 * 60_000, allDay: false, source: "google" }}
      sources={["ics", "google", "icloud"]}
      now={now}
      empty=""
    />
  );
}
