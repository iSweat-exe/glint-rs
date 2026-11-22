import { number } from "../../i18n/intl";
export interface Quote {
  price: number;
  changePct: number;
  /** Closing prices over the last 24 h. */
  line: number[];
}

const QUOTES = ["USDT", "USDC", "FDUSD", "BUSD", "EUR", "TRY", "BTC", "ETH", "BNB"];

/** "BTCUSDT" -> ["BTC", "USDT"]. */
export function splitPair(symbol: string): [string, string] {
  const s = symbol.toUpperCase();
  const q = QUOTES.find((q) => s.endsWith(q) && s.length > q.length);
  return q ? [s.slice(0, -q.length), q] : [s, ""];
}

export async function fetchQuote(symbol: string): Promise<Quote> {
  const base = "https://api.binance.com/api/v3";
  const [t, k] = await Promise.all([
    fetch(`${base}/ticker/24hr?symbol=${encodeURIComponent(symbol)}`),
    fetch(`${base}/klines?symbol=${encodeURIComponent(symbol)}&interval=30m&limit=48`),
  ]);
  if (!t.ok) throw new Error(t.status === 400 ? `Unknown pair ${symbol}` : `Binance ${t.status}`);
  const ticker = (await t.json()) as { lastPrice: string; priceChangePercent: string };
  const klines = k.ok ? ((await k.json()) as [number, string, string, string, string][]) : [];
  return {
    price: Number(ticker.lastPrice),
    changePct: Number(ticker.priceChangePercent),
    line: klines.map((c) => Number(c[4])),
  };
}

export function formatPrice(p: number): string {
  const digits = p >= 1000 ? 2 : p >= 1 ? 3 : 6;
  return number(p, { minimumFractionDigits: 2, maximumFractionDigits: digits });
}
