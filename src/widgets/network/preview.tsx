import type { WidgetProps } from "../types";
import { NetworkView } from "./view";

const HISTORY = Array.from({ length: 40 }, (_, i) => ({
  down: i < 34 ? 4000 : [20000, 22000, 60000, 64000, 120000, 150000][i - 34]!,
  up: i < 35 ? 2500 : [9000, 12000, 30000, 52000, 61000][i - 35]!,
}));

export default function NetworkPreview(_: WidgetProps) {
  return <NetworkView down={150_000} up={61_000} history={HISTORY} />;
}
