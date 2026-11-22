import type { Activity } from "./model";
import s from "./styles.module.css";
import { FailureLine, StaleMark } from "../../components/widget-kit/Freshness";
import { messages } from "../../i18n";

const Flame = () => (
  <svg viewBox="0 0 24 24" width="17" height="17" aria-hidden>
    <defs>
      <linearGradient id="gh-flame" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stopColor="#ffb340" />
        <stop offset="1" stopColor="#ff5a1f" />
      </linearGradient>
    </defs>
    <path
      fill="url(#gh-flame)"
      d="M12.6 2.2c.4 2.6-.8 4.2-2.3 5.8C8.7 9.7 7 11.4 7 14.4 7 18 9.3 21 12.5 21s5.5-2.6 5.5-6.3c0-2.6-1.3-4.3-2.5-5.6-.2 1.5-.9 2.6-2 3.1.6-3.6-.2-7.1-.9-10z"
    />
    <path fill="#ffd27a" opacity="0.85" d="M12.4 13.2c-1.4 1.2-2.4 2.3-2.4 4 0 1.7 1.1 2.8 2.5 2.8s2.5-1.1 2.5-2.7c0-1.3-.6-2.1-1.3-2.8-.2.8-.6 1.3-1.2 1.5.2-1-.1-2-.1-2.8z"
    />
  </svg>
);

export function GithubView({
  activity,
  hint,
  columns = 14,
  error,
  updatedAt,
  onRetry,
  missingUser,
}: {
  activity: Activity | null;
  hint?: string;
  columns?: number;
  /** Last refresh failed: with no activity yet, says so instead of an empty grid. */
  error?: string | null;
  updatedAt?: number;
  onRetry?: () => void;
  missingUser?: boolean;
}) {
  const a = activity ?? { today: 0, week: 0, streak: 0, levels: Array(columns * 3).fill(0) };
  return (
    <div className={`surface ${s.root}`} title={hint}>
      <StaleMark updatedAt={updatedAt} error={activity ? error : null} />
      {!activity && (error || missingUser) ? (
        <div className={s.head}>
          {missingUser ? <span>{messages().widgets.setGithubUser}</span> : <FailureLine service="GitHub" error={error!} onRetry={onRetry} />}
        </div>
      ) : null}
      <div className={s.head} hidden={!activity && !!(error || missingUser)}>
        <span>
          <b className="tnum">{a.today}</b> today
        </span>
        <span>
          <b className="tnum">{a.week}</b> week
        </span>
        <span className={s.streak}>
          <Flame />
          <b className="tnum">{a.streak}</b> streak
        </span>
      </div>
      <div className={s.grid} style={{ gridTemplateColumns: `repeat(${columns}, 1fr)` }} aria-label={hint ?? messages().widgets.contributionGrid}>
        {a.levels.map((l, i) => (
          <span key={i} className={s[`l${Math.max(0, Math.min(4, l))}`]} />
        ))}
      </div>
    </div>
  );
}
