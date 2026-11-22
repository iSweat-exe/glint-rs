import { fmt, messages } from "../../../i18n";
import { number, percent } from "../../../i18n/intl";
/** What the `osu` online service returns (shaped in src-tauri/src/online.rs). */
export interface OsuScore {
  rank: string;
  pp: number | null;
  /** 0..1 */
  accuracy: number;
  max_combo: number;
  /** Older API format: ["HD", "DT"]; newer: [{ acronym: "HD" }]. */
  mods: (string | { acronym: string })[];
  passed: boolean;
  created_at: string | null;
  version: string;
  stars: number;
  title: string;
  artist: string;
  cover: string | null;
}

export interface OsuAnswer {
  user: { id: number; username: string; avatar_url: string | null; country_code: string; supporter: boolean };
  mode: OsuMode;
  stats: {
    global_rank: number | null;
    country_rank: number | null;
    pp: number;
    /** Percent, 0..100. */
    accuracy: number;
    play_count: number;
    /** Seconds. */
    play_time: number;
    level: number;
    level_progress: number;
    grades: { ss: number; ssh: number; s: number; sh: number; a: number } | null;
    max_combo: number;
    ranked_score: number;
  };
  /** Global rank, one value per day, oldest first (up to 90 days). */
  rank_history: number[] | null;
  best: OsuScore[];
  recent: OsuScore[];
}

export type OsuMode = "osu" | "taiko" | "fruits" | "mania";

export const MODE_LABEL: Record<OsuMode, string> = { osu: "osu!", taiko: "taiko", fruits: "catch", mania: "mania" };

/** #1,234 under 100K, then #123K, #1.2M. */
export function fmtRank(rank: number | null | undefined): string {
  if (!rank) return "—";
  if (rank < 100_000) return `#${number(rank)}`;
  return rank < 1e6 ? `#${Math.round(rank / 1e3)}K` : `#${(rank / 1e6).toFixed(1)}M`;
}

export const fmtPp = (pp: number | null | undefined) => (pp === null || pp === undefined ? "—" : `${number(Math.round(pp))}pp`);

export const fmtAcc = (acc: number) => percent(acc / 100, 2).replace(/^(\d+)(%| %)$/, "$1.00$2");

export function modsOf(score: Pick<OsuScore, "mods">): string[] {
  return score.mods.map((m) => (typeof m === "string" ? m : m.acronym)).filter((m) => m && m !== "CL" && m !== "NM");
}

/** XH/SH are the silver (hidden or flashlight) SS and S. Failed plays show F. */
export function gradeOf(score: Pick<OsuScore, "rank" | "passed">): { label: string; color: string } {
  if (!score.passed || score.rank === "F") return { label: "F", color: "var(--c-text-tertiary)" };
  switch (score.rank) {
    case "XH":
      return { label: "SS", color: "#cfd8e6" };
    case "X":
      return { label: "SS", color: "#ffd84a" };
    case "SH":
      return { label: "S", color: "#cfd8e6" };
    case "S":
      return { label: "S", color: "#ffc53d" };
    case "A":
      return { label: "A", color: "#5fd36b" };
    case "B":
      return { label: "B", color: "#4aa3ff" };
    case "C":
      return { label: "C", color: "#c46bff" };
    default:
      return { label: "D", color: "#ff5a5a" };
  }
}

/** Rank change over the history: positive = climbed (the rank number went down). */
export function rankClimb(history: number[] | null | undefined, days = 30): number | null {
  const h = (history ?? []).filter((r) => r > 0);
  if (h.length < 2) return null;
  const from = h[Math.max(0, h.length - 1 - days)]!;
  return from - h[h.length - 1]!;
}

/** History turned into heights for a sparkline: higher = better rank. */
export function rankCurve(history: number[] | null | undefined, points = 30): { values: number[]; ranks: number[]; max: number } {
  const h = (history ?? []).filter((r) => r > 0).slice(-points);
  if (h.length < 2) return { values: [], ranks: [], max: 1 };
  const worst = Math.max(...h);
  const best = Math.min(...h);
  const span = Math.max(1, worst - best);
  return { values: h.map((r) => worst - r + span * 0.15), ranks: h, max: span * 1.3 };
}

/** "2h ago", "3d ago". */
export function ago(iso: string | null, now = Date.now()): string {
  if (!iso) return "";
  const m = Math.max(0, Math.round((now - Date.parse(iso)) / 60_000));
  const t = messages().osu;
  if (m < 60) return fmt(t.agoM, { n: m });
  const h = Math.round(m / 60);
  return h < 48 ? fmt(t.agoH, { n: h }) : fmt(t.agoD, { n: Math.round(h / 24) });
}

/** Sample data for the gallery previews (invented player and maps). */
export const SAMPLE: OsuAnswer = {
  user: { id: 0, username: "circle_clicker", avatar_url: null, country_code: "FR", supporter: true },
  mode: "osu",
  stats: {
    global_rank: 18_342,
    country_rank: 912,
    pp: 6_284.7,
    accuracy: 98.41,
    play_count: 24_118,
    play_time: 1_212_000,
    level: 101,
    level_progress: 64,
    grades: { ss: 41, ssh: 6, s: 812, sh: 54, a: 1_390 },
    max_combo: 2_417,
    ranked_score: 21_600_000_000,
  },
  rank_history: Array.from({ length: 90 }, (_, i) => Math.round(21_900 - i * 41 + Math.sin(i / 4) * 160)),
  best: [
    { rank: "SH", pp: 412.6, accuracy: 0.9912, max_combo: 1_483, mods: ["HD", "DT"], passed: true, created_at: "2026-10-02T19:12:00Z", version: "Midnight Extra", stars: 6.84, title: "Neon Harbor", artist: "Lumen Drive", cover: null },
    { rank: "S", pp: 398.1, accuracy: 0.9874, max_combo: 1_102, mods: ["HR"], passed: true, created_at: "2026-09-14T21:40:00Z", version: "Insane+", stars: 6.51, title: "Paper Satellites", artist: "Kite Theory", cover: null },
  ],
  recent: [
    { rank: "A", pp: 241.3, accuracy: 0.9688, max_combo: 812, mods: ["HD"], passed: true, created_at: new Date(Date.now() - 42 * 60_000).toISOString(), version: "Expert", stars: 5.92, title: "Glass Orchard", artist: "Velvet Static", cover: null },
    { rank: "F", pp: null, accuracy: 0.9411, max_combo: 403, mods: [], passed: false, created_at: new Date(Date.now() - 55 * 60_000).toISOString(), version: "Extreme", stars: 6.3, title: "Hollow Metronome", artist: "Ninefold", cover: null },
  ],
};
