import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import { claudeRows } from "../../components/widget-kit/usage/rows";
import { UsageView } from "../../components/widget-kit/usage/UsageView";
import type { WidgetProps } from "../types";

const NOW = 1_800_000_000_000;
const SAMPLE = claudeRows(
  {
    session: { tokens: 18_400_000, startedAt: NOW - 3 * 3_600_000, resetsAt: NOW + 85 * 60_000 },
    sessionPeak: 54_000_000,
    week: { tokens: 236_000_000, previous: 310_000_000 },
    topModel: { name: "Opus 5.5", tokens: 31_000_000 },
    lastActivity: NOW,
    limits: {
      fiveHour: { usedPercent: 64, resetsAt: NOW + 85 * 60_000 },
      sevenDay: { usedPercent: 37, resetsAt: NOW + 4 * 86_400_000 },
      updatedAt: NOW,
    },
  },
  NOW,
);

export default function Preview({ size }: WidgetProps) {
  return <UsageView size={size} logo={<AiLogo app="claude" />} primary={SAMPLE.primary} rows={SAMPLE.rows} />;
}
