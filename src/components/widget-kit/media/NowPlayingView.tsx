import { memo, type MouseEvent, type ReactNode } from "react";
import type { MediaSession } from "../../../data/types";
import type { SizeKey } from "../../../widgets/types";
import { editing } from "../tiles/Press";
import type { MediaAction } from "./useNowPlaying";
import s from "./media.module.css";
import { messages } from "../../../i18n";

export type NowPlayingVariant = "full" | "compact" | "mini" | "bar";

export interface NowPlayingViewProps {
  variant: NowPlayingVariant;
  size: SizeKey;
  session: MediaSession | null;
  art: string | null;
  playing: boolean;
  position: number;
  /** Absent in previews and edit mode: buttons render but do nothing. */
  onControl?: (action: MediaAction) => void;
}

const PlayGlyph = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden>
    <path d="M8 5.6v12.8c0 .8.9 1.3 1.6.8l10-6.4a1 1 0 0 0 0-1.6l-10-6.4c-.7-.5-1.6 0-1.6.8Z" />
  </svg>
);
const PauseGlyph = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden>
    <rect x="6.5" y="5" width="4" height="14" rx="1.3" />
    <rect x="13.5" y="5" width="4" height="14" rx="1.3" />
  </svg>
);
const NextGlyph = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden>
    <path d="M5 6.7v10.6c0 .7.8 1.1 1.4.7l7.3-5.3a.9.9 0 0 0 0-1.4L6.4 6c-.6-.4-1.4 0-1.4.7Z" />
    <rect x="16" y="5.5" width="2.6" height="13" rx="1.1" />
  </svg>
);
const PrevGlyph = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden style={{ transform: "scaleX(-1)" }}>
    <path d="M5 6.7v10.6c0 .7.8 1.1 1.4.7l7.3-5.3a.9.9 0 0 0 0-1.4L6.4 6c-.6-.4-1.4 0-1.4.7Z" />
    <rect x="16" y="5.5" width="2.6" height="13" rx="1.1" />
  </svg>
);
function Btn({
  kind,
  action,
  enabled,
  onControl,
  children,
  label,
}: {
  /** hover: shown only while the pointer is on the widget; bare: no disc. */
  kind: "primary" | "soft" | "plain" | "hover" | "bare";
  action: MediaAction;
  enabled: boolean;
  onControl?: (a: MediaAction) => void;
  children: ReactNode;
  label: string;
}) {
  // One rule for every control: outside edit mode a click on it is its own,
  // always (even when the app can't do it right now), and never opens the
  // panel. In edit mode it falls through to the dock item (resize, drag).
  const click = (e: MouseEvent) => {
    if (editing()) return;
    e.stopPropagation();
    if (enabled) onControl?.(action);
  };
  // Static previews (gallery cards are buttons themselves): no nested button.
  if (!onControl) {
    return (
      <span className={`${s.btn} ${s[kind]}`} aria-hidden>
        {children}
      </span>
    );
  }
  return (
    <button
      type="button"
      className={`${s.btn} ${s[kind]} ${enabled ? "" : s.off}`}
      onClick={click}
      onPointerDown={(e) => !editing() && e.stopPropagation()}
      // Not `disabled`: a disabled button lets the click reach the widget,
      // which then opened the panel instead of doing nothing.
      aria-disabled={!enabled}
      aria-label={label}
    >
      {children}
    </button>
  );
}

function Art({ src, round, playing }: { src: string | null; round?: boolean; playing?: boolean }) {
  return (
    <div className={`${s.art} ${round ? s.round : ""} ${round && playing ? s.spin : ""}`}>
      {src ? <img src={src} alt="" draggable={false} /> : <span className={s.artEmpty} />}
    </div>
  );
}

function Progress({ position, duration }: { position: number; duration: number }) {
  const pct = duration > 0 ? Math.min(100, (position / duration) * 100) : 0;
  return (
    <div className={s.track} aria-hidden>
      <div className={s.fill} style={{ width: `${pct}%` }} />
    </div>
  );
}

/** One component, four layouts (full, compact, mini, bar) × sizes. */
export const NowPlayingView = memo(function NowPlayingView({ variant, size, session, art, playing, position, onControl }: NowPlayingViewProps) {
  const title = session?.title || messages().kit.notPlaying;
  const subtitle = session ? session.artist || session.app : messages().kit.playSomething;
  // Looks enabled whenever the app allows it; in previews/edit mode clicks are simply ignored.
  const can = (k: "canPlayPause" | "canNext" | "canPrevious") => !!session?.[k];
  const PlayPause = playing ? PauseGlyph : PlayGlyph;

  if (variant === "mini") {
    const pct = session && session.durationMs > 0 ? position / session.durationMs : 0;
    const r = 20;
    const c = 2 * Math.PI * r;
    return (
      <div
        className={`surface ${s.root} ${s.mini} ${s[size]}`}
        title={session ? `${session.title} — ${session.artist}` : messages().kit.notPlaying}
        role={size === "small" && onControl ? "button" : undefined}
        tabIndex={size === "small" && onControl ? 0 : undefined}
        aria-label={size === "small" && onControl ? (playing ? messages().media.pause : messages().media.play) : undefined}
        onKeyDown={(e) => {
          if (size === "small" && onControl && !editing() && (e.key === "Enter" || e.key === " ")) {
            e.preventDefault();
            e.stopPropagation();
            if (can("canPlayPause")) onControl("play-pause");
          }
        }}
        // Small mini is one big play/pause button: a click is always that
        // (nothing at all when the app can't), never the panel some of the time.
        onPointerDown={(e) => size === "small" && onControl && !editing() && e.stopPropagation()}
        onClick={(e) => {
          if (size !== "small" || !onControl || editing()) return;
          e.stopPropagation();
          if (can("canPlayPause")) onControl("play-pause");
        }}
      >
        <div className={s.ringBox}>
          <svg className={s.ring} viewBox="0 0 46 46" aria-hidden>
            <circle cx="23" cy="23" r={r} className={s.ringTrack} />
            <circle cx="23" cy="23" r={r} className={s.ringFill} strokeDasharray={c} strokeDashoffset={c * (1 - pct)} />
          </svg>
          <span className={s.ringGlyph}>
            <PlayPause />
          </span>
        </div>
        {size === "medium" && (
          <div className={s.text}>
            <span className={s.title}>{title}</span>
            <span className={s.subtitle}>{subtitle}</span>
          </div>
        )}
      </div>
    );
  }

  const showProgress = variant === "bar" && !!session && session.durationMs > 0;

  return (
    <div className={`surface ${s.root} ${s[variant]} ${s[size]}`}>
      <Art src={art} />
      <div className={s.text}>
        <span className={s.title}>{title}</span>
        <span className={s.subtitle}>{subtitle}</span>
        {showProgress && <Progress position={position} duration={session!.durationMs} />}
      </div>
      <div className={s.controls}>
        {variant === "full" && size === "xlarge" && (
          <Btn kind="hover" action="previous" enabled={can("canPrevious")} onControl={onControl} label={messages().media.previous}>
            <PrevGlyph />
          </Btn>
        )}
        <Btn
          kind="soft"
          action="play-pause"
          enabled={can("canPlayPause")}
          onControl={onControl}
          label={playing ? messages().media.pause : messages().media.play}
        >
          <PlayPause />
        </Btn>
        {((variant === "full" && size === "xlarge") || variant === "bar") && (
          <Btn kind={variant === "bar" ? "bare" : "hover"} action="next" enabled={can("canNext")} onControl={onControl} label={messages().media.next}>
            <NextGlyph />
          </Btn>
        )}
      </div>
    </div>
  );
});
