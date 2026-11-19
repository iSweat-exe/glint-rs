import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "today",
  name: "Today",
  category: "clocks",
  icon: "☀️",
  description: "Weekday, date, time and weather in a single tile.",
  keywords: ["date", "day", "time", "clock", "weather", "temperature"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  dataSources: ["weather"],
  refreshInterval: 10 * 60_000,
  settingsSchema: [
    {
      type: "select",
      key: "format",
      label: "Time format",
      default: "12h",
      options: [
        { value: "12h", label: "12-hour" },
        { value: "24h", label: "24-hour" },
      ],
    },
  ],
  panel: "clock",
};
