/**
 * Generic device glyphs (no brand marks): a bulb, a plug, a switch, a sensor.
 * They take the text colour, so a tile can tint them when the device is on.
 */
import type { DeviceKind } from "./api";

type P = { size?: number };

export const Bulb = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M9 18h6M10 21h4" />
    <path d="M12 3a6 6 0 0 0-3.6 10.8c.7.6 1.1 1.4 1.1 2.2v.5h5v-.5c0-.8.4-1.6 1.1-2.2A6 6 0 0 0 12 3z" />
  </svg>
);

export const Plug = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M9 3v4M15 3v4" />
    <path d="M6.5 7h11v3.5a5.5 5.5 0 0 1-11 0z" />
    <path d="M12 16v5" />
  </svg>
);

export const Switch = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" aria-hidden>
    <rect x="2.5" y="7" width="19" height="10" rx="5" />
    <circle cx="16.5" cy="12" r="2.6" fill="currentColor" stroke="none" />
  </svg>
);

/** A reading (temperature, humidity, power...): a small gauge. */
export const Sensor = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M4.5 17a8 8 0 1 1 15 0" />
    <path d="M12 13l3.5-4" />
    <circle cx="12" cy="13.5" r="1.3" fill="currentColor" stroke="none" />
  </svg>
);

/** An open/closed or detected/clear sensor: a dot in a ring. */
export const Contact = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" aria-hidden>
    <circle cx="12" cy="12" r="8" />
    <circle cx="12" cy="12" r="3" fill="currentColor" stroke="none" />
  </svg>
);

/** A house, for the setup tile and the panel title. */
export const House = ({ size = 18 }: P) => (
  <svg viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="M3.5 11 12 4l8.5 7" />
    <path d="M5.5 9.5V20h13V9.5" />
    <path d="M10 20v-5h4v5" />
  </svg>
);

export function DeviceIcon({ kind, size }: { kind: DeviceKind; size?: number }) {
  switch (kind) {
    case "light":
      return <Bulb size={size} />;
    case "plug":
      return <Plug size={size} />;
    case "switch":
      return <Switch size={size} />;
    case "sensor":
      return <Sensor size={size} />;
    case "binary":
      return <Contact size={size} />;
  }
}

/** Warm for a light that is on, the accent for anything else that is on. */
export const onColor = (kind: DeviceKind) => (kind === "light" ? "var(--sys-yellow, #ffcc00)" : "var(--c-accent)");

/** The glyph on that colour: white reads poorly on yellow. */
export const onInk = (kind: DeviceKind) => (kind === "light" ? "rgba(0, 0, 0, 0.78)" : "#fff");
