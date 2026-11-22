import { useNow } from "../../components/widget-kit/useNow";
import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import { codexRows } from "../../components/widget-kit/usage/rows";
import { UsageView } from "../../components/widget-kit/usage/UsageView";
import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function CodexUsageWidget({ size }: WidgetProps) {
  const { data } = useWidgetData("ai-usage");
  const now = useNow("minute").getTime();
  const c = data?.codex;
  const logo = <AiLogo app="chatgpt" />;
  if (!c) {
    const empty = data ? messages().widgets.noCodex : messages().widgets.readingLogs;
    return <UsageView size={size} logo={logo} primary={{ label: "", value: "", fraction: null }} rows={[]} empty={empty} />;
  }
  const { primary, rows } = codexRows(c, now);
  return <UsageView size={size} logo={logo} primary={primary} rows={rows} />;
}
