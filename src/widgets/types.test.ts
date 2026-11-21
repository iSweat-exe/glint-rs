import { describe, expect, it } from "vitest";
import { resolveSettings, type WidgetManifest } from "./types";

const manifest: WidgetManifest = {
  id: "demo",
  name: "Demo",
  category: "analytics",
  sizes: { small: { w: 1, h: 1 } },
  defaultSize: "small",
  settingsSchema: [
    { type: "string", key: "user", shared: "demo.user", label: "User", default: "" },
    { type: "number", key: "count", label: "Count", default: 3 },
  ],
};

describe("shared account settings", () => {
  it("every widget of a service reads the shared value", () => {
    expect(resolveSettings(manifest, {}, { "demo.user": "ada" })).toEqual({ user: "ada", count: 3 });
  });

  it("the shared value wins over an old per-widget one; other fields stay per widget", () => {
    expect(resolveSettings(manifest, { user: "old", count: 5 }, { "demo.user": "ada" })).toEqual({ user: "ada", count: 5 });
  });

  it("without a shared value, the widget's own (from before sharing) still shows", () => {
    expect(resolveSettings(manifest, { user: "old" }, {})).toEqual({ user: "old", count: 3 });
  });
});
