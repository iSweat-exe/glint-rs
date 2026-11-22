import { useState } from "react";
import { isTauri } from "../../../lib/tauri";
import { useLayout } from "../../../store/layout";
import type { WidgetItem } from "../../../store/layoutModel";
import { useUi } from "../../../store/ui";
import { getWidget } from "../../../widgets/registry";
import { resolveSettings } from "../../../widgets/types";
import { dayAgo, lerpAt, TipText } from "../ChartTip";
import { failureText } from "../Freshness";
import { Sparkline } from "../Sparkline";
import { Avatar, OsuLogo, useOsu } from "./Osu";
import { ago, fmtAcc, fmtPp, fmtRank, gradeOf, MODE_LABEL, modsOf, rankClimb, rankCurve, SAMPLE, type OsuMode, type OsuScore } from "./model";
import s from "./osuPanel.module.css";
import { fmt, messages } from "../../../i18n";
import { capitalize, compact as compactNumber, number, relativeTime, unit } from "../../../i18n/intl";

const MODES: OsuMode[] = ["osu", "taiko", "fruits", "mania"];

const hours = (sec: number) => unit(Math.round(sec / 3600), "hour");
const compact = (n: number) => (n >= 1e6 ? compactNumber(n) : number(n));

/**
 * An osu! profile in full, opened by clicking any osu! widget: rank and its
 * last 90 days, the numbers that matter, grade counts, and the top and
 * latest plays. The game mode can be switched here without touching the
 * widget's own setting.
 */
export function OsuPanel({ item }: { item: WidgetItem }) {
  const manifest = getWidget(item.widgetId)?.manifest;
  const shared = useLayout((l) => l.settings.shared);
  const settings = manifest ? resolveSettings(manifest, item.settings, shared) : item.settings;
  const [mode, setMode] = useState<OsuMode>(String(settings.mode ?? "osu") as OsuMode);
  const live = useOsu({ ...settings, mode });
  // The browser preview has no shell to ask: show the sample profile.
  const data = isTauri ? live.data : { ...SAMPLE, mode };
  const openSettings = () => useUi.getState().set({ popover: { kind: "settings", anchorId: item.instanceId } });

  if (!data?.user) {
    return (
      <div className={`${s.panel} ${s.empty}`}>
        <OsuLogo size={44} />
        <div>
          <strong>osu!</strong>
          <p>{!live.user ? messages().osu.addUser : live.error === "unconfigured" ? messages().osu.addClient : live.error ? `${failureText("osu!", live.error)}.` : messages().osu.loading}</p>
        </div>
        <button className={s.button} onClick={openSettings}>
          {messages().osu.settings}
        </button>
      </div>
    );
  }

  const { user, stats } = data;
  const curve = rankCurve(data.rank_history, 90);
  const history = (data.rank_history ?? []).filter((r) => r > 0);
  const best = history.length ? Math.min(...history) : null;
  const climb30 = rankClimb(data.rank_history, 30);
  const grades = stats.grades;

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <Avatar user={user} size={56} />
        <div className={s.who}>
          <h2>
            {user.username}
            <span className={s.flag}>{user.country_code}</span>
            {user.supporter && (
              <span className={s.supporter} title={messages().osu.supporter}>
                {/* heart.fill */}
                <svg viewBox="0 0 16 16" width="11" height="11" aria-hidden>
                  <path d="M8 14s-5.5-3.4-5.5-7.4A3 3 0 0 1 8 4.4a3 3 0 0 1 5.5 2.2C13.5 10.6 8 14 8 14z" fill="currentColor" />
                </svg>
              </span>
            )}
          </h2>
          <span className={s.sub}>
            Level {stats.level} · {Math.round(stats.level_progress)}%
          </span>
          <span className={s.level}>
            <span style={{ width: `${Math.min(100, Math.max(0, stats.level_progress))}%` }} />
          </span>
        </div>
        <div className={s.segmented} role="tablist" aria-label={messages().osu.gameMode}>
          {MODES.map((m) => (
            <button key={m} role="tab" aria-selected={mode === m} className={mode === m ? s.segOn : undefined} onClick={() => setMode(m)}>
              {MODE_LABEL[m]}
            </button>
          ))}
        </div>
      </header>

      <section className={s.overview}>
        <div className={s.rankCard}>
          <span className={s.label}>{messages().osu.globalRank}</span>
          <strong className="tnum">{fmtRank(stats.global_rank)}</strong>
          <span className={`${s.sub} tnum`}>
            {user.country_code} {fmtRank(stats.country_rank)}
            {climb30 ? (
              <span className={climb30 > 0 ? s.up : s.down}>
                {" "}
                {climb30 > 0 ? "▲" : "▼"} {fmt(messages().osu.in30, { n: Math.abs(climb30) })}
              </span>
            ) : null}
          </span>
          {curve.values.length > 1 ? (
            <div className={s.chart}>
              <Sparkline
                values={curve.values}
                max={curve.max}
                width={300}
                height={64}
                color="var(--osu-pink)"
                tip={(_, i, p) => <TipText title={i === curve.values.length - 1 ? messages().common.today : dayAgo(curve.values.length - 1 - i)} value={fmt(messages().osu.rank, { rank: fmtRank(Math.round(lerpAt(curve.ranks, p))) })} />}
              />
              <div className={`${s.chartAxis} tnum`}>
                <span>{capitalize(relativeTime(-90, "day"))}</span>
                {best && <span>Best {fmtRank(best)}</span>}
                <span>{messages().common.today}</span>
              </div>
            </div>
          ) : (
            <p className={s.sub}>{messages().osu.noHistory}</p>
          )}
        </div>

        <dl className={s.stats}>
          <Stat k={messages().osu.performance} v={fmtPp(stats.pp)} />
          <Stat k={messages().osu.accuracy} v={fmtAcc(stats.accuracy)} />
          <Stat k={messages().osu.playCount} v={number(stats.play_count)} />
          <Stat k={messages().osu.playTime} v={hours(stats.play_time)} />
          <Stat k={messages().osu.maxCombo} v={`${number(stats.max_combo)}x`} />
          <Stat k={messages().osu.rankedScore} v={compact(stats.ranked_score)} />
        </dl>
      </section>

      {grades && (
        <section className={s.grades} aria-label={messages().osu.grades}>
          <Grade label="SS" silver count={grades.ssh} />
          <Grade label="SS" count={grades.ss} />
          <Grade label="S" silver count={grades.sh} />
          <Grade label="S" count={grades.s} />
          <Grade label="A" count={grades.a} />
        </section>
      )}

      <section className={s.lists}>
        <PlayList title={messages().osu.topPlays} plays={data.best} empty={`${messages().osu.noRanked}.`} best />
        <PlayList title={messages().osu.recentPlays} plays={data.recent} empty={`${messages().osu.noRecent}.`} />
      </section>
    </div>
  );
}

function Stat({ k, v }: { k: string; v: string }) {
  return (
    <div>
      <dt>{k}</dt>
      <dd className="tnum">{v}</dd>
    </div>
  );
}

function Grade({ label, count, silver }: { label: string; count: number; silver?: boolean }) {
  const color = gradeOf({ rank: silver ? (label === "SS" ? "XH" : "SH") : label === "SS" ? "X" : label, passed: true }).color;
  return (
    <div className={s.grade} title={silver ? fmt(messages().osu.withHidden, { grade: label }) : label}>
      <span style={{ color }}>{label}</span>
      <strong className="tnum">{number(count)}</strong>
    </div>
  );
}

function PlayList({ title, plays, empty, best }: { title: string; plays: OsuScore[]; empty: string; best?: boolean }) {
  return (
    <div className={s.list}>
      <div className={s.listHead}>{title}</div>
      {plays.length === 0 ? (
        <p className={s.sub}>{empty}</p>
      ) : (
        <ul>
          {plays.map((p, i) => {
            const g = gradeOf(p);
            const mods = modsOf(p);
            return (
              <li key={i} className={s.play} title={`${p.artist} – ${p.title} [${p.version}]`}>
                <span className={s.cover}>{p.cover ? <img src={p.cover} alt="" draggable={false} /> : null}</span>
                <span className={s.playGrade} style={{ color: g.color }}>
                  {g.label}
                </span>
                <span className={s.playText}>
                  <strong>{p.title}</strong>
                  <span className="tnum">
                    {p.artist} · ★{p.stars.toFixed(2)} {p.version}
                    {mods.length > 0 && <b> +{mods.join("")}</b>}
                  </span>
                </span>
                <span className={`${s.playNums} tnum`}>
                  <strong>{p.pp === null ? "—" : fmtPp(p.pp)}</strong>
                  <span>
                    {fmtAcc(p.accuracy * 100)}
                    {best ? "" : ` · ${ago(p.created_at)}`}
                  </span>
                </span>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
