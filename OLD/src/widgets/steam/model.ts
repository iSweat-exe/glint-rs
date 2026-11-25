import { fmt } from "../../i18n";
import { number } from "../../i18n/intl";
import { ui } from "./i18n";

/** The strings this module words, in the language in use (English by default, for tests). */
export type Words = typeof ui.en;

/** What the `steam` online service returns (shaped in src-tauri/src/online/steam.rs). */
export interface SteamPlayer {
  steamid: string;
  name: string;
  avatar: string | null;
  /** Steam's personastate: 0 offline, 1 online, 2 busy, 3 away, 4 snooze, 5 trade, 6 play. */
  state: number;
  /** The game being played right now, if any. */
  game: string | null;
  appid: number | null;
}

export interface SteamGame {
  appid: number;
  name: string;
  icon: string | null;
  minutes_2weeks: number;
  minutes_total: number;
}

export interface SteamAnswer {
  user: SteamPlayer;
  /** False when the whole profile is private. */
  public: boolean;
  /** Last two weeks, most played first; null when "Game details" is hidden. */
  games: SteamGame[] | null;
  /** Online friends only; null when the friends list is hidden. */
  friends: SteamPlayer[] | null;
  friend_count: number | null;
}

/**
 * The SteamID64 from what was pasted: the number itself or a profile link
 * (steamcommunity.com/profiles/<id>). Empty when it is neither, the same
 * rule Rust applies before anything is sent.
 */
export function steamId(raw: unknown): string {
  const last = String(raw ?? "").trim().replace(/\/+$/, "").split("/").pop() ?? "";
  return /^7656119\d{10}$/.test(last) ? last : "";
}

/** "45 min", "3.5 h", "120 h" (the decimal and the unit in the language in use). */
export function fmtPlaytime(minutes: number, t: Words = ui.en): string {
  if (minutes < 60) return `${number(minutes)} ${t.min}`;
  const h = minutes / 60;
  return h < 10 ? `${number(Math.round(h * 10) / 10)} ${t.hour}` : `${number(Math.round(h))} ${t.hour}`;
}

/** In game, online, away/busy: the colour of the dot on a friend's avatar. */
export function presence(p: Pick<SteamPlayer, "state" | "game">): "game" | "online" | "away" {
  if (p.game) return "game";
  return p.state === 1 || p.state === 5 || p.state === 6 ? "online" : "away";
}

/** Steam's state as a word: busy, away and snooze keep theirs, the other online states read "Online". */
export function stateLabel(state: number, t: Words = ui.en): string {
  return state === 2 ? t.stateBusy : state === 3 ? t.stateAway : state === 4 ? t.stateSnooze : t.stateOnline;
}

/** "Bob in Portal 2", "Bob · Away", for tooltips and the friends line. */
export function friendLine(p: SteamPlayer, t: Words = ui.en): string {
  return p.game ? fmt(t.inGame, { name: p.name, game: p.game }) : fmt(t.withState, { name: p.name, state: stateLabel(p.state, t) });
}

export const launchUrl = (appid: number) => `steam://rungameid/${appid}`;

/** Gallery preview: no images, so the game tiles show the generic icon. */
export const SAMPLE: SteamAnswer = {
  user: { steamid: "76561197960287930", name: "you", avatar: null, state: 1, game: null, appid: null },
  public: true,
  games: [
    { appid: 1, name: "Orbital Drift", icon: null, minutes_2weeks: 312, minutes_total: 4810 },
    { appid: 2, name: "Lantern Keep", icon: null, minutes_2weeks: 95, minutes_total: 640 },
    { appid: 3, name: "Tiny Harbor", icon: null, minutes_2weeks: 40, minutes_total: 40 },
  ],
  friends: [
    { steamid: "1", name: "Mika", avatar: null, state: 1, game: "Orbital Drift", appid: 1 },
    { steamid: "2", name: "Jonas", avatar: null, state: 1, game: null, appid: null },
    { steamid: "3", name: "Rae", avatar: null, state: 3, game: null, appid: null },
  ],
  friend_count: 42,
};
