import { relative } from "../../components/widget-kit/format";
import { FailureLine, StaleMark } from "../../components/widget-kit/Freshness";
import type { CalSource } from "./data";
import s from "./styles.module.css";
import { messages } from "../../i18n";
import { time as clockTime } from "../../i18n/intl";

const DAYS = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

/** Minimal event shape the dock view needs (fetched or local). */
interface ViewEvent {
  title: string;
  start: number;
  allDay: boolean;
  end?: number;
  source?: CalSource;
}

export const CalGlyph = ({ size = 16, color = "#3b82f6" }: { size?: number; color?: string }) => (
  <svg viewBox="0 0 16 16" width={size} height={size} aria-hidden>
    <rect x="0.5" y="0.5" width="15" height="15" rx="4" fill={color} />
    <rect x="3.5" y="4.5" width="9" height="8" rx="1.6" fill="none" stroke="#fff" strokeWidth="1.3" />
    <path d="M3.5 7h9M6 3.4v2.2M10 3.4v2.2" stroke="#fff" strokeWidth="1.3" strokeLinecap="round" />
  </svg>
);

export const SOURCE: Record<CalSource, { label: string; bg: string; text: string }> = {
  google: { label: "G", bg: "#fff", text: "#4285f4" },
  outlook: { label: "O", bg: "#0a64d2", text: "#fff" },
  icloud: { label: "", bg: "linear-gradient(180deg,#5ac8fa,#007aff)", text: "#fff" },
  ics: { label: "", bg: "#3b82f6", text: "#fff" },
  local: { label: "", bg: "#ff9f0a", text: "#fff" },
};

/** App-icon style tile for a calendar source (dock badges, panel cells and agenda). */
export function SourceIcon({ source, size = 24 }: { source: CalSource; size?: number }) {
  if (source === "ics" || source === "local") return <CalGlyph size={size} color={source === "local" ? "#ff9f0a" : "#3b82f6"} />;
  const v = SOURCE[source];
  return (
    <span
      aria-hidden
      style={{
        width: size,
        height: size,
        flex: "none",
        display: "grid",
        placeItems: "center",
        borderRadius: size * 0.27,
        background: v.bg,
        color: v.text,
        fontSize: size * 0.58,
        fontWeight: 800,
        lineHeight: 1,
        boxShadow: "inset 0 0 0 0.5px rgba(0,0,0,0.12)",
      }}
    >
      {source === "icloud" ? (
        <svg viewBox="0 0 16 16" width={size * 0.62} height={size * 0.62} aria-hidden>
          <path d="M4.6 12.2h7.1a2.8 2.8 0 0 0 .3-5.6 3.9 3.9 0 0 0-7.4-.6 3.1 3.1 0 0 0 0 6.2z" fill="#fff" />
        </svg>
      ) : (
        v.label
      )}
    </span>
  );
}

function time(e: ViewEvent) {
  if (e.allDay) return messages().calendar.allDay;
  return clockTime(e.start);
}

export function CalendarView({
  event,
  sources,
  now,
  empty,
  error,
  updatedAt,
  onRetry,
}: {
  event: ViewEvent | null;
  sources: CalSource[];
  now: number;
  empty: string;
  /** Last refresh failed; `event` (if any) comes from the last good fetch. */
  error?: string | null;
  updatedAt?: number;
  onRetry?: () => void;
}) {
  const day = new Date(event ? event.start : now);
  const ongoing = event && event.start <= now;
  return (
    <div className={`surface ${s.root}`}>
      <StaleMark updatedAt={updatedAt} error={event ? error : null} />
      <div className={s.tile}>
        <span className={s.dow}>{DAYS[day.getDay()]}</span>
        <span className={`${s.dom} tnum`}>{day.getDate()}</span>
      </div>
      <div className={s.body}>
        {event ? (
          <>
            <div className={s.title}>
              <CalGlyph />
              <span>{event.title}</span>
            </div>
            <div className={s.meta}>
              {time(event)} · {ongoing ? "now" : relative(event.start - now)}
            </div>
          </>
        ) : (
          <div className={s.meta}>{error && !event ? <FailureLine service="your calendar" error={error} onRetry={onRetry} /> : empty}</div>
        )}
      </div>
      {sources.length > 0 && (
        <div className={s.sources}>
          {sources.map((src) =>
            src === "ics" || src === "local" ? (
              <CalGlyph key={src} size={15} color={src === "local" ? "#ff9f0a" : undefined} />
            ) : (
              <span key={src} className={s.source} style={{ background: SOURCE[src].bg, color: SOURCE[src].text }}>
                {SOURCE[src].label}
              </span>
            ),
          )}
        </div>
      )}
    </div>
  );
}
