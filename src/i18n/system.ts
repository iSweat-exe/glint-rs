/**
 * Which language the app shows: the one picked in Settings, or Windows'
 * display language. WebView2 already reports Windows' languages to
 * `navigator.languages`, which gives a right first paint; the Rust side then
 * confirms with the user's preferred UI languages (they can differ when
 * WebView2 was given its own), and learns the choice for its own messages.
 */
import { invoke, isTauri } from "../lib/tauri";
import { browserLocale, isLocale, setLocale, type Locale } from "./index";

export type LanguagePref = "system" | Locale;

let systemLocale: Locale = browserLocale();

export const getSystemLocale = (): Locale => systemLocale;

export async function applyLanguage(pref: LanguagePref): Promise<void> {
  if (pref === "system") {
    setLocale(systemLocale);
    if (isTauri) {
      const fromWindows = await invoke<string>("i18n_system_locale").catch(() => null);
      if (isLocale(fromWindows)) systemLocale = fromWindows;
      setLocale(systemLocale);
    }
  } else setLocale(pref);
  if (isTauri) await invoke("i18n_set_locale", { locale: pref === "system" ? systemLocale : pref }).catch(() => {});
}
