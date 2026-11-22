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
import { useMessages } from "../../i18n";


const STYLES: [DockStyle, DockStyle][] = [
  ["white", "white"],
  ["black", "black"],
  ["clear", "clear"],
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
  const t = useMessages().welcome;
  const styleNames = useMessages().settings.styles;

  return (
    <motion.div
      ref={ref}
      className={s.welcome}
      role="dialog"
      aria-label={t.title}
      data-shape-radius={radii.panel}
      data-shape-bbox=""
      style={top ? { top: offset } : { bottom: offset }}
      initial={{ opacity: 0, y: top ? -10 : 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={m.springGentle}
    >
      <GlassLayer radius={radii.panel} />
      <h1>{t.title}</h1>
      <p className={s.lead}>{t.lead}</p>

      <section className={s.step}>
        <span className={s.num}>1</span>
        <div>
          <h2>{t.look}</h2>
          <div className={s.styles} role="radiogroup" aria-label={t.dockStyle}>
            {STYLES.map(([id, name]) => (
              <button key={id} role="radio" aria-checked={style === id} className={`${s.style} ${style === id ? s.on : ""}`} onClick={() => setSettings({ dockStyle: id, material: id === "clear" ? "liquid" : "solid" })}>
                <span className={`${s.swatch} ${s[id]}`} />
                {styleNames[name]}
              </button>
            ))}
          </div>
        </div>
      </section>

      <section className={s.step}>
        <span className={s.num}>2</span>
        <div>
          <h2>{t.weather} {hasCity && <span className={s.check}>✓</span>}</h2>
          <p className={s.hint}>{t.weatherHint}</p>
          <WeatherLocationPicker />
        </div>
      </section>

      <section className={s.step}>
        <span className={s.num}>3</span>
        <div>
          <h2>{t.widgets}</h2>
          <p className={s.hint}>{t.widgetsHint}</p>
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
          {t.addWidgets}
        </button>
        <button className={s.primary} onClick={done} autoFocus>
          {t.start}
        </button>
      </footer>
    </motion.div>
  );
}
