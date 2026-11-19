import type { CategoryId } from "../../widgets/types";

/** Colourful sidebar glyphs, one per category (gradient fill, like the reference). */
const PATHS: Record<CategoryId | "all", { d: string; from: string; to: string }> = {
  all: {
    d: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    from: "#6cb6ff",
    to: "#1f6fe5",
  },
  clocks: {
    d: "M12 3a9 9 0 1 1 0 18 9 9 0 0 1 0-18Zm-.9 4.2v5.6l4.2 2.5.9-1.5-3.3-2V7.2z",
    from: "#c7c7cc",
    to: "#7d7d85",
  },
  productivity: {
    d: "M5 4h11l3 3v13H5zM8.2 12.6l2.4 2.4 5-5-1.4-1.4-3.6 3.6-1-1z",
    from: "#7fb8ff",
    to: "#2d6fe0",
  },
  system: {
    d: "M12 7.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9ZM11 2h2v3h-2zM11 19h2v3h-2zM2 11h3v2H2zM19 11h3v2h-3z",
    from: "#a6a3ff",
    to: "#4d48d6",
  },
  "apps-files": {
    d: "M3 6.5A1.5 1.5 0 0 1 4.5 5H10l2 2h7.5A1.5 1.5 0 0 1 21 8.5V18a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18z",
    from: "#79b6ff",
    to: "#2068e0",
  },
  "media-audio": {
    d: "M12 3a8 8 0 0 0-8 8v6a2 2 0 0 0 2 2h2v-7H6v-1a6 6 0 0 1 12 0v1h-2v7h2a2 2 0 0 0 2-2v-6a8 8 0 0 0-8-8Z",
    from: "#8fd8ff",
    to: "#2a9fe0",
  },
  ai: {
    d: "M12 2.5l1.9 6.1 6.1 1.9-6.1 1.9L12 18.5l-1.9-6.1L4 10.5l6.1-1.9zM18.5 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z",
    from: "#9ee2ff",
    to: "#3b8cf0",
  },
  analytics: {
    d: "M3 15a9 9 0 0 1 18 0v2H3zm8.2-1.4 4.6-5.2-1.2-1-4.9 5z",
    from: "#7fb0ff",
    to: "#2f5fd9",
  },
  social: {
    d: "M12 3.5a4 4 0 1 1 0 8 4 4 0 0 1 0-8ZM4 19.5c0-3.6 3.6-6 8-6s8 2.4 8 6v1H4z",
    from: "#ffc36b",
    to: "#ff8a1f",
  },
  stocks: {
    d: "M3 5h18v14H3zm3 10.5 4-4.5 3 2.5 5-6-1.2-1-4 4.8-3-2.5-5 5.6z",
    from: "#78e08f",
    to: "#22a447",
  },
  finance: {
    d: "M3 7a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zm0 2v2.5h18V9z",
    from: "#82d2e3",
    to: "#2c94b0",
  },
  weather: {
    d: "M12 4a5 5 0 0 1 4.9 4A4.5 4.5 0 0 1 17 17H7a4 4 0 0 1-.6-8A5 5 0 0 1 12 4Z",
    from: "#dfe7f2",
    to: "#9fb2cc",
  },
  "online-mail": {
    d: "M3 6.5A1.5 1.5 0 0 1 4.5 5h15A1.5 1.5 0 0 1 21 6.5v11a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5zm2 .8 7 5.2 7-5.2",
    from: "#7fb3ff",
    to: "#2a62d6",
  },
};

export function CategoryGlyph({ id, size = 22 }: { id: CategoryId | "all"; size?: number }) {
  const p = PATHS[id];
  const gid = `cg-${id}`;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden style={{ flex: "none" }}>
      <defs>
        <linearGradient id={gid} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={p.from} />
          <stop offset="1" stopColor={p.to} />
        </linearGradient>
      </defs>
      <path d={p.d} fill={`url(#${gid})`} fillRule="evenodd" />
    </svg>
  );
}
