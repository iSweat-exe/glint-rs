import type { WidgetProps } from "../types";
import { aiLimitsRows, AiLimitsView } from "./Widget";

const NOW = 1_800_000_000_000;
const ROWS = aiLimitsRows(
  {
    now: NOW,
    claude: {
      session: { tokens: 0, startedAt: null, resetsAt: null },
      sessionPeak: 0,
      week: { tokens: 0, previous: 0 },
      topModel: null,
      lastActivity: null,
      limits: { fiveHour: { usedPercent: 41, resetsAt: NOW + 134 * 60_000 }, sevenDay: null, updatedAt: NOW },
    },
    codex: { plan: null, limits: [{ usedPercent: 34, windowMinutes: 300, resetsAt: NOW + 150 * 60_000 }], updatedAt: NOW },
  },
  NOW,
);

export default function Preview({ size }: WidgetProps) {
  return <AiLimitsView size={size} rows={ROWS} />;
}
