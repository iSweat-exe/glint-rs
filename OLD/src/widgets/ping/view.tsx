import type { MouseEvent } from "react";
import { TipText, useChartTip } from "../../components/widget-kit/ChartTip";
import { speed } from "../../components/widget-kit/format";
import type { SizeKey } from "../types";
import { KEEP, PERIOD } from "./pinger";
import { average, jitter, loss, ms, pct, quality, type Quality, type Sample } from "./stats";
import s from "./styles.module.css";
import { fmt, strings, useStrings } from "../../i18n";
import { ui } from "./i18n";

const W = 180;
const H = 22;
/** Jitter and loss over the last minute, latency grade over the last ten replies. */
const STATS_WINDOW = 60;
const GRADE_WINDOW = 10;
/** The scale never zooms in below this, so a calm 8 ms line stays flat. */
const MIN_SCALE = 50;

/** The connection grade, in the language in use. */
const label = (q: Quality): string => strings(ui)[q];

export interface PingViewProps {
  samples: Sample[];
  /** What is pinged, as the user chose it ("Router", "1.1.1.1", a host). */
  target: string;
  error: string | null;
  size: SizeKey;
  /** Live download/upload from the system provider, shown on the widest size. */
  net?: { down: number; up: number } | null;
}

/** Newest sample sits at the right edge; the axis always spans three minutes. */
const step = W / (KEEP - 1);
const xOf = (i: number, n: number) => W - (n - 1 - i) * step;

function lines(samples: Sample[], max: number): string {
  let d = "";
  let pen = false;
  samples.forEach((p, i) => {
    if (p.rtt === null) return void (pen = false);
    const y = H - 1.5 - (Math.min(p.rtt, max) / max) * (H - 3);
    d += `${pen ? "L" : "M"}${xOf(i, samples.length).toFixed(1)},${y.toFixed(1)}`;
    pen = true;
  });
  return d;
}

/** Rust's short reasons, in words a player understands. */
function friendly(e: string): string {
  const t = strings(ui);
  const reasons: Record<string, string> = { "no gateway": t.noGateway, "invalid host": t.invalidHost, "host not found": t.hostNotFound, "host has no IPv4 address": t.noIpv4 };
  return reasons[e] ?? (e.includes("Tauri shell") ? t.appOnly : e.charAt(0).toUpperCase() + e.slice(1));
}

function ago(i: number, n: number): string {
  const sec = Math.round(((n - 1 - i) * PERIOD) / 1000);
  const t = strings(ui);
  return sec === 0 ? t.now : sec < 60 ? fmt(t.secondsAgo, { s: sec }) : fmt(t.minutesAgo, { m: Math.floor(sec / 60), s: sec % 60 });
}

export function PingView({ samples, target, error, size, net }: PingViewProps) {
  const tip = useChartTip();
  const t = useStrings(ui);
  const recent = samples.slice(-STATS_WINDOW);
  const jit = jitter(recent);
  const lost = loss(recent);
  const last = samples.at(-1);
  const grade = samples.length ? quality(average(samples.slice(-GRADE_WINDOW)), jit, lost) : null;
  const max = Math.max(MIN_SCALE, ...samples.map((p) => p.rtt ?? 0)) * 1.15;
  const n = samples.length;

  const onMove = (e: MouseEvent<SVGSVGElement>) => {
    if (!n) return;
    const r = e.currentTarget.getBoundingClientRect();
    const x = r.width ? ((e.clientX - r.left) / r.width) * W : W;
    const i = Math.round(n - 1 - (W - x) / step);
    if (i < 0 || i >= n) return tip.hide();
    const rtt = samples[i]!.rtt;
    tip.show(e, <TipText title={`${target} · ${ago(i, n)}`} value={rtt === null ? strings(ui).lost : ms(rtt)} />);
  };

  return (
    <div className={`surface ${s.root}`} data-quality={grade ?? undefined}>
      <div className={s.row}>
        <span className={s.side} title={grade ? fmt(t.connection, { quality: label(grade).toLocaleLowerCase(), target }) : target}>
          <span className={s.dot} aria-hidden />
          {error && !n ? (
            <span className={s.error}>{friendly(error)}</span>
          ) : (
            <span className={`tnum ${s.latency}`}>{!last ? "—" : last.rtt === null ? t.lost : ms(last.rtt)}</span>
          )}
        </span>
        <span className={`${s.side} ${s.stats}`}>
          {size !== "medium" && (
            <span className="tnum" title={t.jitter}>
              ±{jit === null ? "—" : ms(jit).replace(" ms", "")}
            </span>
          )}
          <span className="tnum" title={t.lossTitle}>
            {fmt(t.loss, { pct: pct(lost) })}
          </span>
          {size === "xlarge" && net && (
            <span className={`tnum ${s.net}`} title={t.net}>
              ↓ {speed(net.down)} ↑ {speed(net.up)}
            </span>
          )}
        </span>
      </div>
      {tip.node}
      <svg
        className={s.chart}
        viewBox={`0 0 ${W} ${H}`}
        preserveAspectRatio="none"
        aria-hidden
        style={{ pointerEvents: "auto" }}
        onMouseMove={onMove}
        onMouseLeave={tip.hide}
      >
        {samples.map((p, i) =>
          p.rtt === null ? <line key={p.at} className={s.lost} x1={xOf(i, n)} x2={xOf(i, n)} y1={0} y2={H} /> : null,
        )}
        <path d={lines(samples, max)} className={s.line} />
      </svg>
    </div>
  );
}
