import { useEffect, useState, useSyncExternalStore } from "react";
import { DOWNLOAD } from "./data";
import { localeOfPath, SITE_TEXT } from "./i18n";

/**
 * A media query. The page is prerendered as desktop, so during hydration this
 * returns the server's answer (false) and React updates right after, instead
 * of throwing the prerendered HTML away. Above the fold, layout differences
 * are done in CSS (see landing.css), so nothing visible moves.
 */
export function useMedia(query: string): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const mq = window.matchMedia(query);
      mq.addEventListener("change", onChange);
      return () => mq.removeEventListener("change", onChange);
    },
    () => window.matchMedia(query).matches,
    () => false,
  );
}

/** The phone layout (from the PaidMobile mockup) takes over below this width. */
export const useIsMobile = () => useMedia("(max-width: 640px)");
export const useReducedMotion = () => useMedia("(prefers-reduced-motion: reduce)");

/** Ticks every second. */
export function useNow(): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, []);
  return now;
}

interface UADataLike {
  getHighEntropyValues?: (hints: string[]) => Promise<{ platformVersion?: string }>;
}

export interface Platform {
  isWin: boolean;
  isWin10: boolean;
}

/** Windows visitors get the download; everyone else gets "send me the link". */
export function usePlatform(): Platform {
  // Prerendered as Windows (most visitors, and what search engines should show: the
  // download); hydration keeps that, then React switches if the visitor is elsewhere.
  // The hero shows the right variant before that, through html.is-win (index.html).
  const isWin = useSyncExternalStore(
    () => () => {},
    () => /Windows NT/i.test(navigator.userAgent),
    () => true,
  );
  const [isWin10, setWin10] = useState(false);
  useEffect(() => {
    if (!isWin) return;
    const uad = (navigator as Navigator & { userAgentData?: UADataLike }).userAgentData;
    uad?.getHighEntropyValues?.(["platformVersion"])
      .then((v) => {
        const major = parseInt(String(v.platformVersion ?? "0").split(".")[0] ?? "0", 10);
        if (major > 0 && major < 13) setWin10(true);
      })
      .catch(() => {});
  }, [isWin]);
  return { isWin, isWin10 };
}

export function sendLink(): void {
  const t = SITE_TEXT[localeOfPath(location.pathname)].share;
  const text = t.text;
  if (navigator.share) {
    navigator.share({ title: "Glint", text, url: DOWNLOAD }).catch(() => {});
    return;
  }
  window.location.href =
    "mailto:?subject=" + encodeURIComponent(t.subject) + "&body=" + encodeURIComponent(text + "\n" + DOWNLOAD);
}
