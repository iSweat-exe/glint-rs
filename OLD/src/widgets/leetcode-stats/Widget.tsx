import { useMemo } from "react";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { LogoSquare } from "../../components/widget-kit/tiles/Tiles";
import type { SizeKey, WidgetProps } from "../types";
import { currentStreak, lastDays, level, type LeetAnswer } from "./model";
import s from "./styles.module.css";
import { messages } from "../../i18n";

/** SF Symbols' flame.fill, in LeetCode orange. */
const Flame = () => (
  <svg viewBox="0 0 16 16" width="10" height="10" aria-hidden style={{ verticalAlign: "-1px" }}>
    <path d="M8.6 1C9 3.4 12.5 5 12.5 9.2A4.5 4.5 0 0 1 3.5 9.6c0-1.9 1-3.2 2-4 .1 1.3.6 2.1 1.4 2.5C6.7 5.6 7.4 3 8.6 1z" fill="#ffa116" />
  </svg>
);

/** Brackets on LeetCode's orange: identifies the service without its logo file. */
const LeetLogo = () => (
  <LogoSquare background="#ffa116" size={36} radius={9}>
    <svg viewBox="0 0 24 24" width={20} height={20} fill="none" stroke="#fff" strokeWidth={2.4} strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      <path d="M8.5 7 3.8 12l4.7 5M15.5 7l4.7 5-4.7 5" />
    </svg>
  </LogoSquare>
);

const COLORS = ["var(--c-fill-strong)", "#6b4a12", "#9a6a14", "#d48b14", "#ffa116"];

export function LeetView({ size, solved, streak, levels }: { size: SizeKey; solved: number; streak: number; levels: number[] }) {
  const cols = size === "xlarge" ? 24 : 14;
  return (
    <div className={`surface ${s.root}`}>
      <div className={s.head}>
        <span>
          <strong className="tnum">{solved}</strong> solved
        </span>
        <span>
          <Flame /> <strong className="tnum">{streak}</strong> streak
        </span>
      </div>
      <div className={s.grid} style={{ gridTemplateColumns: `repeat(${cols}, 8px)` }} aria-hidden>
        {levels.slice(-cols * 3).map((l, i) => (
          <i key={i} style={{ background: COLORS[l] }} />
        ))}
      </div>
    </div>
  );
}

export default function Widget({ instanceId, size, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim();
  const { data, error, retry } = useOnline<LeetAnswer>("leetcode", user ? { user } : null, 30 * 60_000);
  const u = data?.data?.matchedUser;
  const days = useMemo(() => {
    try {
      return lastDays(JSON.parse(u?.userCalendar?.submissionCalendar ?? "{}"), 72);
    } catch {
      return lastDays({}, 72);
    }
  }, [u]);
  if (!u) {
    const logo = <LeetLogo />;
    return <OnlineState instanceId={instanceId} logo={logo} title="LeetCode" error={data && !u ? "user not found" : error} retry={retry} missing={user ? null : messages().widgets.addUser} />;
  }
  const solved = u.submitStatsGlobal.acSubmissionNum.find((d) => d.difficulty === "All")?.count ?? 0;
  // Columns are days: three rows, newest at the bottom right.
  const cols = size === "xlarge" ? 24 : 14;
  const recent = days.slice(-cols * 3);
  const levels = Array.from({ length: cols * 3 }, (_, i) => level(recent[(i % cols) * 3 + Math.floor(i / cols)] ?? 0));
  return <LeetView size={size} solved={solved} streak={currentStreak(days)} levels={levels} />;
}
