import type { WidgetProps } from "../types";
import { TodayView } from "./view";

/** Gallery preview: Thursday Oct 1, 5:04 PM, sunny 36°, like the reference. */
const SAMPLE = new Date(2026, 9, 1, 17, 4);

export default function TodayPreview(_: WidgetProps) {
  return <TodayView date={SAMPLE} hour12 weather={{ temperature: 36, condition: "clear", isDay: true }} />;
}
