/** Sample picture for the gallery: blue ridges fading into morning mist. */
export function Mist() {
  return (
    <svg viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" width="100%" height="100%" aria-hidden style={{ display: "block" }}>
      <defs>
        <linearGradient id="mist-sky" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#dfe9f2" />
          <stop offset="0.55" stopColor="#c2d5e6" />
          <stop offset="1" stopColor="#9fbcd6" />
        </linearGradient>
        <linearGradient id="mist-fog" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#ffffff" stopOpacity="0" />
          <stop offset="0.6" stopColor="#ffffff" stopOpacity="0.75" />
          <stop offset="1" stopColor="#ffffff" stopOpacity="0" />
        </linearGradient>
      </defs>
      <rect width="100" height="100" fill="url(#mist-sky)" />
      <path d="M0 30 C 20 18, 35 12, 55 22 S 85 40, 100 30 V100 H0Z" fill="#7d9fc0" opacity="0.55" />
      <rect y="30" width="100" height="22" fill="url(#mist-fog)" />
      <path d="M0 48 C 18 36, 30 34, 48 44 S 80 56, 100 46 V100 H0Z" fill="#4f7aa5" opacity="0.75" />
      <rect y="50" width="100" height="18" fill="url(#mist-fog)" opacity="0.8" />
      <path d="M0 64 C 22 52, 40 54, 60 64 S 88 72, 100 66 V100 H0Z" fill="#2c557f" />
      <rect y="66" width="100" height="16" fill="url(#mist-fog)" opacity="0.55" />
      <path d="M0 82 C 25 74, 45 78, 65 84 S 90 88, 100 84 V100 H0Z" fill="#183a5c" />
    </svg>
  );
}
