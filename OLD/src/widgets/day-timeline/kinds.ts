/** Kinds of app, in stacking order (bottom first), with their colour. */
export const KINDS = [
  { id: "browse", color: "#0a84ff", match: ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen", "iexplore"] },
  { id: "build", color: "#30d158", match: ["code", "cursor", "windsurf", "windowsterminal", "wt", "powershell", "pwsh", "cmd", "devenv", "idea64", "rider64", "pycharm64", "webstorm64", "studio64", "sublime_text", "notepad++", "git-bash", "mintty", "claude", "zed"] },
  { id: "talk", color: "#ff9f0a", match: ["discord", "slack", "teams", "ms-teams", "telegram", "whatsapp", "signal", "zoom", "outlook", "olk", "thunderbird", "skype"] },
  { id: "write", color: "#ffd60a", match: ["winword", "excel", "powerpnt", "onenote", "notion", "obsidian", "acrobat", "acrord32", "figma", "notepad", "wordpad", "logseq"] },
  { id: "play", color: "#bf5af2", match: ["spotify", "vlc", "music", "netflix", "steam", "steamwebhelper", "epicgameslauncher", "obs64", "mpv", "applemusic"] },
  { id: "other", color: "#8e8e93", match: [] as string[] },
] as const;

export type KindId = (typeof KINDS)[number]["id"];

export function kindOf(exeKey: string): KindId {
  const base = exeKey.toLowerCase().replace(/\.exe$/, "");
  for (const k of KINDS) if ((k.match as readonly string[]).includes(base)) return k.id;
  return "other";
}

export interface HourStack {
  /** Seconds per kind, in KINDS order (missing = 0). */
  kinds: Partial<Record<KindId, number>>;
}

export function stackHours(hourApps: { key: string; seconds: number }[][] | undefined, hours: number[] | undefined): HourStack[] {
  return Array.from({ length: 24 }, (_, h) => {
    const kinds: Partial<Record<KindId, number>> = {};
    const apps = hourApps?.[h] ?? [];
    let known = 0;
    for (const a of apps) {
      const k = kindOf(a.key);
      kinds[k] = (kinds[k] ?? 0) + a.seconds;
      known += a.seconds;
    }
    // Older days only have the hour total: show it as "other".
    const total = hours?.[h] ?? 0;
    if (total > known) kinds.other = (kinds.other ?? 0) + (total - known);
    return { kinds };
  });
}
