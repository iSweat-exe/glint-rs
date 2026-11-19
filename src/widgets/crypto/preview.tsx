import type { WidgetProps } from "../types";
import { CryptoView } from "./view";

const LINE = [0, 2, 4, 6, 7, 7.5, 7, 6, 4, 2, 1, 0.5, 0, 0.5, 2, 4, 6, 8, 9.5, 10, 9.5, 8, 6, 4, 3, 2.5, 3, 3.5].map((v) => 80000 + v * 140);

export default function CryptoPreview(_: WidgetProps) {
  return <CryptoView symbol="BTCUSDT" quote={{ price: 80852.4, changePct: 2.41, line: LINE }} />;
}
