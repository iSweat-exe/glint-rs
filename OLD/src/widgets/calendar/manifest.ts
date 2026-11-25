import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "calendar",
  name: "Calendar",
  category: "productivity",
  icon: "🗓️",
  description: "Your next event and how soon it starts. Paste the iCal links of your Google, Outlook or iCloud calendars.",
  keywords: ["events", "agenda", "meeting", "google calendar", "outlook", "icloud", "ical", "ics"],
  sizes: { large: { w: 4, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  panel: "calendar",
  settingsSchema: [
    { type: "string", key: "urls", shared: "calendar.urls", local: true, label: "iCal links (one per line or comma)", default: "", placeholder: "https://calendar.google.com/…/basic.ics" },
  ],
};
