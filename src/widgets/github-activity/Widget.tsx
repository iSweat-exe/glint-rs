import { usePoll } from "../../components/widget-kit/usePoll";
import { isTauri, web } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { isoDay, summarize } from "./model";
import { GithubView } from "./view";
import { messages } from "../../i18n";

export default function GithubActivityWidget({ settings, size }: WidgetProps) {
  const columns = size === "xlarge" ? 24 : 14;
  const user = String(settings.user ?? "").trim();
  const { data, error, updatedAt, retry } = usePoll(user && isTauri ? `gh:${user}` : null, () => web.github(user), 30 * 60_000);
  const hint = !user ? messages().widgets.setGithubUserLong : error ?? undefined;
  return (
    <GithubView
      activity={data ? summarize(data, isoDay(), columns) : null}
      hint={hint}
      columns={columns}
      error={user ? error : null}
      updatedAt={updatedAt}
      onRetry={retry}
      missingUser={!user && isTauri}
    />
  );
}
