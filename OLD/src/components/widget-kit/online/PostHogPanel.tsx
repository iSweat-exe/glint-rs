import { useState } from "react";
import { isTauri } from "../../../lib/tauri";
import { useLayout } from "../../../store/layout";
import type { WidgetItem } from "../../../store/layoutModel";
import { useUi } from "../../../store/ui";
import { getWidget } from "../../../widgets/registry";
import { resolveSettings } from "../../../widgets/types";
import { TipText } from "../ChartTip";
import { failureText } from "../Freshness";
import { Sparkline } from "../Sparkline";
import { Delta } from "../tiles/Tiles";
import { PopUpButton } from "../../ui/PopUpButton";
import { PostHogLogo } from "./logos";
import { caption, periodName, PERIODS, SAMPLE_STATS, usePostHog, usePostHogInsights, type Metric, type Period, type PostHogStats, type Slice } from "./posthog";
import { ui } from "./posthog.i18n";
import s from "./posthogPanel.module.css";
import { fmt, messages, useStrings } from "../../../i18n";
import { compact, number, percent } from "../../../i18n/intl";

const BLUE = "#1d4aff";
const CHART_W = 716;

const big = (n: number) => (Math.abs(n) >= 1e6 ? compact(n) : number(Math.round(n)));

/**
 * A PostHog event or insight in full, opened by clicking a PostHog widget:
 * the curve of the period, the total and its change, the peak and the
 * average, and where the users come from (country, system) or the
 * insight's breakdown. The period can be switched here without touching
 * the widget, and a saved insight picked from the project's list.
 */
export function PostHogPanel({ item }: { item: WidgetItem }) {
  const t = useStrings(ui);
  const manifest = getWidget(item.widgetId)?.manifest;
  const shared = useLayout((l) => l.settings.shared);
  // The widget itself (not a stack page, whose settings live elsewhere) can be told what to follow.
  const own = useLayout((l) => l.items.some((i) => i.instanceId === item.instanceId && i.kind === "widget" && i.widgetId === item.widgetId));
  const settings = manifest ? resolveSettings(manifest, item.settings, shared) : item.settings;
  const fallbackMetric: Metric = item.widgetId === "posthog-chart" ? "events" : "users";
  const [period, setPeriod] = useState<Period>(() => (PERIODS as string[]).includes(String(settings.period)) ? (settings.period as Period) : "7d");
  const live = usePostHog({ ...settings, period }, { fallbackMetric, detail: true });
  const insights = usePostHogInsights(settings, own && isTauri);
  // The browser preview has no shell to ask: show the sample.
  const stats = isTauri ? live.stats : SAMPLE_STATS;
  const q = live.query;
  const openSettings = () => useUi.getState().set({ popover: { kind: "settings", anchorId: item.instanceId } });
  const follow = (insight: string) => useLayout.getState().setWidgetSettings(item.instanceId, { insight });

  if (!stats) {
    const hint = !live.project ? messages().widgets.addProject : live.error === "unconfigured" ? messages().kit.addKey : live.error ? `${failureText("PostHog", live.error)}.` : t.loading;
    return (
      <div className={`${s.panel} ${s.empty}`}>
        <PostHogLogo size={44} />
        <div>
          <strong>PostHog</strong>
          <p title={live.error && live.error !== "unconfigured" ? live.error : undefined}>{hint}</p>
        </div>
        <button className={s.button} onClick={openSettings}>
          {t.settings}
        </button>
      </div>
    );
  }

  const isInsight = Boolean(stats.insight);
  const title = stats.insight ?? (q.event ? q.event : t.allEvents);
  const sub = isInsight ? t.insight : caption({ ...q, period }, stats);
  const current = q.insight;
  const listed = insights.some((i) => i.short_id === current || String(i.id) === current);

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <PostHogLogo size={40} />
        <div className={s.who}>
          <h2 title={title}>{title}</h2>
          <span className={s.sub}>{sub}</span>
        </div>
        {!isInsight && (
          <div className={s.segmented} role="tablist" aria-label={t.show}>
            {PERIODS.map((p) => (
              <button key={p} role="tab" aria-selected={period === p} className={period === p ? s.segOn : undefined} onClick={() => setPeriod(p)}>
                {periodName(p)}
              </button>
            ))}
          </div>
        )}
      </header>

      <Figures stats={stats} period={period} isInsight={isInsight} />

      <section className={s.chart}>
        {stats.curve.length > 1 && stats.curve.some((v) => v > 0) ? (
          <>
            <Sparkline
              values={stats.curve}
              width={CHART_W}
              height={150}
              max={Math.max(1, ...stats.curve) * 1.08}
              color={BLUE}
              tip={(v, i) => <TipText title={stats.labels[i]} value={number(Math.round(v))} />}
            />
            <div className={s.axis}>
              <span>{stats.labels[0]}</span>
              <span>{stats.labels.at(-1)}</span>
            </div>
          </>
        ) : (
          <p className={s.muted}>{stats.curve.length > 1 || !isInsight ? t.noData : null}</p>
        )}
      </section>

      {isInsight ? (
        stats.slices.length > 0 && (
          <section className={s.lists}>
            <Breakdown title={t.breakdown} rows={stats.slices} empty={t.noBreakdown} />
          </section>
        )
      ) : (
        <section className={s.lists}>
          <Breakdown title={t.countries} rows={stats.countries} empty={t.noBreakdown} />
          <Breakdown title={t.os} rows={stats.systems} empty={t.noBreakdown} />
        </section>
      )}

      <footer className={s.foot}>
        {own && isTauri && (
          <div className={s.pick}>
            <span>{t.show}</span>
            <PopUpButton
              className={s.picker}
              label={t.show}
              value={current ? (insights.find((i) => i.short_id === current || String(i.id) === current)?.short_id ?? current) : ""}
              options={[
                { options: [{ value: "", label: t.fromSettings }, ...(current && !listed ? [{ value: current, label: current }] : [])] },
                { title: t.insight, options: insights.map((i) => ({ value: i.short_id, label: i.name || i.short_id })) },
              ]}
              onChange={follow}
            />
          </div>
        )}
        <button className={s.button} onClick={openSettings}>
          {t.settings}
        </button>
      </footer>
    </div>
  );
}

function Figures({ stats, period, isInsight }: { stats: PostHogStats; period: Period; isInsight: boolean }) {
  const t = useStrings(ui);
  const curve = stats.curve;
  const peakAt = curve.length ? curve.indexOf(Math.max(...curve)) : -1;
  // A cumulative curve only grows: its average says nothing, what was added does.
  const steps = stats.cumulative ? curve.slice(1).map((v, i) => v - curve[i]!) : curve;
  const avg = steps.length ? steps.reduce((a, b) => a + b, 0) / steps.length : 0;
  const per = stats.unit === "hour" ? t.perHour : stats.unit === "week" ? t.perWeek : t.perDay;
  const compareText = isInsight ? null : period === "all" ? t.growth30 : fmt(t.vsBefore, { period: periodName(period) });
  return (
    <dl className={s.figures}>
      <div>
        <dt>{t.total}</dt>
        <dd className="tnum">{big(stats.value)}</dd>
      </div>
      {stats.delta !== undefined && (
        <div>
          <dt>{t.change}</dt>
          <dd className="tnum">
            <Delta value={stats.delta} gap={false} />
          </dd>
          {compareText && <small>{compareText}</small>}
        </div>
      )}
      {stats.gained !== undefined && (
        <div>
          <dt>{t.newUsers}</dt>
          <dd className="tnum">{big(stats.gained)}</dd>
          <small>{period === "all" ? t.growth30 : fmt(t.inPeriod, { period: periodName(period) })}</small>
        </div>
      )}
      {!stats.cumulative && peakAt >= 0 && curve.length > 1 && (
        <div>
          <dt>{t.peak}</dt>
          <dd className="tnum">{big(curve[peakAt]!)}</dd>
          <small>{stats.labels[peakAt]}</small>
        </div>
      )}
      {steps.length > 1 && (
        <div>
          <dt>{t.average}</dt>
          <dd className="tnum">{avg >= 10 ? big(avg) : number(avg, { maximumFractionDigits: 1 })}</dd>
          <small>{per}</small>
        </div>
      )}
    </dl>
  );
}

function Breakdown({ title, rows, empty }: { title: string; rows: Slice[] | null; empty: string }) {
  const top = (rows ?? []).slice(0, 8);
  const total = (rows ?? []).reduce((a, r) => a + r.value, 0);
  const max = Math.max(1, ...top.map((r) => r.value));
  return (
    <div className={s.list}>
      <div className={s.sectionHead}>{title}</div>
      {top.length === 0 ? (
        <p className={s.muted}>{rows ? empty : messages().common.loading}</p>
      ) : (
        <ul>
          {top.map((r) => (
            <li key={r.label} className={s.row}>
              <span className={s.rowName} title={r.label}>
                {r.label}
              </span>
              <span className={s.rowBar}>
                <span style={{ width: `${(r.value / max) * 100}%` }} />
              </span>
              <strong className="tnum">{big(r.value)}</strong>
              <span className={`${s.share} tnum`}>{total ? percent(r.value / total) : ""}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
