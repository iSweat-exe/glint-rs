import { useCallback, useContext, useEffect, useState } from "react";
import { getState, refreshSource } from "../../../data/store";
import type { MediaSession } from "../../../data/types";
import { useWidgetData, WidgetRuntimeContext } from "../../../data/useWidgetData";
import { isTauri, media } from "../../../lib/tauri";
import { recall, remember } from "../../../lib/lru";
import { SAMPLE_ART } from "./sample";
import { logged } from "../../../lib/log";

export type MediaAction = "play-pause" | "next" | "previous";

/**
 * Covers are fetched once per track (keyed by artKey). Only the last few are
 * kept: each is a data URL of up to several MB, and keeping every track's
 * cover for the session grew the page by hundreds of MB over an afternoon
 * of music.
 */
const covers = new Map<string, Promise<string | null>>();
const COVERS_MAX = 3;

function useArtwork(key: string | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    if (!key) return setUrl(null);
    if (!isTauri) return setUrl(SAMPLE_ART);
    let p = recall(covers, key);
    if (!p) {
      // The command returns the *current* cover: if the track changed while it
      // ran, the result isn't this key's, so don't keep it under this key.
      p = media.artwork().catch(logged("media artwork", null));
      const mine = p;
      remember(covers, key, mine, COVERS_MAX);
      void mine.then(() => {
        const now = (getState("media").data as { session?: { artKey?: string } | null } | undefined)?.session?.artKey;
        if (now !== key && covers.get(key) === mine) covers.delete(key);
      });
    }
    let alive = true;
    void p.then((v) => alive && setUrl(v));
    return () => {
      alive = false;
    };
  }, [key]);
  return url;
}

/** Position extrapolated between Windows updates, ticking only while playing and visible. */
function usePosition(session: MediaSession | null, playing: boolean): number {
  const { active } = useContext(WidgetRuntimeContext);
  const compute = useCallback(() => {
    if (!session) return 0;
    const extra = playing ? Math.max(0, Date.now() - session.updatedAt) : 0;
    return Math.min(session.durationMs || Infinity, session.positionMs + extra);
  }, [session, playing]);
  const [pos, setPos] = useState(compute);
  useEffect(() => {
    setPos(compute());
    if (!playing || !active) return;
    const t = setInterval(() => setPos(compute()), 500);
    return () => clearInterval(t);
  }, [compute, playing, active]);
  return pos;
}

/** Everything a Now Playing widget needs: session, cover, live position, controls. */
export function useNowPlaying() {
  const { data, status } = useWidgetData("media");
  const session = data?.session ?? null;
  const art = useArtwork(session?.artKey);
  const [optimistic, setOptimistic] = useState<boolean | null>(null);
  const playing = optimistic ?? session?.playing ?? false;
  const position = usePosition(session, playing);

  // Windows confirmed (or contradicted) the toggle: drop the optimistic value.
  useEffect(() => setOptimistic(null), [session?.playing, session?.artKey]);

  const control = useCallback(
    async (action: MediaAction) => {
      if (action === "play-pause") setOptimistic(!playing);
      const ok = await media.control(action).catch(() => false);
      // The app ignored the command: show the real state again.
      if (!ok) setOptimistic(null);
      refreshSource("media");
      setTimeout(() => refreshSource("media"), 450);
    },
    [playing],
  );

  return { session, status, art, playing, position, control };
}
