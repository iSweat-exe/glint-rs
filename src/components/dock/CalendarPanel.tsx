import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import type { WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { motion as m } from "../../styles/tokens";
import { useCalendarEvents, sourceName, type CalEvent, type CalSource, type LocalEvent } from "../../widgets/calendar/data";
import { SourceIcon } from "../../widgets/calendar/view";
import { getWidget } from "../../widgets/registry";
import { resolveSettings } from "../../widgets/types";
import { useNow } from "../widget-kit/useNow";
import s from "./CalendarPanel.module.css";
import { fmt, getLocale, messages } from "../../i18n";
import { capitalize, dateTime, monthName as monthNameOf, time, weekday } from "../../i18n/intl";

/** Monday to Sunday, short, in the language in use (1 Jan 2024 was a Monday). */
const weekdays = () => Array.from({ length: 7 }, (_, i) => weekday(new Date(2024, 0, 1 + i)).toLocaleUpperCase(getLocale()).replace(/\.$/, ""));

/** Legend / dot colour per source, plus all-day events. */
const DOT: Record<CalSource | "allDay", string> = {
  google: "var(--sys-blue)",
  outlook: "var(--sys-teal)",
  icloud: "#5e5ce6",
  ics: "var(--sys-green)",
  local: "var(--sys-orange)",
  allDay: "var(--sys-purple)",
};
const legendName = (k: CalSource | "allDay"): string =>
  k === "local" ? messages().calendar.thisPc : k === "allDay" ? messages().calendar.allDay : { google: "Google", outlook: "Outlook", icloud: "iCloud", ics: "iCal" }[k];

const dayStart = (t: number | Date) => {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
};
const addDays = (t: number, n: number) => {
  const d = new Date(t);
  d.setDate(d.getDate() + n);
  return d.getTime();
};
const overlaps = (e: CalEvent, from: number, to: number) => (e.end > e.start ? e.start < to && e.end > from : e.start >= from && e.start < to);
const clock = (t: number) => time(t);
const dotOf = (e: CalEvent) => (e.allDay ? DOT.allDay : DOT[e.source]);

/** "HH:MM" of the next quarter hour, for the quick-add time pill. */
function nextQuarter(now: Date) {
  const d = new Date(now);
  d.setMinutes(Math.ceil((d.getMinutes() + 1) / 15) * 15, 0, 0);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

const Chevron = ({ dir }: { dir: "left" | "right" }) => (
  <svg viewBox="0 0 16 16" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d={dir === "left" ? "M10 3.5 5.5 8l4.5 4.5" : "M6 3.5 10.5 8 6 12.5"} />
  </svg>
);

/**
 * Month calendar opened above the dock from a calendar widget: the month on
 * the left, the selected day's agenda and a quick-add bar on the right.
 */
export function CalendarPanel({ item }: { item: WidgetItem }) {
  const man = getWidget(item.widgetId)?.manifest;
  const shared = useLayout((l) => l.settings.shared);
  const settings = useMemo(() => (man ? resolveSettings(man, item.settings, shared) : item.settings), [man, item.settings, shared]);
  const { events, local } = useCalendarEvents(settings);
  const now = useNow("minute");
  const today = dayStart(now);
  const reduce = useReducedMotion();

  const [month, setMonth] = useState(() => ({ y: now.getFullYear(), m: now.getMonth() }));
  const [dir, setDir] = useState(0);
  const [selected, setSelected] = useState(today);
  // Midnight passed with "Today" selected: follow the new day.
  const shownToday = useRef(today);
  useEffect(() => {
    if (shownToday.current === today) return;
    setSelected((sel) => (sel === shownToday.current ? today : sel));
    shownToday.current = today;
  }, [today]);
  const [title, setTitle] = useState("");
  const [time, setTime] = useState(() => nextQuarter(now));

  const close = () => useUi.getState().set({ popover: null });
  const go = (delta: number) => {
    setDir(delta);
    setMonth(({ y, m: mo }) => {
      const d = new Date(y, mo + delta, 1);
      return { y: d.getFullYear(), m: d.getMonth() };
    });
  };
  const goToday = () => {
    const target = now.getFullYear() * 12 + now.getMonth();
    setDir(Math.sign(target - (month.y * 12 + month.m)));
    setMonth({ y: now.getFullYear(), m: now.getMonth() });
    setSelected(today);
  };

  // Month grid, Monday first; always six rows tall so the panel never jumps.
  const first = new Date(month.y, month.m, 1);
  const lead = (first.getDay() + 6) % 7;
  const count = new Date(month.y, month.m + 1, 0).getDate();
  const days = useMemo(
    () =>
      Array.from({ length: count }, (_, i) => {
        const start = new Date(month.y, month.m, i + 1).getTime();
        const end = addDays(start, 1);
        return { n: i + 1, start, events: events.filter((e) => overlaps(e, start, end)) };
      }),
    [month.y, month.m, count, events],
  );

  const legend = useMemo(() => {
    const keys: (CalSource | "allDay")[] = [...new Set(events.map((e) => e.source))];
    if (events.some((e) => e.allDay)) keys.push("allDay");
    return keys;
  }, [events]);

  const agenda = events
    .filter((e) => overlaps(e, selected, addDays(selected, 1)))
    .sort((a, b) => Number(b.allDay) - Number(a.allDay) || a.start - b.start);

  const isToday = selected === today;
  const t = messages();
  const dayLabel = isToday
    ? t.common.today
    : selected === addDays(today, 1)
      ? t.common.tomorrow
      : capitalize(dateTime(selected, { weekday: "long", month: "short", day: "numeric" }));
  const shortDay = dateTime(selected, { month: "short", day: "numeric" });

  const saveLocal = (next: LocalEvent[]) => useLayout.getState().setWidgetSettings(item.instanceId, { localEvents: next });
  const add = (e: FormEvent) => {
    e.preventDefault();
    const name = title.trim();
    if (!name) return;
    const [h = 9, mi = 0] = time.split(":").map(Number);
    const d = new Date(selected);
    d.setHours(h, mi, 0, 0);
    const id = `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
    saveLocal([...local, { id, title: name, start: d.getTime(), end: d.getTime() + 3_600_000 }]);
    setTitle("");
  };
  const removeLocal = (id: string) => saveLocal(local.filter((l) => l.id !== id));

  const monthName = capitalize(monthNameOf(first));
  const slide = reduce ? 0 : 28;

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <AnimatePresence mode="popLayout" initial={false}>
          <motion.h2
            key={`${month.y}-${month.m}`}
            className={s.month}
            initial={{ opacity: 0, y: reduce ? 0 : dir * 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: reduce ? 0 : -dir * 6 }}
            transition={{ duration: m.duration.fast }}
          >
            {monthName}, <span className="tnum">{month.y}</span>
          </motion.h2>
        </AnimatePresence>
      </header>

      <div className={s.toolbar}>
        <button className={s.pill} onClick={() => useUi.getState().set({ popover: { kind: "settings", anchorId: item.instanceId } })}>
          {t.calendar.calendars}
        </button>
        <button className={s.link} onClick={goToday}>
          {t.common.today}
        </button>
        <button className={s.icon} aria-label={t.calendar.prevMonth} onClick={() => go(-1)}>
          <Chevron dir="left" />
        </button>
        <button className={s.icon} aria-label={t.calendar.nextMonth} onClick={() => go(1)}>
          <Chevron dir="right" />
        </button>
        <button className={s.icon} aria-label={t.common.close} onClick={close}>
          <svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" aria-hidden>
            <path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
          </svg>
        </button>
      </div>

      <section className={s.cal}>
        <ul className={s.legend}>
          {legend.map((k) => (
            <li key={k}>
              <i style={{ background: DOT[k] }} />
              {legendName(k)}
            </li>
          ))}
        </ul>

        <div className={s.weekdays}>
          {weekdays().map((w, i) => (
            <span key={w} className={`${s.weekday} ${month.y === now.getFullYear() && month.m === now.getMonth() && i === (now.getDay() + 6) % 7 ? s.weekdayNow : ""}`}>
              {w}
            </span>
          ))}
        </div>

        <div className={s.gridClip}>
          <AnimatePresence mode="popLayout" initial={false}>
            <motion.div
              key={`${month.y}-${month.m}`}
              className={s.grid}
              initial={{ opacity: 0, x: dir * slide }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: -dir * slide }}
              transition={m.springGentle}
            >
              {lead > 0 && <span style={{ gridColumn: `span ${lead}` }} />}
              {days.map((d) => {
                const [firstEv] = d.events;
                const more = d.events.length - 1;
                const cls = [s.day, d.start < today ? s.past : "", d.start === today ? s.today : "", d.start === selected ? s.selected : ""].join(" ");
                return (
                  <motion.button
                    key={d.n}
                    className={cls}
                    whileTap={{ scale: 0.94 }}
                    transition={m.spring}
                    onClick={() => setSelected(d.start)}
                    aria-label={fmt(t.calendar.dayEvents, { date: dateTime(d.start, { dateStyle: "full" }), n: d.events.length })}
                    aria-pressed={d.start === selected}
                  >
                    {firstEv && (
                      <>
                        <span className={s.dayIcons}>
                          <SourceIcon source={firstEv.source} size={24} />
                          {more > 0 && <span className={`${s.more} tnum`}>+{more}</span>}
                        </span>
                        <i className={s.dot} style={{ background: dotOf(firstEv) }} />
                      </>
                    )}
                    <span className={`${s.num} tnum`}>{d.n}</span>
                  </motion.button>
                );
              })}
            </motion.div>
          </AnimatePresence>
        </div>
      </section>

      <aside className={s.agenda}>
        <div className={s.agendaHead}>
          <h3>{dayLabel}</h3>
          <span>{agenda.length ? fmt(t.calendar.events, { n: agenda.length }) : t.calendar.noEvents}</span>
        </div>

        <ul className={s.list}>
          <AnimatePresence initial={false}>
            {agenda.map((e) => (
              <motion.li
                key={e.id}
                layout={!reduce}
                className={s.row}
                initial={{ opacity: 0, y: reduce ? 0 : 6 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0 }}
                transition={m.springGentle}
              >
                <span className={`${s.time} tnum`}>{e.allDay ? t.calendar.allDay : clock(e.start)}</span>
                {e.source === "local" ? <i className={s.bar} style={{ background: dotOf(e) }} /> : <SourceIcon source={e.source} size={30} />}
                <span className={s.what}>
                  <b>{e.title}</b>
                  {e.source !== "local" && (
                    <small>
                      {sourceName(e.source)}
                      {e.location ? ` · ${e.location}` : ""}
                    </small>
                  )}
                </span>
                {e.source === "local" && (
                  <button className={s.remove} aria-label={fmt(t.calendar.deleteEvent, { title: e.title })} onClick={() => removeLocal(e.id)}>
                    <svg viewBox="0 0 16 16" width="10" height="10" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden>
                      <path d="M4 4l8 8M12 4l-8 8" />
                    </svg>
                  </button>
                )}
              </motion.li>
            ))}
          </AnimatePresence>
          {!agenda.length && <li className={s.empty}>{isToday ? t.calendar.nothingToday : fmt(t.calendar.nothingOn, { day: shortDay })}</li>}
        </ul>

        <form className={s.add} onSubmit={add}>
          <label className={s.timePill}>
            <input type="time" value={time} onChange={(e) => setTime(e.target.value)} aria-label={t.calendar.eventTime} required />
            <svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" aria-hidden>
              <circle cx="8" cy="8" r="6.3" />
              <path d="M8 4.6V8l2.3 1.4" />
            </svg>
          </label>
          <input
            className={s.addInput}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder={isToday ? t.calendar.newToday : fmt(t.calendar.newOn, { day: shortDay })}
            aria-label={t.calendar.newTitle}
            spellCheck={false}
          />
          <motion.button type="submit" className={s.plus} aria-label={t.calendar.addEvent} disabled={!title.trim()} whileTap={{ scale: 0.88 }} transition={m.spring}>
            <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden>
              <path d="M8 3v10M3 8h10" />
            </svg>
          </motion.button>
        </form>
      </aside>
    </div>
  );
}
