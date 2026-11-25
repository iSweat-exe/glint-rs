import { useState } from "react";
import { system } from "../../lib/tauri";
import { log } from "../../lib/log";
import { Press } from "../../components/widget-kit/tiles/Press";
import { StaleMark } from "../../components/widget-kit/Freshness";
import type { SizeKey } from "../types";
import { fmtPlaytime, friendLine, launchUrl, presence, type SteamAnswer, type SteamGame, type SteamPlayer } from "./model";
import s from "./styles.module.css";
import { fmt, useStrings } from "../../i18n";
import { ui } from "./i18n";

/** A plain controller glyph: the widget names no brand and shows no third-party logo. */
export function GamepadIcon({ size = 20 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.7} strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      <path d="M7.5 8h9a4.5 4.5 0 0 1 4.4 5.5l-.8 3.6a2.2 2.2 0 0 1-3.8 1L14.7 16H9.3l-1.6 2.1a2.2 2.2 0 0 1-3.8-1l-.8-3.6A4.5 4.5 0 0 1 7.5 8Z" />
      <path d="M8 11v3M6.5 12.5h3" />
      <circle cx="15.5" cy="11.6" r=".6" fill="currentColor" />
      <circle cx="17.2" cy="13.4" r=".6" fill="currentColor" />
    </svg>
  );
}

/** The service mark for setup and error tiles: the generic glyph on a neutral square. */
export function SteamMark({ size = 36 }: { size?: number }) {
  return (
    <span className={s.mark} style={{ width: size, height: size }}>
      <GamepadIcon size={size * 0.6} />
    </span>
  );
}

/** A game's icon from the API; the generic glyph when there is none or it fails to load. */
function GameIcon({ game, size }: { game: SteamGame; size: number }) {
  const [broken, setBroken] = useState(false);
  return (
    <span className={s.icon} style={{ width: size, height: size }}>
      {game.icon && !broken ? <img src={game.icon} alt="" draggable={false} onError={() => setBroken(true)} /> : <GamepadIcon size={size * 0.55} />}
    </span>
  );
}

const DOT = { game: s.inGame, online: s.online, away: s.away };

function Avatar({ player }: { player: SteamPlayer }) {
  const [broken, setBroken] = useState(false);
  const t = useStrings(ui);
  return (
    <span className={`${s.avatar} ${DOT[presence(player)]}`} title={friendLine(player, t)}>
      {player.avatar && !broken ? <img src={player.avatar} alt="" draggable={false} onError={() => setBroken(true)} /> : player.name.slice(0, 1).toUpperCase()}
    </span>
  );
}

const play = (game: SteamGame) =>
  void system.open(launchUrl(game.appid)).catch((e) => log.warn(`steam: launch ${game.appid}`, e));

/** One recent game; a click starts it in Steam. */
function Game({ game, still }: { game: SteamGame; still?: boolean }) {
  const t = useStrings(ui);
  return (
    <Press still={still} className={s.game} label={fmt(t.playLabel, { name: game.name, time: fmtPlaytime(game.minutes_total, t) })} onClick={() => play(game)}>
      <GameIcon game={game} size={34} />
      <span className={s.text}>
        <span className={s.title}>{game.name}</span>
        <span className={`${s.sub} tnum`}>{fmt(t.twoWeeks, { time: fmtPlaytime(game.minutes_2weeks, t) })}</span>
      </span>
    </Press>
  );
}

/**
 * In place of a part Steam would not give: what it is, and what to change
 * (up to four lines). `bare` drops the mark on a medium tile, where every
 * pixel of text counts.
 */
function Note({ title, hint, bare }: { title: string; hint: string; bare?: boolean }) {
  return (
    <div className={s.note} title={hint}>
      {!bare && <SteamMark size={30} />}
      <span className={s.text}>
        <span className={s.title}>{title}</span>
        <span className={s.hint}>{hint}</span>
      </span>
    </div>
  );
}

/**
 * Friends online. Compact (next to games): the avatars over a count, who
 * plays what one hover away. Full (alone on a medium tile): a line of text.
 */
function Friends({ friends, compact }: { friends: SteamPlayer[] | null; compact: boolean }) {
  const t = useStrings(ui);
  if (friends === null) {
    return compact ? (
      <div className={`${s.friends} ${s.compact}`} title={t.friendsPrivacy}>
        <span className={s.count}>{t.friends}</span>
        <span className={s.count}>{t.hidden}</span>
      </div>
    ) : (
      <Note title={t.friendsHidden} hint={t.friendsPrivacy} />
    );
  }
  const avatars = friends.length > 0 && (
    <span className={s.stack}>
      {friends.slice(0, 3).map((f) => (
        <Avatar key={f.steamid} player={f} />
      ))}
    </span>
  );
  const tip = friends.map((f) => friendLine(f, t)).join("\n") || t.noFriendsOnline;
  if (compact) {
    return (
      <div className={`${s.friends} ${s.compact}`} title={tip}>
        {avatars}
        {friends.length ? (
          <span className={`${s.count} tnum`}>{fmt(t.nOnline, { n: friends.length })}</span>
        ) : (
          <>
            <span className={s.count}>{t.noOne}</span>
            <span className={s.count}>{t.online}</span>
          </>
        )}
      </div>
    );
  }
  return (
    <div className={s.friends} title={tip}>
      {avatars}
      <span className={s.text}>
        <span className={`${s.title} tnum`}>{friends.length ? fmt(t.nOnline, { n: friends.length }) : t.noFriendsOnline}</span>
        <span className={s.sub}>{friends[0] ? friendLine(friends[0], t) : t.nobodyToPlay}</span>
      </span>
    </div>
  );
}

/** The whole profile is private: nothing to show but what to change. */
export function SteamPrivateView({ size }: { size: SizeKey }) {
  const t = useStrings(ui);
  return (
    <div className={`surface ${s.root}`}>
      <Note title={t.profilePrivate} hint={t.profilePrivacy} bare={size === "medium"} />
    </div>
  );
}

/**
 * medium: the most played game of the last two weeks (the friends online
 * when there is none). large: that game and the friends online. xlarge: two
 * games and the friends online.
 */
export function SteamView({ size, data, still, updatedAt, error }: { size: SizeKey; data: SteamAnswer; still?: boolean; updatedAt?: number; error?: string | null }) {
  const games = data.games;
  const shown = games?.slice(0, size === "xlarge" ? 2 : 1) ?? [];
  const alone = size === "medium" && games?.length === 0;
  const t = useStrings(ui);
  return (
    <div className={`surface ${s.root}`}>
      {games === null ? (
        <Note title={t.gamesHidden} hint={t.gamesPrivacy} bare={size === "medium"} />
      ) : shown.length > 0 ? (
        shown.map((g) => <Game key={g.appid} game={g} still={still} />)
      ) : size !== "medium" ? (
        <Note title={t.noRecentGames} hint={t.nothingRecent} />
      ) : null}
      {(size !== "medium" || alone) && <Friends friends={data.friends} compact={!alone} />}
      <StaleMark updatedAt={updatedAt} error={error} />
    </div>
  );
}
