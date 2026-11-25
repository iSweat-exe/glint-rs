import type { CSSProperties, ReactNode } from "react";
import { useSite } from "./i18n/react";

const SPARK = "M12 0C12.9 7.6 16.4 11.1 24 12C16.4 12.9 12.9 16.4 12 24C11.1 16.4 7.6 12.9 0 12C7.6 11.1 11.1 7.6 12 0Z";

export function Spark({ size, color = "#FFFFFF" }: { size: number; color?: string }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
      <path d={SPARK} fill={color} />
    </svg>
  );
}

/** The app tile: gradient square with the spark. */
export function AppTile({ size, radius, spark, className = "", label }: { size: number; radius: number; spark: number; className?: string; label?: string }) {
  return (
    <span
      className={"od-tile-ico " + className}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
      style={{ width: size, height: size, borderRadius: radius }}
    >
      <Spark size={spark} />
    </span>
  );
}

/** "glint" wordmark, the i dotted with the spark. */
export function Wordmark() {
  return (
    <span className="od-word" aria-hidden="true">
      gl
      <span className="od-word-i">
        ı
        <svg width="11" height="11" viewBox="0 0 24 24">
          <path d={SPARK} fill="#2A5BDF" />
        </svg>
      </span>
      nt
    </span>
  );
}

export function Ico({ size = 24, children, className = "", style }: { size?: number; children: ReactNode; className?: string; style?: CSSProperties }) {
  return (
    <svg className={"od-ico " + className} width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" style={style}>
      {children}
    </svg>
  );
}

export const DownloadIco = () => (
  <Ico size={18}>
    <path d="M12 4v11" />
    <path d="M7 10.5l5 5 5-5" />
    <path d="M5 20h14" />
  </Ico>
);

export const MailIco = () => (
  <Ico size={18}>
    <path d="M4 6h16v12H4z" />
    <path d="M4 7l8 6 8-6" />
  </Ico>
);

export const PlayIco = ({ size = 44 }: { size?: number }) => (
  <Ico size={size}>
    <circle cx="12" cy="12" r="10" />
    <path d="M10 8.5v7l6-3.5z" />
  </Ico>
);

export const Check = ({ color, size = 22 }: { color: string; size?: number }) => (
  <svg className="od-ico" width={size} height={size} viewBox="0 0 24 24" role="img" aria-label={useSite().t.pricing.included} style={{ color }}>
    <path d="M5 12.5l4.5 4.5L19 7.5" />
  </svg>
);

export const GlassIco = () => (
  <>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M8 9.5a4.5 4.5 0 0 1 4-2.5" />
  </>
);
export const GridIco = () => (
  <>
    <rect x="3.5" y="3.5" width="7" height="7" rx="2" />
    <rect x="13.5" y="3.5" width="7" height="7" rx="2" />
    <rect x="3.5" y="13.5" width="7" height="7" rx="2" />
    <rect x="13.5" y="13.5" width="7" height="7" rx="2" />
  </>
);
export const KeyboardIco = () => (
  <>
    <rect x="2.5" y="6" width="19" height="12" rx="2.5" />
    <path d="M6 10h1M10 10h1M14 10h1M8 14h8" />
  </>
);
export const TagIco = () => (
  <>
    <path d="M3 12V4h8l10 10-8 8z" />
    <circle cx="7.5" cy="8.5" r="1.3" />
  </>
);
