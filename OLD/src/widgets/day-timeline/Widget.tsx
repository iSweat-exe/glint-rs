import { useMemo } from "react";
import { useNow } from "../../components/widget-kit/useNow";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import { useWidgetData } from "../../data/useWidgetData";
import { useLayout } from "../../store/layout";
import type { WidgetItem } from "../../store/layoutModel";
import { useCalendarEvents } from "../calendar/data";
import { useFocusLog } from "../pomodoro/model";
import type { WidgetProps } from "../types";
import { stackHours } from "./kinds";
import { DayTimelineView } from "./view";

const NO_SETTINGS = {};
const hhmm = (v: string | undefined) => {
  const m = v && /^(\d{1,2}):(\d{2})/.exec(v);
  return m ? Number(m[1]) + Number(m[2]) / 60 : null;
};

export default function DayTimelineWidget({ size }: WidgetProps) {
  const now = useNow("minute");
  const st = useWidgetData("screen-time");
  const { data: weather } = useWeather();
  const allRounds = useFocusLog((f) => f.rounds);
  // Meetings come from the dock's Calendar widget, if there is one.
  const calSettings = useLayout((l) => (l.items.find((i): i is WidgetItem => i.kind === "widget" && i.widgetId === "calendar")?.settings ?? NO_SETTINGS));
  const { events } = useCalendarEvents(calSettings);

  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const toH = (t: number) => (t - midnight) / 3_600_000;
  const hours = useMemo(() => stackHours(st.data?.hourApps, st.data?.hours), [st.data]);
  const rounds = allRounds.filter((r) => r.end > midnight && r.start < midnight + 86_400_000).map((r) => ({ start: toH(r.start), end: toH(r.end) }));
  const meetings = events.filter((e) => !e.allDay && e.start >= midnight && e.start < midnight + 86_400_000).map((e) => toH(e.start));

  return (
    <DayTimelineView
      size={size}
      date={now}
      now={now.getHours() + now.getMinutes() / 60}
      hours={hours}
      totalSeconds={st.data?.total ?? 0}
      rounds={rounds}
      meetings={meetings}
      sunrise={hhmm(weather?.sunrise)}
      sunset={hhmm(weather?.sunset)}
    />
  );
}
