import { describe, expect, it } from "vitest";
import { claudeRows, codexRows, limitsRow, windowLabel } from "./rows";
import { tokens, until } from "./UsageView";

const NOW = 1_800_000_000_000;

describe("usage formatting", () => {
  it("formats token counts and countdowns", () => {
    expect(tokens(950)).toBe("950");
    expect(tokens(88_561_335)).toBe("88.6M");
    expect(tokens(635_975_692)).toBe("636M");
    expect(tokens(1_250_000_000)).toBe("1.3B");
    expect(until(NOW + 133 * 60_000, NOW)).toBe("2h 13m");
    expect(until(NOW - 1, NOW)).toBe("reset");
    expect(windowLabel(300)).toBe("Session");
    expect(windowLabel(43_200)).toBe("Monthly");
    expect(windowLabel(120)).toBe("2 hours");
  });
});

describe("claudeRows", () => {
  const base = {
    session: { tokens: 27_000_000, startedAt: NOW - 3_600_000, resetsAt: NOW + 3_600_000 },
    sessionPeak: 54_000_000,
    week: { tokens: 200_000_000, previous: 250_000_000 },
    topModel: { name: "Opus 5.5", tokens: 43_100_000 },
    lastActivity: NOW,
    limits: null,
  };

  it("compares the session with the 14-day peak and the week with the previous one", () => {
    const { primary, rows } = claudeRows(base, NOW);
    expect(primary).toMatchObject({ label: "Session", value: "27.0M", fraction: 0.5, detail: "1h 0m" });
    expect(rows[1]).toMatchObject({ label: "7 days", detail: "−20% wk", fraction: 0.8 });
    expect(rows[2]).toMatchObject({ label: "Opus 5.5", value: "43.1M", fraction: null });
  });

  it("uses the real plan percentages when the status line shares them", () => {
    const { primary, rows } = claudeRows(
      {
        ...base,
        limits: {
          fiveHour: { usedPercent: 100, resetsAt: NOW + 85 * 60_000 },
          sevenDay: { usedPercent: 37, resetsAt: NOW - 1 },
          updatedAt: NOW,
        },
      },
      NOW,
    );
    expect(primary).toMatchObject({ label: "Session", value: "100%", fraction: 1, detail: "1h 25m" });
    expect(rows[1]).toMatchObject({ label: "Weekly", value: "0%", detail: "reset" });
    expect(rows[2]).toMatchObject({ label: "Opus 5.5", detail: "most used" });
    expect(limitsRow("Claude", { ...base, limits: { fiveHour: { usedPercent: 41, resetsAt: null }, sevenDay: null, updatedAt: NOW } }, NOW)).toMatchObject({
      label: "Claude",
      value: "41%",
    });
    expect(limitsRow("ChatGPT", null, NOW)).toMatchObject({ value: "—", fraction: null });
  });

  it("falls back to tokens when the reading predates a reset and Claude was used since", () => {
    const old = { ...base, lastActivity: NOW, limits: { fiveHour: { usedPercent: 32, resetsAt: NOW - 3_600_000 }, sevenDay: null, updatedAt: NOW - 5 * 3_600_000 } };
    expect(claudeRows(old, NOW).primary.value).not.toMatch(/%$/);
    // No activity since the reset: 0 % is true.
    const quiet = { ...old, lastActivity: NOW - 4 * 3_600_000 };
    expect(claudeRows(quiet, NOW).primary).toMatchObject({ value: "0%", detail: "reset" });
  });

  it("AI Limits shows the most pressing window", () => {
    const c = { ...base, limits: { fiveHour: { usedPercent: 29, resetsAt: NOW + 60_000 }, sevenDay: { usedPercent: 81, resetsAt: NOW + 86_400_000 }, updatedAt: NOW } };
    expect(limitsRow("Claude", c, NOW)).toMatchObject({ label: "Claude", value: "81%" });
  });

  it("shows an idle session once its 5 hours are over", () => {
    const { primary } = claudeRows({ ...base, session: { ...base.session, resetsAt: NOW - 1 } }, NOW);
    expect(primary).toMatchObject({ detail: "idle", value: "0", fraction: 0 });
  });
});

describe("codexRows", () => {
  it("maps rate-limit windows and treats expired windows as reset", () => {
    const { primary, rows } = codexRows(
      {
        plan: "free",
        limits: [
          { usedPercent: 46, windowMinutes: 43_200, resetsAt: NOW + 86_400_000 * 12 },
          { usedPercent: 80, windowMinutes: 300, resetsAt: NOW - 1000 },
        ],
        updatedAt: NOW,
      },
      NOW,
    );
    expect(primary).toMatchObject({ label: "Monthly", value: "46%", fraction: 0.46 });
    expect(rows[1]).toMatchObject({ label: "Session", value: "0%", detail: "reset" });
    expect(rows[2]).toMatchObject({ label: "Plan", value: "Free" });
  });
});
