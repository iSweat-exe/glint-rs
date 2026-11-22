import { describe, expect, it } from "vitest";
import { chosenIds, HOLD, homeError, pick, SAMPLE, stateText, withHeld, type HomeDevice } from "./api";

const desk = SAMPLE[0]!; // Hue light, on at 64 %
const living = SAMPLE[1]!; // HA light, off
const temp = SAMPLE[3]!; // sensor

describe("chosenIds", () => {
  it("keeps only device ids, in order", () => {
    expect(chosenIds({ devices: ["hue:a", 3, "ha:light.x", "evil:x"] })).toEqual(["hue:a", "ha:light.x"]);
    expect(chosenIds({})).toEqual([]);
  });
});

describe("withHeld", () => {
  const now = 1_000_000;

  it("lays a recent change over the reading, then lets the reading win", () => {
    const held = { [desk.id]: { on: false, at: now } };
    expect(withHeld([desk], held, now)[0]).toMatchObject({ on: false, brightness: null });
    expect(withHeld([desk], held, now + HOLD + 1)[0]).toMatchObject({ on: true, brightness: 64 });
  });

  it("brightness 0 is off, above 0 is on at that level", () => {
    expect(withHeld([living], { [living.id]: { brightness: 30, at: now } }, now)[0]).toMatchObject({ on: true, brightness: 30 });
    expect(withHeld([desk], { [desk.id]: { brightness: 0, at: now } }, now)[0]).toMatchObject({ on: false, brightness: null });
  });

  it("turning a dimmable light on shows it at full until the bridge says otherwise", () => {
    expect(withHeld([living], { [living.id]: { on: true, at: now } }, now)[0]).toMatchObject({ on: true, brightness: 100 });
  });
});

describe("pick", () => {
  it("keeps the chosen order and marks devices that are gone", () => {
    const rows = pick({ devices: [desk, living], errors: [] }, [living.id, "ha:light.removed", desk.id]);
    expect(rows.map((r) => r.id)).toEqual([living.id, "ha:light.removed", desk.id]);
    expect(rows[1]).toEqual({ id: "ha:light.removed", missing: true });
  });

  it("shows a down service's devices offline under their last known name", () => {
    pick({ devices: [desk], errors: [] }, [desk.id]);
    const [row] = pick({ devices: [], errors: [{ source: "hue", message: "Can't reach the Hue bridge" }] }, [desk.id]);
    expect(row).toMatchObject({ id: desk.id, name: "Desk", reachable: false, on: null });
  });
});

describe("stateText", () => {
  const off: HomeDevice = { ...desk, reachable: false };
  it("says what a person would", () => {
    expect(stateText(desk)).toBe("64%");
    expect(stateText(living)).toBe("Off");
    expect(stateText(SAMPLE[2]!)).toBe("On");
    expect(stateText(temp)).toBe("20.5 °C");
    expect(stateText(SAMPLE[4]!)).toBe("Closed");
    expect(stateText(off)).toBe("Offline");
  });
});

describe("homeError", () => {
  it("turns codes into words", () => {
    expect(homeError(null, "unconfigured")).toBe("Connect Home Assistant or Hue");
    expect(homeError("hue", "press")).toBe("Press the button on the bridge");
    expect(homeError("ha", "Home Assistant refused the token.")).toBe("Home Assistant refused the token.");
  });
});
