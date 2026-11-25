import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "clock-weather",
  name: "Clock & Weather",
  category: "clocks",
  icon: "⛅",
  description: "Time on red, date on black, current temperature.",
  keywords: ["time", "date", "temperature"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } },
  defaultSize: "small",
  dataSources: ["weather"],
  refreshInterval: 10 * 60_000,
  settingsSchema: [
    {
      type: "select",
      key: "format",
      label: "Time format",
      default: "24h",
      options: [
        { value: "24h", label: "24-hour" },
        { value: "12h", label: "12-hour" },
      ],
    },
  ],
  panel: "clock",
};
