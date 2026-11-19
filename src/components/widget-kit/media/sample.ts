import type { MediaSession } from "../../../data/types";

/** Cover used in previews: dark red tile with white bars, like the reference. */
export const SAMPLE_ART =
  "data:image/svg+xml;utf8," +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#b3364a"/><stop offset="1" stop-color="#5c1626"/></linearGradient></defs><rect width="96" height="96" fill="url(#g)"/><g fill="#fff">${[26, 36, 46, 56, 66]
      .map((x, i) => `<rect x="${x}" y="${[30, 24, 34, 22, 30][i]}" width="5" height="${[36, 48, 28, 52, 36][i]}" rx="2.5"/>`)
      .join("")}<rect x="20" y="26" width="2.5" height="44" rx="1.2"/><rect x="74" y="26" width="2.5" height="44" rx="1.2"/></g></svg>`,
  );

export const SAMPLE_SESSION: MediaSession = {
  title: "Golden Hour Drive",
  artist: "Nova Lane",
  album: "Night Roads",
  app: "Spotify",
  playing: true,
  positionMs: 71_000,
  durationMs: 214_000,
  updatedAt: 0,
  artKey: "sample",
  canPlayPause: true,
  canNext: true,
  canPrevious: true,
  canSeek: true,
};
