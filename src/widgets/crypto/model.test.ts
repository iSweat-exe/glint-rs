import { describe, expect, it } from "vitest";
import { formatPrice, splitPair } from "./model";

describe("crypto pair", () => {
  it("splits base and quote", () => {
    expect(splitPair("btcusdt")).toEqual(["BTC", "USDT"]);
    expect(splitPair("ETHBTC")).toEqual(["ETH", "BTC"]);
    expect(splitPair("XYZ")).toEqual(["XYZ", ""]);
  });

  it("formats like the exchange", () => {
    expect(formatPrice(80852.4)).toBe("80,852.40");
  });
});
