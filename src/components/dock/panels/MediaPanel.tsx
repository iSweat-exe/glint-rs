import { motion } from "motion/react";
import type { PointerEvent, ReactNode } from "react";
import { useWidgetData } from "../../../data/useWidgetData";
import { media } from "../../../lib/tauri";
import { useLayout } from "../../../store/layout";
import { motion as m } from "../../../styles/tokens";
import { useNowPlaying } from "../../widget-kit/media/useNowPlaying";
import s from "./panels.module.css";

/** Stable fallback: a fresh [] in a store selector re-renders forever. */
const NO_SOURCES: string[] = [];

const time = (ms: number) => {
  const t = Math.max(0, Math.round(ms / 1000));
  const h = Math.floor(t / 3600);
  const mm = Math.floor((t % 3600) / 60);
  const ss = String(t % 60).padStart(2, "0");
  return h ? `${h}:${String(mm).padStart(2, "0")}:${ss}` : `${mm}:${ss}`;
};

/**
 * Now Playing in full: large cover, the whole title, a seek bar and the
 * controls; below, every app playing media, and the choice to follow only
 * some of them.
 */
export function MediaPanel() {
  const { session, art, playing, position, control } = useNowPlaying();
  const { data } = useWidgetData("media");
  const sources = useLayout((l) => l.settings.mediaSources ?? NO_SOURCES);
  const setSettings = useLayout((l) => l.setSettings);

  const players = data?.players ?? [];
  // Locked apps that aren't open right now still show, so they can be removed.
  const all = [...players, ...sources.filter((k) => !players.some((p) => p.key === k)).map((key) => ({ key, app: key.charAt(0).toUpperCase() + key.slice(1), title: "", artist: "", playing: false }))];
  const toggle = (key: string) => setSettings({ mediaSources: sources.includes(key) ? sources.filter((k) => k !== key) : [...sources, key] });

  const duration = session?.durationMs ?? 0;
  const pct = duration ? Math.min(100, (position / duration) * 100) : 0;
  const seek = (e: PointerEvent<HTMLDivElement>) => {
    if (!session?.canSeek || !duration) return;
    const r = e.currentTarget.getBoundingClientRect();
    const at = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * duration;
    void media.control("seek", Math.round(at));
  };

  return (
    <div className={`${s.panel} ${s.media}`}>
      {session ? (
        <div className={s.player}>
          <div className={s.cover}>{art ? <img src={art} alt="" draggable={false} /> : <span className={s.coverEmpty}>♪</span>}</div>
          <div className={s.track}>
            <span className={s.pill}>
              {playing && <i className={s.liveDot} />}
              {session.app || "Media"}
            </span>
            <h2 className={s.trackTitle} title={session.title}>
              {session.title || "Unknown title"}
            </h2>
            <span className={s.trackArtist}>{session.artist || "Unknown artist"}</span>
            {session.album && <span className={s.trackAlbum}>{session.album}</span>}

            <div
              className={`${s.seek} ${session.canSeek ? s.seekable : ""}`}
              role={session.canSeek ? "slider" : undefined}
              aria-label="Position"
              aria-valuemin={0}
              aria-valuemax={Math.round(duration / 1000)}
              aria-valuenow={Math.round(position / 1000)}
              onPointerDown={seek}
            >
              <span style={{ width: `${pct}%` }} />
            </div>
            <div className={`${s.seekTimes} tnum`}>
              <span>{time(position)}</span>
              <span>{duration ? `-${time(duration - position)}` : "—"}</span>
            </div>

            <div className={s.transport}>
              <TransportButton label="Previous" disabled={!session.canPrevious} onClick={() => control("previous")}>
                <path d="M6 5h2v14H6zM20 5v14L9.5 12z" />
              </TransportButton>
              <TransportButton big label={playing ? "Pause" : "Play"} disabled={!session.canPlayPause} onClick={() => control("play-pause")}>
                {playing ? <path d="M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" /> : <path d="M7 4.5v15l12.5-7.5z" />}
              </TransportButton>
              <TransportButton label="Next" disabled={!session.canNext} onClick={() => control("next")}>
                <path d="M16 5h2v14h-2zM4 5v14l10.5-7z" />
              </TransportButton>
            </div>
          </div>
        </div>
      ) : (
        <div className={s.nothing}>
          <span className={s.coverEmpty}>♪</span>
          <div>
            <strong>Nothing playing</strong>
            <p>{sources.length ? "None of the apps Now Playing follows is playing." : "Play something in Spotify, a browser or any media app."}</p>
          </div>
        </div>
      )}

      <section className={s.sources}>
        <div className={s.sectionHead}>
          <span>Follow</span>
          <span className={s.muted}>{sources.length ? `Only ${sources.length === 1 ? "this app" : `these ${sources.length} apps`}` : "Any app (Windows picks)"}</span>
          {sources.length > 0 && (
            <button className={s.textButton} onClick={() => setSettings({ mediaSources: [] })}>
              Any App
            </button>
          )}
        </div>
        {all.length === 0 ? (
          <p className={s.muted}>No app is playing media right now. Apps show up here once they do.</p>
        ) : (
          <ul className={s.playerList}>
            {all.map((p) => {
              const on = sources.includes(p.key);
              const current = session && session.app.toLowerCase() === p.key;
              return (
                <li key={p.key}>
                  <button className={`${s.playerRow} ${on ? s.playerOn : ""}`} onClick={() => toggle(p.key)} aria-pressed={on} title={on ? `Stop following ${p.app} only` : `Follow ${p.app}`}>
                    <span className={s.check} aria-hidden>
                      {on && (
                        <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" strokeWidth="3.2" strokeLinecap="round" strokeLinejoin="round">
                          <path d="M5 12.5l4.5 4.5L19 7.5" />
                        </svg>
                      )}
                    </span>
                    <span className={s.playerText}>
                      <strong>
                        {p.app}
                        {current && <em> · shown</em>}
                      </strong>
                      <span>{p.title ? `${p.title}${p.artist ? ` – ${p.artist}` : ""}` : players.some((x) => x.key === p.key) ? "Idle" : "Not open"}</span>
                    </span>
                    {p.playing && <i className={s.liveDot} />}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </div>
  );
}

function TransportButton({ label, disabled, big, onClick, children }: { label: string; disabled?: boolean; big?: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <motion.button className={`${s.transportButton} ${big ? s.transportBig : ""}`} aria-label={label} title={label} disabled={disabled} whileTap={disabled ? undefined : { scale: 0.88 }} transition={m.spring} onClick={onClick}>
      <svg viewBox="0 0 24 24" width={big ? 26 : 20} height={big ? 26 : 20} fill="currentColor" aria-hidden>
        {children}
      </svg>
    </motion.button>
  );
}
