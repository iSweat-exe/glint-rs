import { Pause, Play, Flag } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import type { SizeKey } from "../types";
import s from "./styles.module.css";
import { fmt as msg, messages } from "../../i18n";

/** 0:00, 12:34, 1:02:03 — tenths only in lap times. */
export function fmt(ms: number, tenths = false): string {
  const t = Math.floor(ms / 1000);
  const h = Math.floor(t / 3600);
  const m = Math.floor((t % 3600) / 60);
  const sec = String(t % 60).padStart(2, "0");
  const base = h ? `${h}:${String(m).padStart(2, "0")}:${sec}` : `${m}:${sec}`;
  return tenths ? `${base}.${Math.floor((ms % 1000) / 100)}` : base;
}

interface Props {
  size: SizeKey;
  ms: number;
  running: boolean;
  /** Cumulative elapsed time at each lap. */
  laps: number[];
  onPlay?: () => void;
  onLap?: () => void;
  onReset?: () => void;
  still?: boolean;
}

export function StopwatchView({ size, ms, running, laps, onPlay, onLap, onReset, still }: Props) {
  const splits = laps.map((at, i) => at - (laps[i - 1] ?? 0));
  const last = splits.length;
  const second = running ? onLap : ms > 0 ? onReset : undefined;
  return (
    <div className={`surface ${s.root} ${running ? s.running : ""}`} title={splits.map((x, i) => `${msg(messages().widgets.lapN, { n: i + 1 })}  ${fmt(x, true)}`).join("\n") || undefined}>
      <div className={s.text}>
        <span className={s.label}>
          {messages().widgets.stopwatch}
          {last > 0 && size !== "xlarge" && <span className={`${s.lap} tnum`}>{msg(messages().widgets.lapN, { n: last })} · {fmt(splits[last - 1]!, true)}</span>}
        </span>
        <span className={`${s.time} tnum`}>{fmt(ms)}</span>
      </div>
      {size === "xlarge" && last > 0 && (
        <ol className={s.laps}>
          {splits
            .map((x, i) => ({ x, i }))
            .slice(-3)
            .reverse()
            .map(({ x, i }) => (
              <li key={i} className="tnum">
                <span>Lap {i + 1}</span>
                <span>{fmt(x, true)}</span>
              </li>
            ))}
        </ol>
      )}
      <div className={s.buttons}>
        {second && (
          <Press still={still} className={s.secondary} label={running ? messages().widgets.lap : messages().common.reset} onClick={second}>
            {running ? (
              <Flag size={16} />
            ) : (
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                <path d="M4.5 12a7.5 7.5 0 1 0 2.2-5.3L4.5 9" />
                <path d="M4.5 4.5V9H9" />
              </svg>
            )}
          </Press>
        )}
        <Press still={still} className={s.play} label={running ? messages().media.pause : messages().widgets.start} onClick={onPlay}>
          {running ? <Pause /> : <Play />}
        </Press>
      </div>
    </div>
  );
}
