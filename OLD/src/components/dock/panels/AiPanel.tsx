import { useMemo } from "react";
import type { CodexLimit } from "../../../data/types";
import { useWidgetData } from "../../../data/useWidgetData";
import { totals, usd } from "../../../widgets/claude-cost/model";
import { dayAgo, TipText } from "../../widget-kit/ChartTip";
import { Sparkline } from "../../widget-kit/Sparkline";
import { AiLogo } from "../../widget-kit/usage/AiLogo";
import { tokens, until } from "../../widget-kit/usage/UsageView";
import s from "./aiPanel.module.css";
import { fmt, messages, useMessages } from "../../../i18n";
import { capitalize, percent, relativeTime } from "../../../i18n/intl";

const pct = (v: number | null | undefined) => (v === null || v === undefined ? "—" : percent(Math.round(v) / 100));
const tone = (v: number | null | undefined) => (v === null || v === undefined ? "var(--c-text-tertiary)" : v >= 90 ? "var(--sys-red)" : v >= 70 ? "var(--sys-orange)" : "var(--sys-green)");
const windowName = (m: number) => {
  const t = messages().ai;
  return m >= 10_080 ? t.weekly : m >= 1440 ? fmt(t.days, { n: Math.round(m / 1440) }) : fmt(t.hours, { n: Math.round(m / 60) });
};

/**
 * Claude and Codex in full, opened from any AI widget: plan limits and when
 * they reset, tokens, the estimated API cost by period with its 30-day curve,
 * and what each model cost.
 */
export function AiPanel() {
  const { data, status } = useWidgetData("ai-usage");
  const now = data?.now ?? Date.now();
  const claude = data?.claude ?? null;
  const t = useMemo(() => totals(data?.claudeCost), [data?.claudeCost]);
  const models = data?.claudeCost?.byModel ?? [];
  const topUsd = Math.max(0.01, ...models.map((m) => m.usd));
  const tr = useMessages().ai;
  const c = useMessages().common;

  if (!data) return <div className={`${s.panel} ${s.empty}`}>{status === "loading" ? tr.reading : tr.appOnly}</div>;
  if (!claude && !data.codex) return <div className={`${s.panel} ${s.empty}`}>{tr.none}</div>;

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <h2>{tr.title}</h2>
        {claude?.limits?.source && <span className={s.sub}>{fmt(tr.limitsFrom, { source: claude.limits.source === "anthropic" ? "Anthropic" : "Claude Code" })}</span>}
      </header>

      {claude && (
        <section className={s.block}>
          <div className={s.blockHead}>
            <AiLogo app="claude" mini />
            <strong>Claude</strong>
            {claude.topModel && <span className={s.sub}>{fmt(tr.mostly, { model: claude.topModel.name })}</span>}
          </div>
          <div className={s.cards}>
            <Limit label={tr.fiveHour} value={claude.limits?.fiveHour?.usedPercent} reset={claude.limits?.fiveHour?.resetsAt} now={now} />
            <Limit label={tr.weeklyLimit} value={claude.limits?.sevenDay?.usedPercent} reset={claude.limits?.sevenDay?.resetsAt} now={now} />
            <Card k={tr.session} v={tokens(claude.session.tokens)} sub={claude.sessionPeak ? fmt(tr.peak, { n: tokens(claude.sessionPeak) }) : undefined} />
            <Card k={tr.week} v={tokens(claude.week.tokens)} sub={claude.week.previous ? fmt(tr.lastWeek, { n: tokens(claude.week.previous) }) : undefined} />
          </div>
        </section>
      )}

      {data.claudeCost && (
        <section className={s.block}>
          <div className={s.blockHead}>
            <strong>{tr.cost}</strong>
            <span className={s.sub}>{tr.costNote}</span>
          </div>
          <div className={s.cards}>
            <Card k={c.today} v={usd(t.today)} />
            <Card k={tr.week} v={usd(t.week)} />
            <Card k={tr.month} v={usd(t.month)} />
            <Card k={tr.allTime} v={usd(t.all)} />
          </div>
          <div className={s.chart}>
            <Sparkline
              values={t.days}
              width={640}
              height={70}
              max={Math.max(0.01, ...t.days) * 1.15}
              color="var(--sys-orange)"
              tip={(v, i) => <TipText title={i === t.days.length - 1 ? c.today : dayAgo(t.days.length - 1 - i)} value={usd(v)} />}
            />
            <div className={s.axis}>
              <span>{capitalize(relativeTime(-30, "day"))}</span>
              <span className="tnum">peak {usd(Math.max(...t.days))}/day</span>
              <span>{c.today}</span>
            </div>
          </div>
          {models.length > 0 && (
            <ul className={s.models}>
              {models.slice(0, 5).map((m) => (
                <li key={m.name}>
                  <span>{m.name}</span>
                  <span className={s.bar}>
                    <span style={{ width: `${(m.usd / topUsd) * 100}%` }} />
                  </span>
                  <strong className="tnum">{usd(m.usd)}</strong>
                </li>
              ))}
            </ul>
          )}
        </section>
      )}

      {data.codex && (
        <section className={s.block}>
          <div className={s.blockHead}>
            <AiLogo app="chatgpt" mini />
            <strong>Codex</strong>
            {data.codex.plan && <span className={s.sub}>{data.codex.plan}</span>}
          </div>
          <div className={s.cards}>
            {data.codex.limits.map((l: CodexLimit) => (
              <Limit key={l.windowMinutes} label={fmt(tr.limit, { window: windowName(l.windowMinutes) })} value={l.usedPercent} reset={l.resetsAt} now={now} />
            ))}
            {data.codex.limits.length === 0 && <span className={s.sub}>{tr.noLimits}</span>}
          </div>
        </section>
      )}
    </div>
  );
}

function Card({ k, v, sub }: { k: string; v: string; sub?: string }) {
  return (
    <div className={s.card}>
      <span className={s.k}>{k}</span>
      <strong className="tnum">{v}</strong>
      {sub && <span className={`${s.k} tnum`}>{sub}</span>}
    </div>
  );
}

function Limit({ label, value, reset, now }: { label: string; value: number | null | undefined; reset: number | null | undefined; now: number }) {
  return (
    <div className={s.card}>
      <span className={s.k}>{label}</span>
      <strong className="tnum" style={{ color: tone(value) }}>
        {pct(value)}
      </strong>
      <span className={s.meter}>
        <span style={{ width: `${Math.min(100, Math.max(0, value ?? 0))}%`, background: tone(value) }} />
      </span>
      <span className={`${s.k} tnum`}>{reset ? fmt(messages().ai.resetsIn, { time: until(reset, now) }) : "—"}</span>
    </div>
  );
}
