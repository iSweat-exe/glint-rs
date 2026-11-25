import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useMemo, useState, type MouseEvent } from "react";
import type { ScreenTimeData, ScreenTimeDay } from "../../data/types";
import { useWidgetData } from "../../data/useWidgetData";
import { motion as m } from "../../styles/tokens";
import { activeSpan, change, dailyAverage, dayLabel, hourLabel, isOther, peak, stackBars, sumApps, type Bar } from "../../widgets/screen-time/detail";
import { useChartTip } from "../widget-kit/ChartTip";
import { hm } from "../widget-kit/format";
import { AppImage } from "./AppIcon";
import s from "./ScreenTimePanel.module.css";
import { fmt, messages } from "../../i18n";
import { number, percent, weekday } from "../../i18n/intl";

/** Colours of the three biggest apps in the chart, then everything else. */
const COLORS = ["var(--sys-blue)", "var(--sys-teal)", "var(--sys-orange)"];
const OTHER_COLOR = "var(--c-fill-strong)";

const WEEKDAY = (iso: string) => weekday(new Date(`${iso}T12:00:00`));

/** Older shells (or no data yet) send today only: one day, no history. */
function daysOf(data: ScreenTimeData | undefined): ScreenTimeDay[] {
  if (data?.days?.length) return data.days;
  const today = new Date();
  const iso = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, "0")}-${String(today.getDate()).padStart(2, "0")}`;
  return [
    {
      date: iso,
      seconds: data?.total ?? 0,
      hours: data?.hours ?? Array(24).fill(0),
      apps: (data?.apps ?? []).map(({ key, seconds }) => ({ key, seconds })),
      hourApps: data?.hourApps ?? Array.from({ length: 24 }, () => []),
    },
  ];
}

/**
 * App usage in detail, opened by clicking the widget: the day hour by hour
 * or the week day by day, stacked by app, and every app with its time.
 * Clicking an app shows only its time in the chart.
 */
export function ScreenTimePanel() {
  const { data } = useWidgetData("screen-time");
  const reduce = useReducedMotion();
  const tip = useChartTip();
  const days = useMemo(() => daysOf(data), [data]);
  const todayIso = days[days.length - 1]!.date;
  const [mode, setMode] = useState<"day" | "week">("day");
  const [index, setIndex] = useState<number | null>(null);
  const [only, setOnly] = useState<string | null>(null);
  const at = Math.min(index ?? days.length - 1, days.length - 1);
  const day = days[at]!;

  const info = (key: string) => {
    const i = data?.appInfo?.[key] ?? data?.apps.find((a) => a.key === key);
    return { name: i?.name ?? key.replace(/\.exe$/, ""), path: (i && "path" in i ? i.path : null) ?? key };
  };

  const apps = mode === "day" ? day.apps : sumApps(days);
  const total = apps.reduce((n, a) => n + a.seconds, 0) || (mode === "day" ? day.seconds : days.reduce((n, d) => n + d.seconds, 0));
  const top = apps.slice(0, 3).map((a) => a.key);
  const colorOf = (key: string) => (isOther(key) ? OTHER_COLOR : (COLORS[top.indexOf(key)] ?? OTHER_COLOR));
  const avg = dailyAverage(days);

  const bars: Bar[] =
    mode === "day"
      ? stackBars(
          day.hourApps.map((list, h) => (list.length ? list : day.hours[h] ? [{ key: "__other", seconds: day.hours[h]! }] : [])),
          top,
          only,
        )
      : stackBars(
          days.map((d) => (d.apps.length ? d.apps : d.seconds ? [{ key: "__other", seconds: d.seconds }] : [])),
          top,
          only,
        );
  const chartMax = Math.max(1, ...bars.map((b) => b.total), mode === "week" && !only ? avg : 0);
  const shown = only ? (apps.find((a) => a.key === only)?.seconds ?? 0) : total;

  const span = activeSpan(day.hours);
  const busyHour = peak(day.hours);
  const busyDay = peak(days.map((d) => d.seconds));
  const vsAvg = mode === "day" ? change(day.seconds, avg) : null;

  const t = messages().screenTime;
  const stats: [string, string][] =
    mode === "day"
      ? [
          [t.firstUse, span ? hourLabel(span.first) : "—"],
          [t.lastUse, span ? hourLabel(span.last) : "—"],
          [t.busiestHour, busyHour === null ? "—" : hourLabel(busyHour)],
          [t.appsUsed, number(day.apps.length)],
        ]
      : [
          [t.dailyAverage, hm(avg)],
          [t.busiestDay, busyDay === null ? "—" : WEEKDAY(days[busyDay]!.date)],
          [t.daysUsed, fmt(t.daysOf, { n: days.filter((d) => d.seconds > 0).length, total: days.length })],
          [t.appsUsed, number(apps.length)],
        ];

  const pick = (key: string) => setOnly((o) => (o === key ? null : key));
  const title = mode === "day" ? dayLabel(day.date, todayIso) : t.last7;

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <div className={s.heading}>
          <h2>{t.title}</h2>
          <AnimatePresence mode="popLayout" initial={false}>
            <motion.span
              key={title}
              className={s.when}
              initial={{ opacity: 0, y: reduce ? 0 : 4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0 }}
              transition={{ duration: m.duration.fast }}
            >
              {title}
            </motion.span>
          </AnimatePresence>
        </div>
        <div className={s.controls}>
          {mode === "day" && (
            <>
              <button className={s.icon} aria-label={t.prevDay} disabled={at === 0} onClick={() => setIndex(at - 1)}>
                <Chevron dir="left" />
              </button>
              <button className={s.icon} aria-label={t.nextDay} disabled={at === days.length - 1} onClick={() => setIndex(at + 1)}>
                <Chevron dir="right" />
              </button>
            </>
          )}
          <div className={s.segmented} role="tablist" aria-label={t.period}>
            {(["day", "week"] as const).map((k) => (
              <button key={k} role="tab" aria-selected={mode === k} className={mode === k ? s.segOn : undefined} onClick={() => setMode(k)}>
                {k === "day" ? t.day : t.week}
              </button>
            ))}
          </div>
        </div>
      </header>

      <section className={s.main}>
        <div className={s.total}>
          <strong className="tnum">{hm(shown)}</strong>
          <span className={s.compare}>
            {only ? (
              <>
                {info(only).name}
                {total > 0 && <span className="tnum">{fmt(mode === "day" ? t.shareOfDay : t.shareOfWeek, { pct: percent(shown / total) })}</span>}
              </>
            ) : mode === "day" ? (
              vsAvg === null ? (
                t.noCompare
              ) : (
                <>
                  <span className={vsAvg > 0 ? s.more : s.less}>
                    {vsAvg > 0 ? "▲" : "▼"} {percent(Math.abs(Math.round(vsAvg)) / 100)}
                  </span>{" "}
                  {fmt(t.vsAvg, { avg: hm(avg) })}
                </>
              )
            ) : (
              <>{fmt(t.dailyAvgLine, { avg: hm(avg) })}</>
            )}
          </span>
        </div>

        <div className={`${s.chart} ${mode === "week" ? s.chartWeek : ""}`} role="img" aria-label={`${title}: ${hm(shown)}`}>
          {mode === "week" && !only && avg > 0 && (
            <span className={s.avgLine} style={{ bottom: `${(avg / chartMax) * 100}%` }}>
              <span>{t.avg}</span>
            </span>
          )}
          {bars.map((b, i) => {
            const label = mode === "day" ? hourLabel(i) : `${WEEKDAY(days[i]!.date)} ${hm(days[i]!.seconds)}`;
            const hover = (e: MouseEvent) =>
              tip.show(
                e,
                <span style={{ display: "grid", gap: 8, minWidth: 150 }}>
                  <span style={{ display: "grid", gap: 1 }}>
                    <span style={{ fontSize: 11, fontWeight: 500, color: "var(--c-text-secondary)" }}>{mode === "day" ? hourLabel(i) : dayLabel(days[i]!.date, todayIso)}</span>
                    <span style={{ fontSize: 20, fontWeight: 700, letterSpacing: "-0.03em", lineHeight: 1.1 }}>{b.total ? hm(b.total) : t.noActivity}</span>
                  </span>
                  {b.segments.some((g) => g.seconds >= 30) && (
                    <span style={{ display: "grid", gap: 5, paddingTop: 8, borderTop: "0.5px solid color-mix(in srgb, var(--c-text) 14%, transparent)" }}>
                      {b.segments
                        .filter((g) => g.seconds >= 30)
                        .slice(0, 4)
                        .map((g) => (
                          <span key={g.key} style={{ display: "flex", alignItems: "center", gap: 7, fontSize: 12, fontWeight: 400 }}>
                            <i style={{ width: 8, height: 8, borderRadius: "50%", flex: "none", background: only ? "var(--sys-blue)" : colorOf(g.key) }} />
                            <span>{isOther(g.key) ? t.other : info(g.key).name}</span>
                            <span style={{ marginLeft: "auto", paddingLeft: 14, color: "var(--c-text-secondary)" }}>{hm(g.seconds)}</span>
                          </span>
                        ))}
                    </span>
                  )}
                </span>,
              );
            const col = (
              <span className={s.stack} style={{ height: `${(b.total / chartMax) * 100}%` }}>
                {b.segments.map((g) => (
                  <motion.span
                    key={g.key}
                    layout={!reduce}
                    transition={m.springGentle}
                    style={{ flexGrow: g.seconds, background: only ? "var(--sys-blue)" : colorOf(g.key) }}
                  />
                ))}
              </span>
            );
            return mode === "week" ? (
              <button
                key={i}
                className={`${s.col} ${s.colButton} ${i === at ? s.colSelected : ""}`}
                aria-label={fmt(t.showDay, { label })}
                onMouseMove={hover}
                onMouseLeave={tip.hide}
                onClick={() => {
                  setIndex(i);
                  setMode("day");
                }}
              >
                {col}
              </button>
            ) : (
              <span key={i} className={s.col} onMouseMove={hover} onMouseLeave={tip.hide}>
                {col}
              </span>
            );
          })}
        </div>
        {tip.node}
        <div className={`${s.axis} ${mode === "week" ? s.axisWeek : ""}`} aria-hidden>
          {mode === "day"
            ? ["12 AM", "6 AM", "12 PM", "6 PM"].map((t) => <span key={t}>{t}</span>)
            : days.map((d) => (
                <span key={d.date} className={d.date === todayIso ? s.axisToday : undefined}>
                  {WEEKDAY(d.date)}
                </span>
              ))}
        </div>

        {!only && top.length > 0 && (
          <div className={s.legend}>
            {top.map((k) => (
              <span key={k}>
                <i style={{ background: colorOf(k) }} />
                {info(k).name}
              </span>
            ))}
            {apps.length > 3 && (
              <span>
                <i style={{ background: OTHER_COLOR }} />
                {t.other}
              </span>
            )}
          </div>
        )}

        <dl className={s.stats}>
          {stats.map(([k, v]) => (
            <div key={k}>
              <dt>{k}</dt>
              <dd className="tnum">{v}</dd>
            </div>
          ))}
        </dl>
      </section>

      <aside className={s.side}>
        <div className={s.sideHead}>
          <span>{t.mostUsed}</span>
          {only ? (
            <button className={s.clear} onClick={() => setOnly(null)}>
              {t.showAll}
            </button>
          ) : (
            <span className="tnum">{fmt(t.apps, { n: apps.length })}</span>
          )}
        </div>
        {apps.length === 0 ? (
          <p className={s.empty}>{data ? t.nothing : t.appOnly}</p>
        ) : (
          <ul className={s.list}>
            {apps.map((a) => {
              const i = info(a.key);
              const pct = total ? (a.seconds / total) * 100 : 0;
              return (
                <li key={a.key}>
                  <button className={`${s.row} ${only === a.key ? s.rowOn : ""} ${only && only !== a.key ? s.rowDim : ""}`} onClick={() => pick(a.key)} aria-pressed={only === a.key}>
                    <AppImage path={i.path} name={i.name} className={s.appIcon} />
                    <span className={s.rowText}>
                      <span className={s.rowName}>{i.name}</span>
                      <span className={s.rowBar}>
                        <span style={{ width: `${(a.seconds / apps[0]!.seconds) * 100}%`, background: top.includes(a.key) ? colorOf(a.key) : "var(--c-text-tertiary)" }} />
                      </span>
                    </span>
                    <span className={s.rowTime}>
                      <strong className="tnum">{hm(a.seconds)}</strong>
                      <span className="tnum">{pct < 1 ? "<1" : Math.round(pct)}%</span>
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </aside>
    </div>
  );
}

function Chevron({ dir }: { dir: "left" | "right" }) {
  return (
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      <path d={dir === "left" ? "M15 5l-7 7 7 7" : "M9 5l7 7-7 7"} />
    </svg>
  );
}
