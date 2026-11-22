import { useNow } from "../../components/widget-kit/useNow";
import { AiLogo } from "../../components/widget-kit/usage/AiLogo";
import { claudeRows } from "../../components/widget-kit/usage/rows";
import { UsageView } from "../../components/widget-kit/usage/UsageView";
import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function ClaudeUsageWidget({ size }: WidgetProps) {
  const { data, status } = useWidgetData("ai-usage");
  const now = useNow("minute").getTime();
  const c = data?.claude;
  const logo = <AiLogo app="claude" />;
  if (!c) {
    // A failed read must say so, not stay on "Reading logs…" forever.
    const empty = data ? messages().widgets.claudeNotFound : status === "error" ? messages().widgets.claudeReadFailed : messages().widgets.readingLogs;
    return <UsageView size={size} logo={logo} primary={{ label: "", value: "", fraction: null }} rows={[]} empty={empty} />;
  }
  const { primary, rows } = claudeRows(c, now);
  return <UsageView size={size} logo={logo} primary={primary} rows={rows} />;
}
