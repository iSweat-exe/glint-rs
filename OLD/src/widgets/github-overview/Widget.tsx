import { GitHubSquare } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import type { GitHubAnswer } from "../github/Widget";
import type { WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

const show = (v: number | null) => (v === null ? "—" : v >= 50 && v === 50 ? `${number(50)}+` : number(v));

export function OverviewView({ unread, prs, stars }: { unread: number | null; prs: number | null; stars: number }) {
  return (
    <div className={`surface ${s.root}`}>
      <GitHubSquare size={44} />
      <dl className={s.rows}>
        <dt>{messages().widgets.unread}</dt>
        <dd className="tnum">{show(unread)}</dd>
        <dt>{messages().widgets.prs}</dt>
        <dd className="tnum">{prs === null ? "—" : number(prs)}</dd>
        <dt>{messages().widgets.stars}</dt>
        <dd className="tnum">{number(stars)}</dd>
      </dl>
    </div>
  );
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim().replace(/^@/, "");
  const { data, error, retry } = useOnline<GitHubAnswer>("github", user ? { user } : null, 5 * 60_000);
  if (!data) return <OnlineState instanceId={instanceId} logo={<GitHubSquare />} title="GitHub" error={error} retry={retry} missing={user ? null : messages().widgets.addUser} />;
  return <OverviewView unread={data.unread} prs={data.prs} stars={data.stars} />;
}
