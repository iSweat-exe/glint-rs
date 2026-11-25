import { useEffect, useState } from "react";
import s from "./freshness.module.css";
import { fmt, getLocale, messages } from "../../i18n";

/** "just now", "4 min ago", "3 h ago", "2 days ago". */
export function ago(ts: number, now = Date.now()): string {
  const t = messages().kit;
  const sec = Math.max(0, Math.round((now - ts) / 1000));
  if (sec < 60) return t.justNow;
  const min = Math.round(sec / 60);
  if (min < 60) return fmt(t.minAgo, { n: min });
  const h = Math.round(min / 60);
  if (h < 24) return fmt(t.hoursAgo, { n: h });
  const d = Math.round(h / 24);
  return d === 1 ? t.yesterday : fmt(t.daysAgo, { n: d });
}

/** The current time, re-read every `every` ms (relative labels stay right). */
export function useNow(every = 30_000): number {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), every);
    return () => clearInterval(t);
  }, [every]);
  return now;
}

/** "Updated 4 min ago" (or null when nothing went wrong). */
export function useStaleLabel(updatedAt: number | undefined, error: string | null | undefined): string | null {
  const now = useNow();
  if (!error) return null;
  return updatedAt ? fmt(messages().kit.updated, { ago: ago(updatedAt, now) }) : null;
}

/**
 * Friendly line for a widget that has no value to show because the request
 * failed. The raw error stays available as a tooltip (and in the log file).
 */
export function failureText(service: string, error: string): string {
  const t = messages().kit;
  if (typeof navigator !== "undefined" && navigator.onLine === false) return t.offlineRetry;
  if (/\b(401|403)\b|unauthor|forbidden|refused|invalid.*(key|token)|(key|token).*(invalid|expired)/i.test(error)) return fmt(t.checkKey, { service });
  if (/\b404\b|not found|unknown (user|pair|account)/i.test(error)) return fmt(t.notFound, { service });
  if (/\b429\b|rate.?limit|too many/i.test(error)) return fmt(t.slowDown, { service });
  if (/\b5\d\d\b|unavailable|maintenance/i.test(error)) return fmt(t.trouble, { service });
  if (/timed? ?out|timeout/i.test(error)) return fmt(t.notAnswering, { service });
  return fmt(t.cantReach, { service });
}

/**
 * "Retry" next to a failure line: asks again now instead of waiting for the
 * next (backed-off) try. Stops the click so the widget's own action (open a
 * panel, settings) doesn't fire too.
 */
export function RetryButton({ onRetry, label = messages().common.retry }: { onRetry?: () => void; label?: string }) {
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!busy) return;
    const t = setTimeout(() => setBusy(false), 1500);
    return () => clearTimeout(t);
  }, [busy]);
  if (!onRetry) return null;
  return (
    <button
      type="button"
      className={s.retry}
      disabled={busy}
      onPointerDown={(e) => e.stopPropagation()}
      onClick={(e) => {
        e.stopPropagation();
        setBusy(true);
        onRetry();
      }}
    >
      {busy ? messages().kit.retrying : label}
    </button>
  );
}

/** A failure line with its Retry button, for widgets that have nothing to show. */
export function FailureLine({ service, error, onRetry, className }: { service: string; error: string; onRetry?: () => void; className?: string }) {
  return (
    <span className={`${s.failure} ${className ?? ""}`} title={error} role="status">
      <span className={s.failureText}>{failureText(service, error)}</span>
      <RetryButton onRetry={onRetry} />
    </span>
  );
}

/**
 * Small mark in a widget's corner while it shows a value it could not
 * refresh: the value stays readable, the mark (and its tooltip) says how old
 * it is. Renders nothing while everything is fine.
 */
export function StaleMark({ updatedAt, error }: { updatedAt?: number; error: string | null | undefined }) {
  const label = useStaleLabel(updatedAt, error);
  if (!error) return null;
  const text = label ? fmt(messages().kit.couldntRefreshLabel, { label: label.toLocaleLowerCase(getLocale()) }) : messages().kit.couldntRefresh;
  return <span className={s.mark} title={text} aria-label={text} role="status" />;
}

/** Placeholder bar where a number will appear (first launch, nothing cached). */
export function SkeletonText({ width = "3.5em", height = "0.9em" }: { width?: string; height?: string }) {
  return <span className={s.skeleton} style={{ width, height }} aria-label={messages().common.loading} />;
}
