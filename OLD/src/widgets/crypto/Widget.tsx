import { usePoll } from "../../components/widget-kit/usePoll";
import type { WidgetProps } from "../types";
import { fetchQuote } from "./model";
import { CryptoView } from "./view";

export default function CryptoWidget({ settings }: WidgetProps) {
  const symbol = String(settings.symbol || "BTCUSDT").trim().toUpperCase();
  const { data, error, updatedAt, retry } = usePoll(`crypto:${symbol}`, () => fetchQuote(symbol), 30_000);
  return <CryptoView symbol={symbol} quote={data ?? null} error={error} updatedAt={updatedAt} onRetry={retry} />;
}
