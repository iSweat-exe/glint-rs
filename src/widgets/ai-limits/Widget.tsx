import { useNow } from "../../components/widget-kit/useNow";
import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import { limitsRow } from "../../components/widget-kit/usage/rows";
import { UsageView, type UsageRow } from "../../components/widget-kit/usage/UsageView";
import type { AiUsageData } from "../../data/types";
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey, WidgetProps } from "../types";
import { messages } from "../../i18n";

export function aiLimitsRows(data: AiUsageData, now: number): UsageRow[] {
  return [
    { ...limitsRow("Claude", data.claude, now), icon: <AiLogo app="claude" mini /> },
    { ...limitsRow("ChatGPT", data.codex, now), icon: <AiLogo app="chatgpt" mini /> },
  ];
}

export function AiLimitsView({ rows }: { size: SizeKey; rows: UsageRow[] }) {
  // Always the row layout; the narrow size drops the countdown column.
  return <UsageView size="xlarge" primary={rows[0]!} rows={rows} />;
}

export default function AiLimitsWidget({ size }: WidgetProps) {
  const { data } = useWidgetData("ai-usage");
  const now = useNow("minute").getTime();
  if (!data) return <UsageView size="xlarge" primary={{ label: "", value: "", fraction: null }} rows={[]} empty={messages().widgets.readingLogs} />;
  return <AiLimitsView size={size} rows={aiLimitsRows(data, now)} />;
}
