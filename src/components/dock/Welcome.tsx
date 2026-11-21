import { motion } from "motion/react";
import { useEffect, useRef } from "react";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { useLayout } from "../../store/layout";
import { dockStyleOf, type DockStyle } from "../../store/layoutModel";
import { useUi } from "../../store/ui";
import { motion as m, radii } from "../../styles/tokens";
import { WeatherLocationPicker } from "../gallery/WeatherLocationPicker";
import { usePopupLayer } from "../ui/popupLayer";
import { GlassLayer } from "./GlassLayer";
import s from "./Welcome.module.css";


const STYLES: [DockStyle, string][] = [
  ["white", "White"],
  ["black", "Dark"],
  ["clear", "Clear"],
];

/**
 * First launch: three short steps (a look, a city for the weather, then
 * widgets), each optional. Shown once; Settings holds everything later.
 */
export function Welcome() {
  const bar = useBarMetrics();
  const top = useLayout((l) => l.settings.position === "top");
  const style = useLayout((l) => dockStyleOf(l.settings));
  const hasCity = useLayout((l) => !!l.settings.weatherLocation);
  const setSettings = useLayout((l) => l.setSettings);
  const ref = useRef<HTMLDivElement | null>(null);
  const setLayer = usePopupLayer((p) => p.set);

  // Part of the window region while shown (the dock window is clipped).
  useEffect(() => {
    setLayer(ref.current);
    return () => setLayer(null);
  }, [setLayer]);

  const done = () => setSettings({ onboarded: true });
  const offset = bar.bottom + bar.height + 14;

  return (
    <motion.div
      ref={ref}
      className={s.welcome}
      role="dialog"
      aria-label="Welcome to Glint"
      data-shape-radius={radii.panel}
      data-shape-bbox=""
      style={top ? { top: offset } : { bottom: offset }}
      initial={{ opacity: 0, y: top ? -10 : 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={m.springGentle}
    >
      <GlassLayer radius={radii.panel} />
      <h1>Welcome to Glint</h1>
      <p className={s.lead}>A dock for your apps and live widgets. Three quick choices, all of them can change later in Settings.</p>

      <section className={s.step}>
        <span className={s.num}>1</span>
        <div>
          <h2>Choose a look</h2>
          <div className={s.styles} role="radiogroup" aria-label="Dock style">
            {STYLES.map(([id, name]) => (
              <button key={id} role="radio" aria-checked={style === id} className={`${s.style} ${style === id ? s.on : ""}`} onClick={() => setSettings({ dockStyle: id, material: id === "clear" ? "liquid" : "solid" })}>
                <span className={`${s.swatch} ${s[id]}`} />
                {name}
              </button>
            ))}
          </div>
        </div>
      </section>

      <section className={s.step}>
        <span className={s.num}>2</span>
        <div>
          <h2>Weather {hasCity && <span className={s.check}>✓</span>}</h2>
          <p className={s.hint}>Pick your city for the weather and clock widgets.</p>
          <WeatherLocationPicker />
        </div>
      </section>

      <section className={s.step}>
        <span className={s.num}>3</span>
        <div>
          <h2>Add widgets</h2>
          <p className={s.hint}>Clocks, music, system, weather and more. Widgets marked with a key need an account; the rest work right away.</p>
        </div>
      </section>

      <footer className={s.actions}>
        <button
          className={s.secondary}
          onClick={() => {
            done();
            useUi.getState().openGallery();
          }}
        >
          Add Widgets…
        </button>
        <button className={s.primary} onClick={done} autoFocus>
          Get Started
        </button>
      </footer>
    </motion.div>
  );
}
