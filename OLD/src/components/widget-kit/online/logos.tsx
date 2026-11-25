/**
 * Brand marks for the account widgets, drawn as simple vector shapes on the
 * brand's colour, at the size the cards use. They identify the service the
 * widget reads; no image files are bundled.
 */
import { GitHubMark } from "../tiles/icons";
import { LogoSquare } from "../tiles/Tiles";

type P = { size?: number };

export const XLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#000" size={size} radius={size / 4}>
    <svg viewBox="0 0 24 24" width={size * 0.5} height={size * 0.5} aria-hidden>
      <path d="M17.8 3h3.1l-6.8 7.8L22 21h-6.2l-4.9-6.4L5.3 21H2.2l7.3-8.3L2 3h6.4l4.4 5.8zm-1.1 16.2h1.7L7.4 4.7H5.6z" fill="#fff" />
    </svg>
  </LogoSquare>
);

export const TikTokLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#000" size={size} radius={size / 4}>
    <svg viewBox="0 0 24 24" width={size * 0.52} height={size * 0.52} aria-hidden>
      <path d="M16.6 2.5c.4 2.3 1.9 3.9 4.2 4.1v3.3a7.3 7.3 0 0 1-4.1-1.3v6.6a5.9 5.9 0 1 1-5.9-5.9c.3 0 .6 0 .9.1v3.4a2.6 2.6 0 1 0 1.8 2.5V2.5z" fill="#fff" />
    </svg>
  </LogoSquare>
);

export const YouTubeLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#ff0000" size={size} radius={size / 4}>
    <svg viewBox="0 0 24 24" width={size * 0.6} height={size * 0.6} aria-hidden>
      <rect x="2" y="5" width="20" height="14" rx="4.2" fill="#fff" />
      <path d="M10 8.8v6.4l5.4-3.2z" fill="#ff0000" />
    </svg>
  </LogoSquare>
);

export const InstagramLogo = ({ size = 44 }: P) => (
  <LogoSquare background="radial-gradient(circle at 30% 107%, #fdf497 0%, #fdf497 5%, #fd5949 45%, #d6249f 60%, #285aeb 90%)" size={size} radius={size / 4}>
    <svg viewBox="0 0 24 24" width={size * 0.58} height={size * 0.58} fill="none" stroke="#fff" strokeWidth={2} aria-hidden>
      <rect x="3.5" y="3.5" width="17" height="17" rx="5" />
      <circle cx="12" cy="12" r="4" />
      <circle cx="17.3" cy="6.7" r="0.9" fill="#fff" stroke="none" />
    </svg>
  </LogoSquare>
);

/** Mail-style envelope on blue (the Gmail widget). */
export const MailLogo = ({ size = 44 }: P) => (
  <LogoSquare background="linear-gradient(180deg, #1ec8ff, #0a6cff)" size={size} radius={size / 4.4}>
    <svg viewBox="0 0 24 24" width={size * 0.66} height={size * 0.66} aria-hidden>
      <rect x="2.5" y="5.5" width="19" height="13" rx="1.6" fill="#fff" />
      <path d="M3 6.4l9 7 9-7" fill="none" stroke="#cfd8e3" strokeWidth="1.2" />
    </svg>
  </LogoSquare>
);

export const GitHubSquare = ({ size = 44 }: P) => (
  <LogoSquare background="#0d1117" size={size} radius={size / 4}>
    <GitHubMark size={size * 0.6} />
  </LogoSquare>
);

/** The mark in a small white disc (top-right of the GitHub card). */
export const GitHubDisc = ({ size = 22 }: P) => (
  <span style={{ width: size, height: size, borderRadius: "50%", background: "#fff", color: "#0d1117", display: "grid", placeItems: "center", boxShadow: "0 0 0 1.5px rgba(255,255,255,0.25)" }}>
    <GitHubMark size={size * 0.8} />
  </span>
);

export const PlausibleLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#5850ec" size={size} radius={size / 4.4}>
    <svg viewBox="0 0 24 24" width={size * 0.56} height={size * 0.56} aria-hidden>
      <path d="M8 4h5.2a5.6 5.6 0 0 1 0 11.2H11v3.6a2 2 0 0 1-2 2H6.5V5.5C6.5 4.7 7.2 4 8 4z" fill="#fff" />
      <path d="M11 15.2V9.6h2.2a2.8 2.8 0 1 1 0 5.6z" fill="#5850ec" opacity="0.35" />
    </svg>
  </LogoSquare>
);

/** PostHog's mark: three slanted bars in its blue, yellow and red. */
export const PostHogLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#eeefe9" size={size} radius={size / 4.4}>
    <svg viewBox="0 0 24 24" width={size * 0.66} height={size * 0.66} aria-hidden>
      <path d="M3 16.5 7.5 21H3z" fill="#1d4aff" />
      <path d="M3 10.5 13.5 21H9z" fill="#f9bd2b" />
      <path d="M3 4.5 19.5 21H15z" fill="#f54e00" />
      <path d="M13 13.5 20.5 21H21v-3.5L13 9.5z" fill="#151515" />
    </svg>
  </LogoSquare>
);

export const DubLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#000" size={size} radius={size / 4.4}>
    <svg viewBox="0 0 24 24" width={size * 0.66} height={size * 0.66} aria-hidden>
      <circle cx="11" cy="13" r="7.5" fill="#fff" />
      <circle cx="11" cy="13" r="3.4" fill="#000" />
      <rect x="15" y="3" width="3.6" height="13" rx="1.8" fill="#fff" />
    </svg>
  </LogoSquare>
);

/** Rising bars and a magnifier on white (Search Console). */
export const SearchConsoleLogo = ({ size = 44 }: P) => (
  <LogoSquare background="#fff" size={size} radius={size / 4.4}>
    <svg viewBox="0 0 24 24" width={size * 0.7} height={size * 0.7} aria-hidden>
      <rect x="10.5" y="8" width="3.4" height="9" rx="1.7" fill="#ea4335" />
      <rect x="14.6" y="4" width="3.4" height="13" rx="1.7" fill="#4285f4" />
      <rect x="12.5" y="10" width="3.4" height="7" rx="1.7" fill="#34a853" opacity="0.85" />
      <circle cx="7.6" cy="15.4" r="3.2" fill="none" stroke="#fbbc04" strokeWidth="2" />
      <path d="M5.4 17.6l-2.4 2.4" stroke="#fbbc04" strokeWidth="2.2" strokeLinecap="round" />
    </svg>
  </LogoSquare>
);

/** Small bar-chart glyph in a disc (DataFast). */
export const BarsDisc = ({ size = 20 }: P) => (
  <span style={{ width: size, height: size, borderRadius: "50%", background: "var(--c-fill)", display: "grid", placeItems: "center" }}>
    <svg viewBox="0 0 24 24" width={size * 0.6} height={size * 0.6} aria-hidden>
      <rect x="5" y="11" width="3" height="8" rx="1.2" fill="#ff7a3d" />
      <rect x="10.5" y="6" width="3" height="13" rx="1.2" fill="#ff7a3d" />
      <rect x="16" y="9" width="3" height="10" rx="1.2" fill="#ff7a3d" />
    </svg>
  </span>
);
