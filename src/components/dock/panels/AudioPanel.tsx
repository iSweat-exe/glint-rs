import { useEffect, useRef, useState, type CSSProperties } from "react";
import { useWidgetData } from "../../../data/useWidgetData";
import { log } from "../../../lib/log";
import { isTauri, mixer, radios, system, type AppVolume } from "../../../lib/tauri";
import { Speaker } from "../../widget-kit/tiles/icons";
import { AppImage } from "../AppIcon";
import s from "./audioPanel.module.css";
import { fmt, messages, useMessages } from "../../../i18n";
import { percent } from "../../../i18n/intl";

/** Peaks move fast: read often while the panel is open (it is cheap). */
const REFRESH = 150;
/** A value the user just set wins over readings for this long (no slider jump-back). */
const HOLD = 1500;

const SAMPLE: AppVolume[] = [
  { key: "spotify.exe", name: "Spotify", path: "", volume: 72, muted: false, peak: 0.55, active: true },
  { key: "chrome.exe", name: "Google Chrome", path: "", volume: 100, muted: false, peak: 0.2, active: true },
  { key: "discord.exe", name: "Discord", path: "", volume: 45, muted: true, peak: 0, active: true },
  { key: "system-sounds", name: "System sounds", path: "", volume: 100, muted: false, peak: 0, active: false },
];

type Held = Record<string, { volume?: number; muted?: boolean; at: number }>;

/** Applies what the user just changed on top of the last reading. */
export function withHeld(rows: AppVolume[], held: Held, now: number): AppVolume[] {
  return rows.map((r) => {
    const h = held[r.key];
    if (!h || now - h.at > HOLD) return r;
    return { ...r, volume: h.volume ?? r.volume, muted: h.muted ?? r.muted };
  });
}

/** The Volume Mixer: the output device, then every app playing sound, each with its own volume and mute. */
export function AudioPanel() {
  const { data } = useWidgetData("controls", { interval: 1000 });
  const out = data?.output ?? null;
  const [apps, setApps] = useState<AppVolume[] | null>(isTauri ? null : SAMPLE);
  const [error, setError] = useState<string | null>(null);
  const [held, setHeld] = useState<Held>({});
  const [master, setMaster] = useState<{ v: number; at: number } | null>(null);
  const reported = useRef(false);

  useEffect(() => {
    if (!isTauri) return;
    let alive = true;
    const read = () =>
      void mixer
        .apps()
        .then((rows) => {
          if (!alive) return;
          setApps(rows);
          setError(null);
          reported.current = false;
        })
        .catch((e) => {
          if (!alive) return;
          setError(String(e));
          if (!reported.current) log.warn("volume mixer", e);
          reported.current = true;
        });
    read();
    const t = setInterval(() => document.visibilityState === "visible" && read(), REFRESH);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, []);

  const change = (key: string, c: { volume?: number; muted?: boolean }) => {
    setHeld((h) => ({ ...h, [key]: { ...h[key], ...c, at: Date.now() } }));
    if (isTauri) void mixer.set(key, c).catch((e) => log.warn(`volume of ${key}`, e));
    else setApps((rows) => rows && rows.map((r) => (r.key === key ? { ...r, ...c } : r)));
  };

  const now = Date.now();
  const rows = apps ? withHeld(apps, held, now) : null;
  const masterValue = master && now - master.at < HOLD ? master.v : out ? out.percent : null;
  const masterMuted = !!out?.muted;
  const t = useMessages().audio;

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <div>
          <h2 className={s.title}>{t.title}</h2>
          <p className={s.sub}>{out?.name ?? (isTauri ? t.noDevice : t.speakers)}</p>
        </div>
        <button className={s.link} onClick={() => void radios.openSettings("ms-settings:apps-volume").catch((e) => log.warn("open volume settings", e))} disabled={!isTauri}>
          {t.settings}
        </button>
      </header>

      <Row
        icon={<Speaker size={15} muted={masterMuted} />}
        name={t.output}
        volume={masterValue ?? 0}
        muted={masterMuted}
        disabled={masterValue === null}
        onVolume={(v) => {
          setMaster({ v, at: Date.now() });
          void system.act("volume", v);
        }}
        onMute={() => void system.act("mute-output")}
        strong
      />

      <div className={s.divider} />

      {rows === null && !error && <p className={s.empty}>{t.looking}</p>}
      {error && !rows?.length && <p className={s.empty}>{/no audio output/i.test(error) ? t.noOutput : t.readFailed}</p>}
      {rows && rows.length === 0 && <p className={s.empty}>{t.silent}</p>}
      {rows && rows.length > 0 && (
        <ul className={s.list} aria-label={t.apps}>
          {rows.map((r) => (
            <li key={r.key}>
              <Row
                icon={r.key === "system-sounds" || !r.path ? <Speaker size={14} /> : <AppImage path={r.path} name={r.name} className={s.appIcon} />}
                iconIsApp={r.key !== "system-sounds" && !!r.path}
                name={r.key === "system-sounds" ? t.systemSounds : r.name}
                volume={r.volume}
                muted={r.muted}
                peak={r.muted ? 0 : r.peak * (r.volume / 100) * ((masterMuted ? 0 : masterValue ?? 100) / 100)}
                quiet={!r.active}
                onVolume={(v) => change(r.key, { volume: v })}
                onMute={() => change(r.key, { muted: !r.muted })}
              />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function Row({
  icon,
  iconIsApp,
  name,
  volume,
  muted,
  peak,
  quiet,
  disabled,
  strong,
  onVolume,
  onMute,
}: {
  icon: React.ReactNode;
  iconIsApp?: boolean;
  name: string;
  volume: number;
  muted: boolean;
  /** What is heard from it right now, 0..1 (after its volume and the output's). */
  peak?: number;
  /** No stream open: dimmed. */
  quiet?: boolean;
  disabled?: boolean;
  strong?: boolean;
  onVolume: (v: number) => void;
  onMute: () => void;
}) {
  const shown = muted ? 0 : volume;
  return (
    <div className={`${s.row} ${quiet ? s.quiet : ""} ${strong ? s.strong : ""}`}>
      <button
        className={`${s.mute} ${iconIsApp ? s.muteApp : ""} ${muted ? s.isMuted : ""}`}
        onClick={onMute}
        disabled={disabled}
        aria-pressed={muted}
        aria-label={fmt(muted ? messages().audio.unmuteApp : messages().audio.muteApp, { name })}
        title={muted ? messages().audio.unmute : messages().audio.mute}
      >
        {icon}
        {muted && iconIsApp && <span className={s.muteBadge} aria-hidden />}
      </button>
      <div className={s.main}>
        <div className={s.label}>
          <span className={s.name}>{name}</span>
          <span className={`${s.value} tnum`}>{disabled ? "—" : muted ? messages().audio.muted : percent(Math.round(volume) / 100)}</span>
        </div>
        <input
          className={s.range}
          type="range"
          min={0}
          max={100}
          step={1}
          value={shown}
          disabled={disabled}
          aria-label={fmt(messages().audio.volumeOf, { name })}
          style={{ "--p": `${shown}%` } as CSSProperties}
          onChange={(e) => onVolume(Number(e.target.value))}
        />
        {peak !== undefined && (
          <span className={s.meter} aria-hidden>
            <span style={{ transform: `scaleX(${Math.min(1, Math.max(0, peak))})` }} />
          </span>
        )}
      </div>
    </div>
  );
}
