import type { WidgetProps } from "../types";
import type { HourStack } from "./kinds";
import { DayTimelineView } from "./view";

/** Tue 20 Oct, 6h 5m, 4 rounds: like the reference. */
const SAMPLE: Record<number, HourStack["kinds"]> = {
  8: { browse: 1500, build: 500, write: 300 },
  9: { browse: 2000, build: 700, talk: 500 },
  10: { browse: 1200, build: 900, write: 600, talk: 400 },
  11: { browse: 2400, play: 300, talk: 300 },
  12: { browse: 900, play: 700, write: 400, talk: 200 },
  13: { browse: 600, write: 500 },
  14: { browse: 2000, build: 600, talk: 600 },
  15: { browse: 1100, talk: 900, write: 400 },
};
const HOURS: HourStack[] = Array.from({ length: 24 }, (_, h) => ({ kinds: SAMPLE[h] ?? {} }));

export default function DayTimelinePreview({ size }: WidgetProps) {
  return (
    <DayTimelineView
      size={size}
      date={new Date(2026, 9, 20, 15, 20)}
      now={15.75}
      hours={HOURS}
      totalSeconds={6 * 3600 + 5 * 60}
      rounds={[
        { start: 8.1, end: 8.6 },
        { start: 9.1, end: 9.6 },
        { start: 10.1, end: 10.6 },
        { start: 14.1, end: 14.6 },
      ]}
      meetings={[9.5, 16]}
      sunrise={7.7}
      sunset={18.6}
    />
  );
}
