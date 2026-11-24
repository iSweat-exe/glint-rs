import { posthogSettings } from "../../components/widget-kit/online/posthog";
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "posthog",
  name: "PostHog",
  category: "analytics",
  icon: "🦔",
  description: "Unique visitors this week from PostHog, with the trend.",
  keywords: ["analytics", "posthog", "visitors", "traffic", "product"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: posthogSettings("users"),
  panel: "posthog",
};
