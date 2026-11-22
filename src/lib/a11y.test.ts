import { afterEach, describe, expect, it, vi } from "vitest";
import { announce, arrowTarget } from "./a11y";
import { itemAccessibleName, keyboardNeighbour } from "../components/dock/DockItemView";
import { makeApp, makeFolder, makeSeparator, makeWidget, type DockItem } from "../store/layoutModel";

describe("arrowTarget", () => {
  it("moves and wraps along a horizontal toolbar", () => {
    expect(arrowTarget("ArrowRight", 0, 3)).toBe(1);
    expect(arrowTarget("ArrowRight", 2, 3)).toBe(0);
    expect(arrowTarget("ArrowLeft", 0, 3)).toBe(2);
    expect(arrowTarget("Home", 2, 3)).toBe(0);
    expect(arrowTarget("End", 0, 3)).toBe(2);
  });

  it("ignores the other axis and unrelated keys", () => {
    expect(arrowTarget("ArrowDown", 0, 3)).toBeNull();
    expect(arrowTarget("ArrowRight", 0, 3, "vertical")).toBeNull();
    expect(arrowTarget("a", 0, 3)).toBeNull();
    expect(arrowTarget("ArrowRight", 0, 0)).toBeNull();
  });

  it("starts from the first item when nothing has focus yet", () => {
    expect(arrowTarget("ArrowRight", -1, 3)).toBe(0);
    expect(arrowTarget("ArrowUp", -1, 3, "both")).toBe(2);
  });
});

describe("keyboardNeighbour", () => {
  const apps = makeWidget("apps", "large");
  const a = makeApp({ name: "A", path: "a.exe" });
  const b = makeApp({ name: "B", path: "b.exe" });
  const cpu = makeWidget("cpu", "small");
  const items: DockItem[] = [cpu, apps, a, b];

  it("stays among the items that sort together", () => {
    expect(keyboardNeighbour(items, a.instanceId, 1)?.instanceId).toBe(b.instanceId);
    expect(keyboardNeighbour(items, a.instanceId, -1)).toBeUndefined();
    expect(keyboardNeighbour(items, cpu.instanceId, 1)?.instanceId).toBe(apps.instanceId);
  });

  it("is undefined for an unknown item", () => {
    expect(keyboardNeighbour(items, "nope", 1)).toBeUndefined();
  });
});

describe("itemAccessibleName", () => {
  it("names apps, folders and separators with their state", () => {
    expect(itemAccessibleName(makeApp({ name: "Edge", path: "msedge.exe" }), true)).toBe("Edge, running");
    expect(itemAccessibleName(makeApp({ name: "Edge", path: "msedge.exe" }), false)).toBe("Edge");
    expect(itemAccessibleName(makeFolder("Work", [{ name: "A", path: "a.exe" }]), false)).toBe("Work, folder, 1 app");
    expect(itemAccessibleName(makeSeparator(), false)).toBe("Separator");
  });
});

describe("announce", () => {
  afterEach(() => vi.useRealTimers());

  it("writes to one polite live region and drops quick repeats", () => {
    vi.useFakeTimers();
    announce("Edge removed");
    vi.advanceTimersToNextFrame();
    const regions = document.querySelectorAll("[data-a11y-live]");
    expect(regions).toHaveLength(1);
    expect(regions[0]!.getAttribute("aria-live")).toBe("polite");
    expect(regions[0]!.textContent).toBe("Edge removed");
    regions[0]!.textContent = "";
    announce("Edge removed");
    vi.advanceTimersToNextFrame();
    expect(regions[0]!.textContent).toBe("");
  });
});
