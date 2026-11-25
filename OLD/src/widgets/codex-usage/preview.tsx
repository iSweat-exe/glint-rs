import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import { codexRows } from "../../components/widget-kit/usage/rows";
import { UsageView } from "../../components/widget-kit/usage/UsageView";
import type { WidgetProps } from "../types";

const NOW = 1_800_000_000_000;
const SAMPLE = codexRows(
  {
    plan: null,
    limits: [
      { usedPercent: 34, windowMinutes: 300, resetsAt: NOW + 132 * 60_000 },
      { usedPercent: 21, windowMinutes: 10_080, resetsAt: NOW + 3 * 86_400_000 },
    ],
    updatedAt: NOW,
  },
  NOW,
);

export default function Preview({ size }: WidgetProps) {
  return <UsageView size={size} logo={<AiLogo app="chatgpt" />} primary={SAMPLE.primary} rows={SAMPLE.rows} />;
}
