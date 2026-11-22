/**
 * Generic device glyphs, one per category. Same drawing rules as the
 * widget-kit icons (24-unit grid, 1.8 stroke, round joins) and deliberately
 * plain: no maker's shape or logo, so any brand of mouse reads as "a mouse".
 */
import type { ReactNode } from "react";
import { Headphones, Keyboard, Monitor, Speaker } from "../../components/widget-kit/tiles/icons";
import type { BluetoothKind } from "../../lib/tauri";

const Svg = ({ size, children }: { size: number; children: ReactNode }) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth={1.8} strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    {children}
  </svg>
);

const Mouse = ({ size }: { size: number }) => (
  <Svg size={size}>
    <rect x="6.5" y="3" width="11" height="18" rx="5.5" />
    <path d="M12 3v6.5M12 6.2v1.6" />
  </Svg>
);

const Gamepad = ({ size }: { size: number }) => (
  <Svg size={size}>
    <path d="M7.4 7h9.2a4.4 4.4 0 0 1 4.3 3.6l.8 4.6a2.6 2.6 0 0 1-4.5 2.2L15.4 15.5H8.6l-1.8 1.9a2.6 2.6 0 0 1-4.5-2.2l.8-4.6A4.4 4.4 0 0 1 7.4 7z" />
    <path d="M7.6 9.8v3M6.1 11.3h3M15.6 10.2h.01M17.4 12h.01" />
  </Svg>
);

const Phone = ({ size }: { size: number }) => (
  <Svg size={size}>
    <rect x="6.5" y="2.8" width="11" height="18.4" rx="2.6" />
    <path d="M10.8 18h2.4" />
  </Svg>
);

const Watch = ({ size }: { size: number }) => (
  <Svg size={size}>
    <rect x="6.5" y="6.5" width="11" height="11" rx="3" />
    <path d="M9 6.5l.6-3.5h4.8l.6 3.5M9 17.5l.6 3.5h4.8l.6-3.5" />
  </Svg>
);

/** A device sending waves: anything without a category of its own. */
export const Wireless = ({ size, off }: { size: number; off?: boolean }) => (
  <Svg size={size}>
    <circle cx="12" cy="13.5" r="1.6" fill="currentColor" stroke="none" />
    <path d="M8.6 10.1a4.8 4.8 0 0 0 0 6.8M15.4 10.1a4.8 4.8 0 0 1 0 6.8M5.8 7.3a8.8 8.8 0 0 0 0 12.4M18.2 7.3a8.8 8.8 0 0 1 0 12.4" />
    {off && <path d="M4 4l16 16" />}
  </Svg>
);

export function DeviceGlyph({ kind, size }: { kind: BluetoothKind; size: number }) {
  switch (kind) {
    case "headphones":
      return <Headphones size={size} />;
    case "speaker":
      return <Speaker size={size} />;
    case "keyboard":
      return <Keyboard size={size} />;
    case "computer":
      return <Monitor size={size} />;
    case "mouse":
      return <Mouse size={size} />;
    case "gamepad":
      return <Gamepad size={size} />;
    case "phone":
      return <Phone size={size} />;
    case "watch":
      return <Watch size={size} />;
    default:
      return <Wireless size={size} />;
  }
}
