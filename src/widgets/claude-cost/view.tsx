import { dayAgo, TipText } from "../../components/widget-kit/ChartTip";
import { Sparkline } from "../../components/widget-kit/Sparkline";
import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import type { SizeKey } from "../types";
import { usd, type CostTotals } from "./model";
import s from "./styles.module.css";

const NOTE = "Estimated at Anthropic API list prices from Claude Code's local logs. Not a bill: a Claude subscription covers this use.";

export function CostView({ size, totals, topModel, hint }: { size: SizeKey; totals: CostTotals | null; topModel?: string; hint?: string }) {
  if (!totals) {
    return (
      <div className={`surface ${s.root} ${s.empty}`} title={NOTE}>
        <AiLogo app="claude" mini />
        <span>{hint}</span>
      </div>
    );
  }
  if (size === "small") {
    return (
      <div className={`surface ${s.small}`} title={`${NOTE}\nThis month ${usd(totals.month)} · since the start ${usd(totals.all)}`}>
        <span className={s.label}>Today</span>
        <strong className="tnum">{usd(totals.today)}</strong>
        <span className={`${s.label} tnum`}>{usd(totals.month)} mo</span>
      </div>
    );
  }
  const cells: [string, number][] = [
    ["Today", totals.today],
    ["Week", totals.week],
    ["Month", totals.month],
    ["All time", totals.all],
  ];
  return (
    <div className={`surface ${s.root} ${size === "large" ? s.tight : ""}`} title={`${NOTE}\n${cells.map(([k, v]) => `${k}: ${usd(v)}`).join(" · ")}`}>
      {size === "xlarge" && (
        <span className={s.logo}>
          <AiLogo app="claude" mini />
        </span>
      )}
      <div className={s.cells}>
        {cells.map(([k, v]) => (
          <span key={k} className={s.cell}>
            <span className={s.label}>{k}</span>
            <strong className="tnum">{usd(v, size === "large")}</strong>
          </span>
        ))}
      </div>
      {size === "xlarge" && (
        <span className={s.trend}>
          <Sparkline
            values={totals.days}
            width={96}
            height={30}
            max={Math.max(0.01, ...totals.days) * 1.1}
            color="var(--sys-orange)"
            tip={(v, i) => <TipText title={i === totals.days.length - 1 ? "Today" : dayAgo(totals.days.length - 1 - i)} value={usd(v)} />}
          />
          <span className={s.label}>30 days{topModel ? ` · mostly ${topModel}` : ""}</span>
        </span>
      )}
    </div>
  );
}
