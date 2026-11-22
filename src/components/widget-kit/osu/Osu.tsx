import { useState } from "react";
import osuLogo from "../../../assets/osu/osu-lazer-logo.svg";
import osuWordmark from "../../../assets/osu/osu-lazer-wordmark.svg";
import type { SettingField, SizeKey, WidgetSettings } from "../../../widgets/types";
import { useOnline } from "../online/useOnline";
import { Sparkline } from "../Sparkline";
import { fmtCount } from "../tiles/Tiles";
import { ago, fmtAcc, fmtPp, fmtRank, gradeOf, MODE_LABEL, modsOf, rankClimb, rankCurve, type OsuAnswer, type OsuMode, type OsuScore } from "./model";
import s from "./osu.module.css";
import { fmt, messages } from "../../../i18n";

/** Settings shared by every osu! widget. The OAuth client is stored once for all of them. */
export const osuSettings: SettingField[] = [
  { type: "string", key: "user", shared: "osu.user", label: "osu! user name", default: "", placeholder: "yourname" },
  {
    type: "select",
    key: "mode",
    shared: "osu.mode",
    label: "Game mode",
    default: "osu",
    options: [
      { value: "osu", label: "osu!" },
      { value: "taiko", label: "osu!taiko" },
      { value: "fruits", label: "osu!catch" },
      { value: "mania", label: "osu!mania" },
    ],
  },
  {
    type: "secret",
    key: "clientId",
    label: "OAuth client ID",
    default: "",
    secret: "osu.client_id",
    placeholder: "12345",
    help: "osu.ppy.sh > Settings > OAuth > New OAuth Application (the callback URL can stay empty). Shared by all osu! widgets.",
  },
  { type: "secret", key: "clientSecret", label: "OAuth client secret", default: "", secret: "osu.client_secret" },
];

/** One fetch per user and mode, shared by every osu! widget showing them. */
export function useOsu(settings: WidgetSettings) {
  const user = String(settings.user ?? "").trim();
  const mode = String(settings.mode ?? "osu") as OsuMode;
  const polled = useOnline<OsuAnswer>("osu", user ? { user, mode } : null, 10 * 60_000);
  return { ...polled, user };
}

/** The official osu!lazer logo (src/assets/osu, from ppy/osu-web), identifying the service. */
export function OsuLogo({ size = 36 }: { size?: number }) {
  return (
    <span className={s.logo} style={{ width: size, height: size }} role="img" aria-label="osu!">
      <img src={osuLogo} alt="" draggable={false} />
      <img src={osuWordmark} alt="" draggable={false} />
    </span>
  );
}

export function Avatar({ user, size }: { user: OsuAnswer["user"]; size: number }) {
  const [broken, setBroken] = useState(false);
  const src = user.avatar_url && !broken ? user.avatar_url : null;
  // No picture (gallery sample, default avatar that failed to load): the osu! logo.
  if (!src) return <OsuLogo size={size} />;
  return (
    <span className={s.avatar} style={{ width: size, height: size, fontSize: size * 0.42 }}>
      <img src={src} alt="" draggable={false} onError={() => setBroken(true)} />
    </span>
  );
}

function Climb({ value }: { value: number | null }) {
  if (!value) return null;
  const up = value > 0;
  return (
    <span className={up ? s.up : s.down}>
      {up ? "▲" : "▼"}
      {fmtCount(Math.abs(value))}
    </span>
  );
}

/** Avatar, name and global rank; large adds pp, accuracy and the level bar. */
export function OsuProfileView({ size, data }: { size: SizeKey; data: OsuAnswer }) {
  const { user, stats } = data;
  const wide = size !== "medium";
  return (
    <div className={`surface ${s.profile}`}>
      <Avatar user={user} size={wide ? 44 : 38} />
      <span className={s.profileText}>
        <span className={s.name}>
          {user.username}
          {wide && <span className={s.tag}>{user.country_code}</span>}
        </span>
        <span className={`${s.rank} tnum`}>
          {fmtRank(stats.global_rank)}
          {wide && <span className={s.dim}> · {fmtPp(stats.pp)}</span>}
        </span>
        {wide ? (
          <span className={s.levelRow}>
            <span className="tnum">Lv {stats.level}</span>
            <span className={s.bar}>
              <span style={{ width: `${Math.min(100, Math.max(0, stats.level_progress))}%` }} />
            </span>
            <span className="tnum">{fmtAcc(stats.accuracy)}</span>
          </span>
        ) : (
          <span className={`${s.sub} tnum`}>{fmtPp(stats.pp)}</span>
        )}
      </span>
    </div>
  );
}

/** Global rank; medium adds the country rank and the last 30 days as a curve. */
export function OsuRankView({ size, data }: { size: SizeKey; data: OsuAnswer }) {
  const { stats, rank_history } = data;
  const climb = rankClimb(rank_history);
  if (size === "small") {
    return (
      <div className={`surface ${s.rankSmall}`} title={fmt(messages().osu.globalRankMode, { mode: MODE_LABEL[data.mode] })}>
        <span className={s.kicker}>{MODE_LABEL[data.mode]}</span>
        <strong className="tnum">{fmtRank(stats.global_rank)}</strong>
        <Climb value={climb} />
      </div>
    );
  }
  const curve = rankCurve(rank_history);
  return (
    <div className={`surface ${s.rankMedium}`}>
      <span className={s.rankText}>
        <span className={`${s.kicker} tnum`} title={messages().osu.change30}>
          {MODE_LABEL[data.mode]}
          <Climb value={climb} />
        </span>
        <strong className="tnum">{fmtRank(stats.global_rank)}</strong>
        <span className={`${s.sub} tnum`}>
          {data.user.country_code} {fmtRank(stats.country_rank)}
        </span>
      </span>
      {curve.values.length > 1 && (
        <span className={s.curve}>
          <Sparkline values={curve.values} max={curve.max} width={46} height={30} color="var(--osu-pink)" />
        </span>
      )}
    </div>
  );
}

function Play({ score, label }: { score: OsuScore; label: string }) {
  const grade = gradeOf(score);
  const mods = modsOf(score);
  return (
    <div className={s.play} title={`${score.artist} – ${score.title} [${score.version}]`}>
      <span className={s.grade} style={{ color: grade.color }}>
        {grade.label}
      </span>
      <span className={s.playText}>
        <span className={s.kicker}>{label}</span>
        <span className={s.title}>{score.title}</span>
        <span className={`${s.sub} tnum`}>
          ★{score.stars.toFixed(2)} {score.version}
          {mods.length > 0 && <span className={s.mods}>+{mods.join("")}</span>}
        </span>
      </span>
      <span className={`${s.playStats} tnum`}>
        <strong>{score.pp === null ? fmtAcc(score.accuracy * 100) : fmtPp(score.pp)}</strong>
        <span>{score.pp === null ? `${score.max_combo}x` : fmtAcc(score.accuracy * 100)}</span>
      </span>
    </div>
  );
}

/** One play (large) or two side by side (xlarge): the latest plays or the top plays. */
export function OsuPlaysView({ size, plays, kind, now }: { size: SizeKey; plays: OsuScore[]; kind: "recent" | "best"; now?: number }) {
  const shown = plays.slice(0, size === "xlarge" ? 2 : 1);
  if (shown.length === 0) {
    return (
      <div className={`surface ${s.plays} ${s.empty}`}>
        <OsuLogo size={30} />
        <span className={s.sub}>{kind === "recent" ? messages().osu.noRecent : messages().osu.noRanked}</span>
      </div>
    );
  }
  return (
    <div className={`surface ${s.plays}`}>
      {shown.map((score, i) => (
        <Play key={i} score={score} label={kind === "best" ? fmt(messages().osu.topPlay, { n: i + 1 }) : ago(score.created_at, now) || messages().osu.recent} />
      ))}
    </div>
  );
}
