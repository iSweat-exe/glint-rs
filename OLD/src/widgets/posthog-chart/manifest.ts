import { posthogSettings } from "../../components/widget-kit/online/posthog";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "posthog-chart",
  name: "PostHog Chart",
  category: "analytics",
  icon: "🦔",
  description: "Your pageviews over 14 days from PostHog, with the week's total and its change.",
  keywords: ["analytics", "posthog", "pageviews", "chart", "traffic"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: posthogSettings("events"),
  panel: "posthog",
};
