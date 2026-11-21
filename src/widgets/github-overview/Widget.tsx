import { GitHubSquare } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import type { GitHubAnswer } from "../github/Widget";
import type { WidgetProps } from "../types";
import s from "./styles.module.css";

const show = (v: number | null) => (v === null ? "—" : v >= 50 && v === 50 ? "50+" : v.toLocaleString("en-US"));

export function OverviewView({ unread, prs, stars }: { unread: number | null; prs: number | null; stars: number }) {
  return (
    <div className={`surface ${s.root}`}>
      <GitHubSquare size={44} />
      <dl className={s.rows}>
        <dt>Unread</dt>
        <dd className="tnum">{show(unread)}</dd>
        <dt>PRs</dt>
        <dd className="tnum">{prs === null ? "—" : prs.toLocaleString("en-US")}</dd>
        <dt>Stars</dt>
        <dd className="tnum">{stars.toLocaleString("en-US")}</dd>
      </dl>
    </div>
  );
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim().replace(/^@/, "");
  const { data, error, retry } = useOnline<GitHubAnswer>("github", user ? { user } : null, 5 * 60_000);
  if (!data) return <OnlineState instanceId={instanceId} logo={<GitHubSquare />} title="GitHub" error={error} retry={retry} missing={user ? null : "Add your user name in settings"} />;
  return <OverviewView unread={data.unread} prs={data.prs} stars={data.stars} />;
}
