import { memo, type MouseEvent, type ReactNode } from "react";
import type { MediaSession } from "../../../data/types";
import type { SizeKey } from "../../../widgets/types";
import type { MediaAction } from "./useNowPlaying";
import s from "./media.module.css";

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
const NoteGlyph = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden>
    <path d="M17.5 3.2 9.6 4.9c-.6.1-1 .6-1 1.2v9.2a3 3 0 1 0 1.8 2.7V9.7l6.6-1.4v5a3 3 0 1 0 1.8 2.7V4.4c0-.8-.7-1.4-1.3-1.2Z" />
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
  kind: "primary" | "soft" | "plain";
  action: MediaAction;
  enabled: boolean;
  onControl?: (a: MediaAction) => void;
  children: ReactNode;
  label: string;
}) {
  const click = (e: MouseEvent) => {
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
      className={`${s.btn} ${s[kind]}`}
      onClick={click}
      onPointerDown={(e) => e.stopPropagation()}
      disabled={!enabled}
      aria-label={label}
    >
      {children}
    </button>
  );
}

function Art({ src, round, playing }: { src: string | null; round?: boolean; playing?: boolean }) {
  return (
    <div className={`${s.art} ${round ? s.round : ""} ${round && playing ? s.spin : ""}`}>
      {src ? <img src={src} alt="" draggable={false} /> : <span className={s.artEmpty}><NoteGlyph /></span>}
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
  const title = session?.title || "Not Playing";
  const subtitle = session ? session.artist || session.app : "Play something to see it here";
  // Looks enabled whenever the app allows it; in previews/edit mode clicks are simply ignored.
  const can = (k: "canPlayPause" | "canNext" | "canPrevious") => !!session?.[k];
  const PlayPause = playing ? PauseGlyph : PlayGlyph;

  if (variant === "mini") {
    const pct = session && session.durationMs > 0 ? position / session.durationMs : 0;
    const r = 27;
    const c = 2 * Math.PI * r;
    return (
      <div
        className={`surface ${s.root} ${s.mini} ${s[size]}`}
        title={session ? `${session.title} — ${session.artist}` : "Not Playing"}
        onClick={(e) => {
          if (size === "small" && can("canPlayPause")) {
            e.stopPropagation();
            onControl?.("play-pause");
          }
        }}
      >
        <div className={s.ringBox}>
          <svg className={s.ring} viewBox="0 0 60 60" aria-hidden>
            <circle cx="30" cy="30" r={r} className={s.ringTrack} />
            <circle cx="30" cy="30" r={r} className={s.ringFill} strokeDasharray={c} strokeDashoffset={c * (1 - pct)} />
          </svg>
          <Art src={art} round playing={playing} />
          {size === "small" && session && !playing && (
            <span className={s.pausedBadge}>
              <PlayGlyph />
            </span>
          )}
        </div>
        {size === "medium" && (
          <div className={s.miniControls}>
            <Btn kind="soft" action="play-pause" enabled={can("canPlayPause")} onControl={onControl} label={playing ? "Pause" : "Play"}>
              <PlayPause />
            </Btn>
            <Btn kind="plain" action="next" enabled={can("canNext")} onControl={onControl} label="Next">
              <NextGlyph />
            </Btn>
          </div>
        )}
      </div>
    );
  }

  const showProgress = (variant === "full" || variant === "bar") && !!session && session.durationMs > 0;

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
          <Btn kind="plain" action="previous" enabled={can("canPrevious")} onControl={onControl} label="Previous">
            <PrevGlyph />
          </Btn>
        )}
        <Btn
          kind={variant === "full" ? "primary" : "soft"}
          action="play-pause"
          enabled={can("canPlayPause")}
          onControl={onControl}
          label={playing ? "Pause" : "Play"}
        >
          <PlayPause />
        </Btn>
        {((variant === "full" && size === "xlarge") || variant === "bar") && (
          <Btn kind="plain" action="next" enabled={can("canNext")} onControl={onControl} label="Next">
            <NextGlyph />
          </Btn>
        )}
      </div>
    </div>
  );
});
