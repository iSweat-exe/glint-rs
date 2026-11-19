import { useId } from "react";
import { formatPrice, splitPair, type Quote } from "./model";
import s from "./styles.module.css";

const COINS: Record<string, { color: string; glyph: string }> = {
  BTC: { color: "#f7931a", glyph: "₿" },
  ETH: { color: "#627eea", glyph: "Ξ" },
  SOL: { color: "#9945ff", glyph: "◎" },
  BNB: { color: "#f3ba2f", glyph: "B" },
  XRP: { color: "#23292f", glyph: "X" },
  DOGE: { color: "#c2a633", glyph: "Ð" },
};

const W = 200;
const H = 22;

export function CryptoView({ symbol, quote, hint }: { symbol: string; quote: Quote | null; hint?: string }) {
  const id = useId();
  const [base, q] = splitPair(symbol);
  const coin = COINS[base] ?? { color: "var(--c-fill-strong)", glyph: base.charAt(0) };
  const up = (quote?.changePct ?? 0) >= 0;
  const color = up ? "var(--sys-green)" : "var(--sys-red)";
  const line = quote?.line ?? [];
  const min = Math.min(...line);
  const max = Math.max(...line);
  const pts = line.map((v, i) => [(i / Math.max(1, line.length - 1)) * W, H - 2 - ((v - min) / (max - min || 1)) * (H - 5)] as const);
  const d = pts.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  const end = pts.at(-1);

  return (
    <div className={`surface ${s.root}`} title={hint}>
      <div className={s.head}>
        <span className={s.pair}>
          <span className={s.coin} style={{ background: coin.color }}>
            {coin.glyph}
          </span>
          {base}
          {q && `/${q}`}
        </span>
        <span className={s.right}>
          <span className={`${s.price} tnum`}>{quote ? formatPrice(quote.price) : "—"}</span>
          {quote && (
            <span className={`${s.change} tnum`} style={{ color }}>
              {up ? "▲" : "▼"} {Math.abs(quote.changePct).toFixed(2)}%
            </span>
          )}
        </span>
      </div>
      <svg className={s.chart} viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" aria-hidden>
        <defs>
          <linearGradient id={id} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={color} stopOpacity="0.32" />
            <stop offset="1" stopColor={color} stopOpacity="0" />
          </linearGradient>
        </defs>
        {d && <path d={`${d} L${W},${H} L0,${H} Z`} fill={`url(#${CSS.escape(id)})`} />}
        {d && <path d={d} fill="none" stroke={color} strokeWidth="2" strokeLinejoin="round" strokeLinecap="round" vectorEffect="non-scaling-stroke" />}
      </svg>
      {end && <span className={s.dot} style={{ background: color, top: `calc(100% - 9px - ${H}px + ${end[1]}px)` }} />}
    </div>
  );
}
