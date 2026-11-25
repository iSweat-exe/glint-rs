/** Line icons for the clipboard widget and panel, drawn like tiles/icons.tsx. */
import type { ReactNode } from "react";

type P = { size?: number };

const Svg = ({ size = 16, children }: { size?: number; children: ReactNode }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    {children}
  </svg>
);

export const ClipboardIcon = ({ size }: P) => (
  <Svg size={size}>
    <path d="M8.5 5H7a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-1.5" />
    <rect x="8.5" y="3" width="7" height="4" rx="1.2" />
    <path d="M9 12h6M9 16h4" />
  </Svg>
);

export const PinIcon = ({ size, filled }: P & { filled?: boolean }) => (
  <Svg size={size}>
    <path d="M9 4h6l-1 5 3 3v2H7v-2l3-3z" fill={filled ? "currentColor" : "none"} />
    <path d="M12 14v6" />
  </Svg>
);

export const CloseIcon = ({ size }: P) => (
  <Svg size={size}>
    <path d="M7 7l10 10M17 7L7 17" />
  </Svg>
);
