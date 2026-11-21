import { useEffect, useState } from "react";
import { isTauri, radios, system, type BingPicture } from "../../../lib/tauri";
import s from "./panels.module.css";
import { log } from "../../../lib/log";

/** Sent on `window` when the desktop picture was changed from Glint. */
export const WALLPAPER_CHANGED = "glint:wallpaper-changed";

/** Browser preview: tiles to lay the grid out with. */
const SAMPLE: BingPicture[] = Array.from({ length: 8 }, (_, idx) => ({
  idx,
  title: ["Northern lights", "Tidal pools", "Alpine lake", "Desert dunes", "Old harbour", "Cherry blossom", "Glacier cave", "Lavender fields"][idx]!,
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
  const [list, setList] = useState<BingPicture[] | null>(isTauri ? null : SAMPLE);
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

  const current = list?.find((p) => p.current);
  return (
    <div className={`${s.panel} ${s.wallpaper}`}>
      <section className={s.wallpaperNow}>
        {preview ? <img src={preview} alt="" draggable={false} /> : <span className={s.wallpaperBlank} />}
        <span className={s.wallpaperCaption}>
          <strong>{current?.title || "Desktop picture"}</strong>
          {current?.copyright && <small>{current.copyright}</small>}
        </span>
      </section>

      <div className={s.sectionHead}>
        <span>Picture of the day</span>
        <span />
        <button className={s.textButton} onClick={() => void radios.openSettings("ms-settings:personalization-background")}>
          Windows Settings…
        </button>
      </div>

      {list === null ? (
        <p className={s.muted}>Loading the last eight days…</p>
      ) : list.length === 0 ? (
        <p className={s.muted}>{error ? "Couldn't reach Bing. Check your connection and try again." : "No pictures right now."}</p>
      ) : (
        <div className={s.wallpaperGrid}>
          {list.map((p) => (
            <button
              key={p.idx}
              className={`${s.wallpaperTile} ${p.current ? s.wallpaperOn : ""}`}
              title={p.copyright || p.title}
              disabled={busy !== null}
              onClick={() => apply(p.idx)}
            >
              {p.thumb ? <img src={p.thumb} alt="" draggable={false} loading="lazy" /> : <span style={{ background: SAMPLE_TINTS[p.idx] }} />}
              <small>{p.idx === 0 ? "Today" : p.idx === 1 ? "Yesterday" : `${p.idx} days ago`}</small>
              {busy === p.idx && <i className={s.wallpaperBusy} aria-label="Setting wallpaper" />}
            </button>
          ))}
        </div>
      )}
      {error && list && list.length > 0 && <p className={s.muted}>{error}</p>}
    </div>
  );
}
