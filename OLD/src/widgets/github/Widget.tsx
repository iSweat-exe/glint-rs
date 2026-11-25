import { GitHubDisc } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export interface GitHubAnswer {
  stars: number;
  unread: number | null;
  prs: number | null;
}

export function GitHubView({ size, unread, user }: { size: SizeKey; unread: number; user: string }) {
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <span className={s.text}>
        <strong className="tnum">{unread >= 50 ? "50+" : unread}</strong>
        <span>Unread – {user}</span>
      </span>
      <span className={s.mark}>
        <GitHubDisc />
      </span>
    </div>
  );
}

export default function Widget({ instanceId, size, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim().replace(/^@/, "");
  const { data, error, retry } = useOnline<GitHubAnswer>("github", user ? { user } : null, 5 * 60_000);
  if (data?.unread === null || data?.unread === undefined) {
    return (
      <OnlineState
        instanceId={instanceId}
        logo={<GitHubDisc size={36} />}
        title="GitHub"
        error={error}
        retry={retry}
        missing={!user ? messages().widgets.addUser : data ? messages().widgets.addToken : null}
      />
    );
  }
  return <GitHubView size={size} unread={data.unread} user={user} />;
}
