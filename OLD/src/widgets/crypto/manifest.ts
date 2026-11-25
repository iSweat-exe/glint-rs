import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "crypto",
  name: "Crypto",
  category: "stocks",
  icon: "₿",
  description: "A coin's price, its change over 24 hours and the day's line, from Binance.",
  keywords: ["bitcoin", "btc", "eth", "binance", "price", "coin"],
  sizes: { large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [{ type: "string", key: "symbol", label: "Pair (Binance)", default: "BTCUSDT", placeholder: "BTCUSDT" }],
};
