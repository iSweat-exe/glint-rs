import { motion } from "motion/react";
import { ProgressBorder } from "../../components/widget-kit/ProgressBorder";
import { motion as m } from "../../styles/tokens";
import s from "./styles.module.css";
import { messages } from "../../i18n";

const fmt = (ms: number) => {
  const t = Math.ceil(ms / 1000);
  const h = Math.floor(t / 3600);
  const mm = Math.floor((t % 3600) / 60);
  const ss = String(t % 60).padStart(2, "0");
  return h ? `${h}:${String(mm).padStart(2, "0")}:${ss}` : `${mm}:${ss}`;
};

interface Props {
  ms: number;
  /** Time left over the full duration, 0..1: the outline burns down with it. */
  progress: number;
  running: boolean;
  onPlay: () => void;
  onReset?: () => void;
  still?: boolean;
}

export function TimerView({ ms, progress, running, onPlay, onReset, still }: Props) {
  const B = still ? motion.span : motion.button;
  return (
    <div className={`surface ${s.root} ${running ? s.running : ""}`}>
      <ProgressBorder progress={progress} />
      <div className={s.text}>
        <span className={s.label}>{messages().widgets.timer}</span>
        <span className={`${s.time} tnum`} onDoubleClick={onReset} title={onReset ? messages().common.doubleClickReset : undefined}>
          {fmt(ms)}
        </span>
      </div>
      <B className={s.play} aria-label={running ? messages().media.pause : messages().widgets.start} title={running ? messages().media.pause : messages().widgets.start} whileTap={{ scale: 0.9 }} transition={m.spring} onClick={onPlay}>
        {running ? (
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden>
            <rect x="6.5" y="5" width="4" height="14" rx="1.2" />
            <rect x="13.5" y="5" width="4" height="14" rx="1.2" />
          </svg>
        ) : (
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden>
            <path d="M8 5.2v13.6a.8.8 0 0 0 1.2.7l10.6-6.8a.8.8 0 0 0 0-1.4L9.2 4.5A.8.8 0 0 0 8 5.2z" />
          </svg>
        )}
      </B>
    </div>
  );
}
