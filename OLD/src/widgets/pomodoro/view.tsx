import { motion } from "motion/react";
import { ProgressBorder } from "../../components/widget-kit/ProgressBorder";
import { motion as m } from "../../styles/tokens";
import type { SizeKey } from "../types";
import type { Phase } from "./model";
import s from "./styles.module.css";
import { messages } from "../../i18n";

interface Props {
  size: SizeKey;
  phase: Phase;
  round: number;
  rounds: number;
  ms: number;
  /** Time left over the phase length, 0..1: the outline burns down with it. */
  progress: number;
  running: boolean;
  onPlay: () => void;
  onSkip: () => void;
  /** Gallery preview: rendered without buttons (it sits inside the card's button). */
  still?: boolean;
}

const fmt = (ms: number) => {
  const total = Math.ceil(ms / 1000);
  return `${String(Math.floor(total / 60)).padStart(2, "0")}:${String(total % 60).padStart(2, "0")}`;
};

export function PomodoroView({ size, phase, round, rounds, ms, progress, running, onPlay, onSkip, still }: Props) {
  const B = still ? motion.span : motion.button;
  const focus = phase === "focus";
  const label = focus ? messages().widgets.focus : phase === "long" ? messages().widgets.longBreak : messages().widgets.break;
  return (
    <div className={`surface ${s.root} ${focus ? s.focus : s.rest} ${running ? s.running : ""} ${size === "medium" ? s.compact : ""}`}>
      <ProgressBorder progress={progress} />
      <div className={s.text}>
        <div className={s.label}>
          <span className={s.phase}>{label}</span>
          {focus && (
            <span className={`${s.round} tnum`}>
              {round}/{rounds}
            </span>
          )}
        </div>
        <div className={`${s.time} tnum`}>{fmt(ms)}</div>
      </div>
      <div className={s.buttons}>
        {size !== "medium" && (
          <B className={s.skip} aria-label={messages().widgets.skipPhase} title={messages().widgets.skip} whileTap={{ scale: 0.9 }} transition={m.spring} onClick={onSkip}>
            <svg viewBox="0 0 24 24" width="15" height="15" fill="currentColor" aria-hidden>
              <path d="M6 5.5v13l9-6.5z" />
              <rect x="16.5" y="5.5" width="2.5" height="13" rx="1" />
            </svg>
          </B>
        )}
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
    </div>
  );
}
