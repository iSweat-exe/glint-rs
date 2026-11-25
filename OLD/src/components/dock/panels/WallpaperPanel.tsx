import { useEffect, useState, type ReactNode } from "react";
import { isTauri, radios, system, type BingPicture } from "../../../lib/tauri";
import { kindLabel, useWallpaperEngine } from "../../../widgets/wallpaper-gallery/useWallpaperEngine";
import s from "./panels.module.css";
import { log } from "../../../lib/log";
import { fmt, messages } from "../../../i18n";

/** Sent on `window` when the desktop picture was changed from Glint. */
export const WALLPAPER_CHANGED = "glint:wallpaper-changed";

/** Browser preview: tiles to lay the grid out with. */
const sample = (): BingPicture[] => Array.from({ length: 8 }, (_, idx) => ({
  idx,
  title: messages().wallpaper.samples.split("|")[idx] ?? "",
  copyright: "",
  thumb: "",
  current: idx === 0,
}));
const SAMPLE_TINTS = ["#1d4e5f", "#2f6f8f", "#3b6e4f", "#b8743a", "#4a4f6e", "#c77d9a", "#3d7ea6", "#7a5fa8"];

/**
 * The Wallpaper Gallery's panel: the desktop picture now, and Bing's
 * pictures of the last eight days; a click sets one as the wallpaper.
 */
export function WallpaperPanel() {
  const [list, setList] = useState<BingPicture[] | null>(isTauri ? null : sample);
  const [preview, setPreview] = useState<string | null>(null);
  const [busy, setBusy] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = () => {
    if (!isTauri) return;
    void system.wallpaper().then(setPreview).catch((e) => {
      log.warn("current wallpaper", e);
      setPreview(null);
    });
    void system
      .gallery()
      .then((l) => (setList(l), setError(null)))
      .catch((e) => (setList([]), setError(String(e))));
  };
  useEffect(load, []);

  const apply = (idx: number) => {
    if (!isTauri || busy !== null) return;
    setBusy(idx);
    void system
      .applyWallpaper(idx)
      .then(() => {
        // The Wallpaper Gallery widgets fetch the new picture right away.
        window.dispatchEvent(new Event(WALLPAPER_CHANGED));
        load();
      })
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(null));
  };

  // While Wallpaper Engine runs, it covers the desktop picture: show it instead.
  const { engine, preview: enginePreview, refresh: refreshEngine } = useWallpaperEngine();
  const control = (action: "pause" | "play" | "mute" | "unmute") =>
    void system
      .wallpaperEngineControl(action)
      .then(refreshEngine)
      .catch((e) => log.warn(`wallpaper engine ${action}`, e));

  const current = list?.find((p) => p.current);
  const shown = engine ? enginePreview : preview;
  return (
    <div className={`${s.panel} ${s.wallpaper}`}>
      <section className={s.wallpaperNow}>
        {shown ? <img src={shown} alt="" draggable={false} /> : <span className={s.wallpaperBlank} />}
        {engine ? (
          <>
            <span className={s.wallpaperCaption}>
              <strong>{engine.title}</strong>
              <small>{["Wallpaper Engine", kindLabel(engine.kind)].filter(Boolean).join(" · ")}</small>
            </span>
            <span className={s.wallpaperControls}>
              <EngineButton label={engine.paused ? messages().media.play : messages().media.pause} onClick={() => control(engine.paused ? "play" : "pause")}>
                {engine.paused ? <path d="M7 4.5v15l12.5-7.5z" fill="currentColor" /> : <path d="M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" fill="currentColor" />}
              </EngineButton>
              <EngineButton label={engine.muted ? messages().audio.unmute : messages().audio.mute} onClick={() => control(engine.muted ? "unmute" : "mute")}>
                <path d="M3.5 9h3.5l5-4.5v15L7 15H3.5z" fill="currentColor" />
                {engine.muted ? (
                  <path d="M16 9.5l5 5M21 9.5l-5 5" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
                ) : (
                  <path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
                )}
              </EngineButton>
            </span>
          </>
        ) : (
          <span className={s.wallpaperCaption}>
            <strong>{current?.title || messages().wallpaper.current}</strong>
            {current?.copyright && <small>{current.copyright}</small>}
          </span>
        )}
      </section>

      <div className={s.sectionHead}>
        <span>{messages().wallpaper.ofTheDay}</span>
        <span />
        <button className={s.textButton} onClick={() => void radios.openSettings("ms-settings:personalization-background")}>
          {messages().wallpaper.settings}
        </button>
      </div>

      {list === null ? (
        <p className={s.muted}>{messages().wallpaper.loading}</p>
      ) : list.length === 0 ? (
        <p className={s.muted}>{error ? messages().wallpaper.offline : messages().wallpaper.none}</p>
      ) : (
        <div className={s.wallpaperGrid}>
          {list.map((p) => (
            <button
              key={p.idx}
              className={`${s.wallpaperTile} ${p.current ? s.wallpaperOn : ""}`}
              title={p.copyright || p.title}
              aria-label={fmt(messages().wallpaper.pictureLabel, { day: p.idx === 0 ? messages().common.today : p.idx === 1 ? messages().common.yesterday : fmt(messages().wallpaper.daysAgo, { n: p.idx }), title: p.title || messages().wallpaper.pictureFallback })}
              aria-pressed={!!p.current}
              disabled={busy !== null}
              onClick={() => apply(p.idx)}
            >
              {p.thumb ? <img src={p.thumb} alt="" draggable={false} loading="lazy" /> : <span style={{ background: SAMPLE_TINTS[p.idx] }} />}
              <small>{p.idx === 0 ? messages().common.today : p.idx === 1 ? messages().common.yesterday : fmt(messages().wallpaper.daysAgo, { n: p.idx })}</small>
              {busy === p.idx && <i className={s.wallpaperBusy} aria-label={messages().wallpaper.setting} />}
            </button>
          ))}
        </div>
      )}
      {error && list && list.length > 0 && <p className={s.muted}>{error}</p>}
      {engine && <p className={s.muted}>{messages().wallpaper.engineNote}</p>}
    </div>
  );
}

function EngineButton({ label, onClick, children }: { label: string; onClick: () => void; children: ReactNode }) {
  return (
    <button className={s.wallpaperControl} aria-label={label} title={label} onClick={onClick}>
      <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden>
        {children}
      </svg>
    </button>
  );
}
