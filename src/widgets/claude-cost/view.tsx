import { dayAgo, TipText } from "../../components/widget-kit/ChartTip";
import { Sparkline } from "../../components/widget-kit/Sparkline";
import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import type { SizeKey } from "../types";
import { usd, type CostTotals } from "./model";
import s from "./styles.module.css";
import { fmt, messages } from "../../i18n";

const note = () => messages().widgets.costNote;

export function CostView({ size, totals, topModel, hint }: { size: SizeKey; totals: CostTotals | null; topModel?: string; hint?: string }) {
  if (!totals) {
    return (
      <div className={`surface ${s.root} ${s.empty}`} title={note()}>
        <AiLogo app="claude" mini />
        <span>{hint}</span>
      </div>
    );
  }
  if (size === "small") {
    return (
      <div className={`surface ${s.small}`} title={`${note()}\n${fmt(messages().widgets.costMore, { month: usd(totals.month), all: usd(totals.all) })}`}>
        <span className={s.label}>{messages().common.today}</span>
        <strong className="tnum">{usd(totals.today)}</strong>
        <span className={`${s.label} tnum`}>{usd(totals.month)} mo</span>
      </div>
    );
  }
  const cells: [string, number][] = [
    [messages().common.today, totals.today],
    [messages().widgets.week, totals.week],
    [messages().widgets.month, totals.month],
    [messages().ai.allTime, totals.all],
  ];
  return (
    <div className={`surface ${s.root} ${size === "large" ? s.tight : ""}`} title={`${note()}\n${cells.map(([k, v]) => `${k}: ${usd(v)}`).join(" · ")}`}>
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
            tip={(v, i) => <TipText title={i === totals.days.length - 1 ? messages().common.today : dayAgo(totals.days.length - 1 - i)} value={usd(v)} />}
          />
          <span className={s.label}>30 days{topModel ? ` · mostly ${topModel}` : ""}</span>
        </span>
      )}
    </div>
  );
}
