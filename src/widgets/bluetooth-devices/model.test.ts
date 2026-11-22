import { describe, expect, it } from "vitest";
import type { BluetoothDevice } from "../../lib/tauri";
import { emptyReason, levelColor, levelText, pick } from "./model";

const dev = (id: string, battery: number | null, connected = true): BluetoothDevice => ({ id, name: id, kind: "other", connected, battery });

describe("emptyReason", () => {
  it("names each empty state", () => {
    expect(emptyReason(null)).toBe("loading");
    expect(emptyReason({ radio: false, devices: [dev("a", 50)] })).toBe("off");
    expect(emptyReason({ radio: null, devices: [] })).toBe("no-adapter");
    expect(emptyReason({ radio: true, devices: [] })).toBe("no-paired");
    expect(emptyReason({ radio: true, devices: [dev("a", null, false)] })).toBe("none-connected");
    expect(emptyReason({ radio: true, devices: [dev("a", null)] })).toBeNull();
  });
});

describe("pick", () => {
  const list = [dev("a", null), dev("b", 80), dev("c", 30), dev("d", 10, false), dev("e", 60)];

  it("shows the emptiest connected battery when there is one slot", () => {
    expect(pick(list, 1).map((d) => d.id)).toEqual(["c"]);
    expect(pick([dev("a", null), dev("d", 10, false)], 1).map((d) => d.id)).toEqual(["a"]);
  });

  it("keeps the given order, devices with a level first, connected only", () => {
    expect(pick(list, 3).map((d) => d.id)).toEqual(["b", "c", "e"]);
    expect(pick(list, 9).map((d) => d.id)).toEqual(["b", "c", "e", "a"]);
  });
});

describe("level", () => {
  it("formats and colours", () => {
    expect(levelText(dev("a", null))).toBe("—");
    expect(levelText(dev("a", 7))).toBe("7%");
    expect(levelColor(dev("a", 20))).toBe("var(--sys-red)");
    expect(levelColor(dev("a", 21))).toBe("var(--sys-green)");
    expect(levelColor(dev("a", null))).toBe("var(--sys-green)");
  });
});
