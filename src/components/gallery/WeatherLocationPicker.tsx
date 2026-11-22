import { AnimatePresence, motion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { searchCities, type WeatherLocation } from "../../data/weather";
import { geo, isTauri } from "../../lib/tauri";
import { useLayout } from "../../store/layout";
import { motion as m } from "../../styles/tokens";
import s from "./Gallery.module.css";
import { getLocale, messages } from "../../i18n";

/** Location chip in the Weather section: city search or Windows location. */
export function WeatherLocationPicker() {
  const location = useLayout((l) => l.settings.weatherLocation);
  const setSettings = useLayout((l) => l.setSettings);
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<WeatherLocation[]>([]);
  /** Query the current results were found for (Enter must not pick a stale one). */
  const [resultsFor, setResultsFor] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) setTimeout(() => input.current?.focus(), 50);
  }, [open]);

  useEffect(() => {
    if (query.trim().length < 2) {
      setResults([]);
      setError(null);
      return;
    }
    let alive = true;
    const t = setTimeout(() => {
      searchCities(query, getLocale())
        .then((r) => alive && (setResults(r), setResultsFor(query), setError(r.length ? null : messages().gallery.noCity)))
        .catch(() => alive && setError(messages().gallery.searchOffline));
    }, 250);
    return () => {
      alive = false;
      clearTimeout(t);
    };
  }, [query]);

  const choose = (loc: WeatherLocation) => {
    setSettings({ weatherLocation: { name: loc.name, lat: loc.lat, lon: loc.lon, region: loc.region } });
    setOpen(false);
    setQuery("");
    setResults([]);
  };

  const useMine = async () => {
    setBusy(true);
    setError(null);
    try {
      const p = await geo.locate();
      choose({ name: messages().gallery.myLocation, lat: p.lat, lon: p.lon });
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <span className={s.locWrap}>
      <button className={s.locChip} onClick={() => setOpen((o) => !o)}>
        <svg viewBox="0 0 12 12" width="9" height="9" fill="currentColor" aria-hidden>
          <path d="M11 1 1 5.2l4.3 1.5L6.8 11Z" />
        </svg>
        {location ? location.name : messages().gallery.setLocation}
      </button>
      <AnimatePresence>
        {open && (
          <motion.div
            className={s.locPop}
            initial={{ opacity: 0, y: -6, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -4, scale: 0.98, transition: { duration: 0.12 } }}
            transition={m.spring}
          >
            <input
              ref={input}
              className={s.locInput}
              value={query}
              placeholder={messages().gallery.searchCity}
              spellCheck={false}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") {
                  e.stopPropagation();
                  setOpen(false);
                }
                if (e.key === "Enter" && results[0] && resultsFor === query) choose(results[0]);
              }}
            />
            {results.map((r) => (
              <button key={`${r.lat},${r.lon}`} className={s.locItem} onClick={() => choose(r)}>
                <b>{r.name}</b>
                {r.region && <span>{r.region}</span>}
              </button>
            ))}
            {error && <p className={s.locError}>{error}</p>}
            {isTauri && (
              <button className={s.locMine} onClick={useMine} disabled={busy}>
                {busy ? messages().gallery.locating : messages().gallery.useMyLocation}
              </button>
            )}
            <p className={s.locNote}>{messages().gallery.weatherNote}</p>
          </motion.div>
        )}
      </AnimatePresence>
    </span>
  );
}
