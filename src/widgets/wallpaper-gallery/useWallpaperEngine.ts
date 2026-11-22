import { usePoll } from "../../components/widget-kit/usePoll";
import { isTauri, system, type WallpaperEngine } from "../../lib/tauri";
import { messages } from "../../i18n";

/** "scene" → "Scene" (in the language in use); unknown types keep their name, capitalized. */
export function kindLabel(kind: string): string {
  const names: Record<string, string | undefined> = messages().wallpaper.kinds;
  return names[kind.toLowerCase()] ?? (kind ? kind[0]!.toUpperCase() + kind.slice(1) : "");
}

/**
 * The Wallpaper Engine wallpaper in front of the desktop picture (null when
 * it isn't running), and its preview, fetched again only when it changes.
 */
export function useWallpaperEngine(): { engine: WallpaperEngine | null; preview: string | null; refresh: () => void } {
  const { data, retry } = usePoll(isTauri ? "wallpaper-engine" : null, () => system.wallpaperEngine(), 15_000);
  const engine = data ?? null;
  const { data: preview } = usePoll(engine ? `wallpaper-engine-preview:${engine.id}` : null, () => system.wallpaperEnginePreview(), 10 * 60_000);
  return { engine, preview: preview ?? null, refresh: () => retry?.() };
}
