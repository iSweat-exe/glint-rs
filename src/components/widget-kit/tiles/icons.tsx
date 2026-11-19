/**
 * Outline glyphs in the spirit of SF Symbols (1.8 stroke, round joins), drawn
 * on a 24-unit grid. `currentColor` everywhere, sized by the caller.
 */
import type { ReactNode } from "react";

const Svg = ({ size = 20, fill = false, children }: { size?: number; fill?: boolean; children: ReactNode }) => (
  <svg
    viewBox="0 0 24 24"
    width={size}
    height={size}
    fill={fill ? "currentColor" : "none"}
    stroke={fill ? "none" : "currentColor"}
    strokeWidth={1.8}
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden
  >
    {children}
  </svg>
);

type P = { size?: number };

export const Bell = ({ size }: P) => (
  <Svg size={size}>
    <path d="M6.2 16.5V11a5.8 5.8 0 0 1 11.6 0v5.5l1.5 1.6H4.7z" />
    <path d="M10 20.3a2.2 2.2 0 0 0 4 0" />
  </Svg>
);
export const Monitor = ({ size }: P) => (
  <Svg size={size}>
    <rect x="3.5" y="4.5" width="17" height="11.5" rx="2.2" />
    <path d="M3.5 12.6h17M12 16v3.5M8.5 19.5h7" />
  </Svg>
);
export const Keyboard = ({ size }: P) => (
  <Svg size={size}>
    <rect x="2.8" y="6" width="18.4" height="12" rx="2.4" />
    <path d="M6.5 9.6h.01M9.5 9.6h.01M12.5 9.6h.01M15.5 9.6h.01M17.6 9.6h.01M8 14.4h8" strokeWidth={2.2} />
  </Svg>
);
export const Moon = ({ size, filled }: P & { filled?: boolean }) => (
  <Svg size={size} fill={filled}>
    <path d="M19.6 14.6A8 8 0 0 1 9.4 4.4a8 8 0 1 0 10.2 10.2z" />
  </Svg>
);
export const Sun = ({ size, filled = true }: P & { filled?: boolean }) => (
  <Svg size={size}>
    <circle cx="12" cy="12" r="3.9" fill={filled ? "currentColor" : "none"} />
    <path d="M12 2.6v2.2M12 19.2v2.2M2.6 12h2.2M19.2 12h2.2M5.4 5.4l1.5 1.5M17.1 17.1l1.5 1.5M5.4 18.6l1.5-1.5M17.1 6.9l1.5-1.5" />
  </Svg>
);
export const Trash = ({ size }: P) => (
  <Svg size={size}>
    <path d="M4.5 6.5h15M9.5 6.5V4.8a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v1.7" />
    <path d="M6.3 6.5l.9 12.6a1.8 1.8 0 0 0 1.8 1.7h6a1.8 1.8 0 0 0 1.8-1.7l.9-12.6" />
  </Svg>
);
export const Mic = ({ size, off }: P & { off?: boolean }) => (
  <Svg size={size}>
    <rect x="9" y="3" width="6" height="11.5" rx="3" />
    <path d="M5.8 11.2a6.2 6.2 0 0 0 12.4 0M12 17.4v3.4" />
    {off && <path d="M4 3.5l16 17" />}
  </Svg>
);
export const Headphones = ({ size, off }: P & { off?: boolean }) => (
  <Svg size={size}>
    <path d="M4 17.5v-4.3a8 8 0 0 1 16 0v4.3" />
    <rect x="3.6" y="13.6" width="4.4" height="6.6" rx="1.8" />
    <rect x="16" y="13.6" width="4.4" height="6.6" rx="1.8" />
    {off && <path d="M3.5 3.5l17 17" />}
  </Svg>
);
export const Speaker = ({ size, muted }: P & { muted?: boolean }) => (
  <Svg size={size}>
    <path d="M4 9.4h3.2L12 5.2v13.6l-4.8-4.2H4z" />
    {muted ? <path d="M15.8 9.6l4.6 4.8M20.4 9.6l-4.6 4.8" /> : <path d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.6a7.6 7.6 0 0 1 0 10.8" />}
  </Svg>
);
export const PencilSquare = ({ size }: P) => (
  <Svg size={size}>
    <path d="M12 4.5H6.5a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V12" />
    <path d="M17.6 3.9a1.9 1.9 0 0 1 2.7 2.7L12.6 14.3 9.4 15l.7-3.2z" />
  </Svg>
);
export const Magnifier = ({ size }: P) => (
  <Svg size={size}>
    <circle cx="10.8" cy="10.8" r="6.3" />
    <path d="M15.6 15.6l4.4 4.4" />
  </Svg>
);
export const Windows = ({ size }: P) => (
  <Svg size={size}>
    <rect x="6.5" y="7.5" width="14" height="11.5" rx="2.2" />
    <path d="M3.5 15.5V7a2.5 2.5 0 0 1 2.5-2.5h11.2M6.5 11h14" />
    <path d="M9 9.3h.01M11 9.3h.01" strokeWidth={2} />
  </Svg>
);
export const Crop = ({ size }: P) => (
  <Svg size={size}>
    <path d="M6.5 2.8v13.2a1.5 1.5 0 0 0 1.5 1.5h13.2" />
    <path d="M2.8 6.5h13.2a1.5 1.5 0 0 1 1.5 1.5v13.2" />
  </Svg>
);
export const Screen = ({ size }: P) => (
  <Svg size={size} fill>
    <rect x="3.2" y="5" width="17.6" height="14" rx="2.6" />
  </Svg>
);
export const Flag = ({ size }: P) => (
  <Svg size={size}>
    <path d="M5.5 21V4.5M5.5 4.8c4.5-2.2 7.5 2.2 13 0v8.6c-5.5 2.2-8.5-2.2-13 0" />
  </Svg>
);
export const Bolt = ({ size }: P) => (
  <Svg size={size} fill>
    <path d="M13.4 2.5L5.6 13.3h5.6l-1 8.2 7.8-10.8h-5.6z" />
  </Svg>
);
export const Play = ({ size = 16 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="currentColor" aria-hidden>
    <path d="M8 5.2v13.6a.8.8 0 0 0 1.2.7l10.6-6.8a.8.8 0 0 0 0-1.4L9.2 4.5A.8.8 0 0 0 8 5.2z" />
  </svg>
);
export const Pause = ({ size = 16 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="currentColor" aria-hidden>
    <rect x="6.5" y="5" width="4" height="14" rx="1.2" />
    <rect x="13.5" y="5" width="4" height="14" rx="1.2" />
  </svg>
);
/** GitHub's mark (octocat silhouette). */
export const GitHubMark = ({ size = 20 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="currentColor" aria-hidden>
    <path d="M12 1.8a10.2 10.2 0 0 0-3.2 19.9c.5.1.7-.2.7-.5v-1.8c-2.8.6-3.4-1.2-3.4-1.2-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.6 1 1.6 1 .9 1.6 2.4 1.1 3 .9.1-.7.4-1.1.6-1.4-2.3-.3-4.6-1.1-4.6-5a3.9 3.9 0 0 1 1-2.7c-.1-.3-.4-1.3.1-2.7 0 0 .9-.3 2.8 1a9.6 9.6 0 0 1 5.1 0c1.9-1.3 2.8-1 2.8-1 .6 1.4.2 2.4.1 2.7a3.9 3.9 0 0 1 1 2.7c0 3.9-2.3 4.7-4.6 5 .4.3.7.9.7 1.9v2.8c0 .3.2.6.7.5A10.2 10.2 0 0 0 12 1.8z" />
  </svg>
);
