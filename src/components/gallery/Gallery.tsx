import { motion } from "motion/react";
import { forwardRef, useCallback, useDeferredValue, useEffect, useMemo, useRef } from "react";
import { useLayout, widgetCount } from "../../store/layout";
import { useUi } from "../../store/ui";
import { useBarMetrics } from "../../lib/useBarMetrics";
import { dock, motion as m, radii } from "../../styles/tokens";
import { AppsPanel } from "./AppsPanel";
import { CATEGORIES, categoryName } from "../../widgets/categories";
import { allWidgets } from "../../widgets/registry";
import { groupWidgets } from "../../widgets/search";
import { CategoryGlyph } from "./CategoryGlyph";
import { WeatherLocationPicker } from "./WeatherLocationPicker";
import { WidgetCard } from "./WidgetCard";
import s from "./Gallery.module.css";
import { fmt, messages } from "../../i18n";
import { useDialogFocus } from "../../lib/a11y";

export const Gallery = forwardRef<HTMLDivElement>(function Gallery(_, ref) {
  const category = useUi((u) => u.category);
  const query = useUi((u) => u.query);
  const setUi = useUi((u) => u.set);
  const closeGallery = useUi((u) => u.closeGallery);
  const inBar = useLayout((l) => widgetCount(l.items));
  const addWidget = useLayout((l) => l.addWidget);
  const bar = useBarMetrics();
  const deferred = useDeferredValue(query);
  const position = useLayout((l) => l.settings.position ?? "bottom");
  const onDock = category === "dock";
  const groups = useMemo(() => (onDock ? [] : groupWidgets(allWidgets, deferred, category)), [deferred, category, onDock]);
  const searchRef = useRef<HTMLInputElement>(null);
  const scrollRef = useRef<HTMLDivElement>(null);

  // A dialog: focus in on open, back to the dock (the "+" or the item that
  // opened it) on close.
  const el = useRef<HTMLDivElement | null>(null);
  const open = useUi((u) => u.galleryOpen);
  useDialogFocus(el, { open });

  useEffect(() => {
    // Focus search on open, unless the user already focused something else.
    const t = setTimeout(() => {
      const a = document.activeElement;
      if (!a || a === document.body || a === el.current) searchRef.current?.focus();
    }, 120);
    return () => clearTimeout(t);
  }, []);

  useEffect(() => {
    scrollRef.current?.scrollTo({ top: 0 });
  }, [category]);

  const onAdd = useCallback((id: string) => addWidget(id), [addWidget]);
  const t = messages().gallery;
  const title = category === "all" ? t.all : onDock ? t.appsDock : categoryName(category);
  const total = category === "all" || onDock ? allWidgets.length : allWidgets.filter((w) => w.manifest.category === category).length;
  const top = position === "top";
  const offset = bar.bottom + bar.height + 10;

  return (
    <motion.div
      ref={(n) => {
        el.current = n;
        if (typeof ref === "function") ref(n);
        else if (ref) ref.current = n;
      }}
      role="dialog"
      aria-label={messages().gallery.label}
      tabIndex={-1}
      inert={!open}
      className={s.panel}
      data-shape-radius={radii.panel}
      style={{
        ...(top ? { top: offset } : { bottom: offset }),
        transformOrigin: top ? "50% 0%" : "50% 100%",
        width: `min(${dock.galleryWidth}px, calc(100vw - 48px))`,
        height: `min(${dock.galleryHeight}px, calc(100vh - ${bar.bottom + bar.height + 34}px))`,
      }}
      initial={{ opacity: 0, y: top ? -14 : 14, scale: 0.985 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: top ? -10 : 10, scale: 0.985, transition: { duration: m.duration.fast, ease: m.ease } }}
      transition={m.springGentle}
      onContextMenu={(e) => e.preventDefault()}
    >
      <aside className={s.sidebar}>
        <label className={s.search}>
          <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
            <circle cx="10.5" cy="10.5" r="6.5" />
            <path d="m15.5 15.5 4.5 4.5" />
          </svg>
          <input
            ref={searchRef}
            value={query}
            onChange={(e) => setUi({ query: e.target.value })}
            placeholder={onDock ? t.searchApps : t.searchWidgets}
            spellCheck={false}
            onKeyDown={(e) => {
              if (e.key === "Escape" && query) {
                e.stopPropagation();
                setUi({ query: "" });
              }
            }}
          />
        </label>
        <nav className={s.nav} aria-label={messages().gallery.categoriesLabel}>
          <button className={`${s.navItem} ${onDock ? s.navActive : ""}`} aria-current={onDock ? "page" : undefined} onClick={() => setUi({ category: "dock" })}>
            {onDock && <motion.span layoutId="nav-pill" className={s.navPill} transition={m.spring} />}
            <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" aria-hidden style={{ flex: "none" }}>
              <rect x="3.5" y="3.5" width="7" height="7" rx="2" />
              <rect x="13.5" y="3.5" width="7" height="7" rx="2" />
              <rect x="3.5" y="13.5" width="7" height="7" rx="2" />
              <rect x="13.5" y="13.5" width="7" height="7" rx="2" />
            </svg>
            <span>{t.appsDock}</span>
          </button>
          {[{ id: "all" as const, name: t.all }, ...CATEGORIES.map((c) => ({ ...c, name: categoryName(c.id) }))].map((c) => (
            <button
              key={c.id}
              className={`${s.navItem} ${category === c.id ? s.navActive : ""}`}
              aria-current={category === c.id ? "page" : undefined}
              onClick={() => setUi({ category: c.id })}
            >
              {category === c.id && <motion.span layoutId="nav-pill" className={s.navPill} transition={m.spring} />}
              <CategoryGlyph id={c.id} />
              <span>{c.name}</span>
            </button>
          ))}
        </nav>
      </aside>

      <section className={s.content}>
        <header className={s.header}>
          <h1>{title}</h1>
          {!onDock && <span className={`${s.count} tnum`}>{total}</span>}
          <span className={`${s.inBar} tnum`}>{inBar} in bar</span>
          <button className={s.close} onClick={closeGallery} aria-label={messages().gallery.close}>
            <svg viewBox="0 0 24 24" width="14" height="14" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        </header>

        <div ref={scrollRef} className={s.scroll}>
          {onDock && <AppsPanel />}
          {!onDock && groups.length === 0 && <p className={s.emptyState}>{fmt(t.noMatch, { query })}</p>}
          {groups.map((g) => (
            <div key={g.category} className={s.group}>
              <h2 className={s.groupTitle}>
                <CategoryGlyph id={g.category} size={18} />
                {categoryName(g.category)}
                {g.category === "weather" && <WeatherLocationPicker />}
              </h2>
              <div className={s.grid}>
                {g.widgets.map((w) => (
                  <WidgetCard key={w.manifest.id} widget={w} onAdd={onAdd} />
                ))}
              </div>
            </div>
          ))}
        </div>
      </section>
    </motion.div>
  );
});
