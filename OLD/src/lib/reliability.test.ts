import { describe, expect, it } from "vitest";
import { failureText } from "../components/widget-kit/Freshness";
import { MAX_BACKOFF, nextDelay } from "../components/widget-kit/usePoll";
import { CLAUDE_CONSENT_VERSION, claudeLiveAllowed } from "../store/layoutModel";
import { shouldWrite } from "./log";
import { migrateStorage, plan } from "./migrateStorage";

describe("backoff after failures", () => {
  const mid = () => 0.5; // no jitter
  it("keeps the normal interval while things work", () => {
    expect(nextDelay(30_000, 0, mid)).toBe(30_000);
  });
  it("doubles per failure", () => {
    expect(nextDelay(30_000, 1, mid)).toBe(60_000);
    expect(nextDelay(30_000, 3, mid)).toBe(240_000);
  });
  it("is capped, so a dead service is still retried", () => {
    expect(nextDelay(30_000, 50, mid)).toBe(MAX_BACKOFF);
  });
  it("never waits less than the normal interval for slow polls", () => {
    expect(nextDelay(60 * 60_000, 4, mid)).toBe(60 * 60_000);
  });
  it("jitters ±10 % so clients drift apart", () => {
    expect(nextDelay(30_000, 1, () => 0)).toBe(54_000);
    expect(nextDelay(30_000, 1, () => 1)).toBe(66_000);
  });
});

describe("failure messages", () => {
  const online = () => Object.defineProperty(navigator, "onLine", { value: true, configurable: true });
  it("explains the usual failures in plain words", () => {
    online();
    expect(failureText("Binance", "Binance 503")).toBe("Binance is having trouble · retrying");
    expect(failureText("osu!", "the key was refused")).toBe("Check your osu! key in settings");
    expect(failureText("GitHub", "HTTP 401")).toBe("Check your GitHub key in settings");
    expect(failureText("Binance", "Unknown pair")).toBe("Binance couldn't find that account");
    expect(failureText("X", "429 Too Many Requests")).toBe("X asked to slow down · retrying later");
    expect(failureText("X", "request timed out")).toBe("X isn't answering · retrying");
    expect(failureText("X", "connection reset")).toBe("Can't reach X · retrying");
  });
  it("does not read a port or a year as an HTTP status", () => {
    online();
    expect(failureText("X", "failed at 2025-01-06")).toBe("Can't reach X · retrying");
  });
  it("says offline first", () => {
    Object.defineProperty(navigator, "onLine", { value: false, configurable: true });
    expect(failureText("Binance", "Binance 503")).toBe("Offline · retrying soon");
    online();
  });
});

describe("log folding", () => {
  it("writes a line once per window and counts the repeats", () => {
    const m = new Map<string, { at: number; count: number }>();
    expect(shouldWrite(m, "a", 0, 1000)).toEqual({ write: true, folded: 0 });
    expect(shouldWrite(m, "a", 10, 1000).write).toBe(false);
    expect(shouldWrite(m, "a", 20, 1000).write).toBe(false);
    expect(shouldWrite(m, "b", 30, 1000).write).toBe(true);
    expect(shouldWrite(m, "a", 2000, 1000)).toEqual({ write: true, folded: 2 });
  });
});

describe("storage rename", () => {
  it("moves old keys, and an existing new key wins", () => {
    expect(plan(["opendock:whats-new", "open-dock:focus-rounds", "glint:last:x", "opendock:last:x", "theme"])).toEqual([
      ["opendock:whats-new", "glint:whats-new"],
      ["open-dock:focus-rounds", "glint:focus-rounds"],
      ["opendock:last:x", ""],
    ]);
  });
  it("applies to a real Storage", () => {
    localStorage.clear();
    localStorage.setItem("opendock:whats-new", "0.1.0");
    localStorage.setItem("glint:last:x", "new");
    localStorage.setItem("opendock:last:x", "old");
    migrateStorage(localStorage);
    expect(localStorage.getItem("glint:whats-new")).toBe("0.1.0");
    expect(localStorage.getItem("glint:last:x")).toBe("new");
    expect(localStorage.getItem("opendock:whats-new")).toBeNull();
    expect(localStorage.getItem("opendock:last:x")).toBeNull();
  });
});

describe("Claude live usage needs consent", () => {
  it("is off without a current consent, even when switched on", () => {
    expect(claudeLiveAllowed({ claudeLive: true })).toBe(false);
    expect(claudeLiveAllowed({ claudeLive: true, claudeConsent: CLAUDE_CONSENT_VERSION - 1 })).toBe(false);
    expect(claudeLiveAllowed({ claudeLive: false, claudeConsent: CLAUDE_CONSENT_VERSION })).toBe(false);
    expect(claudeLiveAllowed({ claudeLive: true, claudeConsent: CLAUDE_CONSENT_VERSION })).toBe(true);
  });
});

describe("volume mixer", () => {
  it("keeps what the user just set until a reading catches up", async () => {
    const { withHeld } = await import("../components/dock/panels/AudioPanel");
    const rows = [{ key: "spotify.exe", name: "Spotify", path: "", volume: 40, muted: false, peak: 0, active: true }];
    expect(withHeld(rows, { "spotify.exe": { volume: 80, at: 1000 } }, 1500)[0]?.volume).toBe(80);
    expect(withHeld(rows, { "spotify.exe": { muted: true, at: 1000 } }, 1500)[0]).toMatchObject({ volume: 40, muted: true });
    expect(withHeld(rows, { "spotify.exe": { volume: 80, at: 1000 } }, 3000)[0]?.volume).toBe(40);
  });
});
