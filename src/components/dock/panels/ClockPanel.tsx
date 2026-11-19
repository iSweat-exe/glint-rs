import { useWidgetData } from "../../../data/useWidgetData";
import { useLayout } from "../../../store/layout";
import { PullDownButton } from "../../ui/PopUpButton";
import { useNow } from "../../widget-kit/useNow";
import s from "./panels.module.css";

/** Offered when adding a world clock (IANA zone, city shown). */
const ZONES: [string, string][] = [
  ["Pacific/Honolulu", "Honolulu"],
  ["America/Los_Angeles", "Los Angeles"],
  ["America/Denver", "Denver"],
  ["America/Chicago", "Chicago"],
  ["America/New_York", "New York"],
  ["America/Sao_Paulo", "São Paulo"],
  ["Europe/London", "London"],
  ["Europe/Paris", "Paris"],
  ["Europe/Berlin", "Berlin"],
  ["Europe/Moscow", "Moscow"],
  ["Africa/Cairo", "Cairo"],
  ["Asia/Dubai", "Dubai"],
  ["Asia/Kolkata", "Mumbai"],
  ["Asia/Bangkok", "Bangkok"],
  ["Asia/Singapore", "Singapore"],
  ["Asia/Shanghai", "Shanghai"],
  ["Asia/Seoul", "Seoul"],
  ["Asia/Tokyo", "Tokyo"],
  ["Australia/Sydney", "Sydney"],
  ["Pacific/Auckland", "Auckland"],
];

const DEFAULT_CLOCKS = ["America/New_York", "Europe/London", "Asia/Tokyo"];

const cityOf = (zone: string) => ZONES.find(([z]) => z === zone)?.[1] ?? zone.split("/").pop()!.replace(/_/g, " ");

/** Minutes the zone is ahead of local time at `now`. */
function offsetMinutes(zone: string, now: Date): number {
  const there = new Date(now.toLocaleString("en-US", { timeZone: zone }));
  const here = new Date(now.toLocaleString("en-US"));
  return Math.round((there.getTime() - here.getTime()) / 60_000);
}

/** ISO 8601 week number. */
export function isoWeek(d: Date): number {
  const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
  const day = t.getUTCDay() || 7;
  t.setUTCDate(t.getUTCDate() + 4 - day);
  const y0 = new Date(Date.UTC(t.getUTCFullYear(), 0, 1));
  return Math.ceil(((t.getTime() - y0.getTime()) / 86_400_000 + 1) / 7);
}

export function dayOfYear(d: Date): number {
  return Math.round((new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime() - new Date(d.getFullYear(), 0, 1).getTime()) / 86_400_000) + 1;
}

const fmtOffset = (mins: number) => {
  if (mins === 0) return "Same time";
  const h = Math.trunc(Math.abs(mins) / 60);
  const m = Math.abs(mins) % 60;
  return `${mins > 0 ? "+" : "−"}${h}h${m ? ` ${m}m` : ""}`;
};

/**
 * The time in detail: seconds, date, week, how far the day and year are;
 * sunrise and sunset when weather is set up; and world clocks you choose.
 */
export function ClockPanel() {
  const now = useNow("second");
  const zones = useLayout((l) => l.settings.worldClocks ?? DEFAULT_CLOCKS);
  const setSettings = useLayout((l) => l.setSettings);
  const { data: weather } = useWidgetData("weather");

  const year = now.getFullYear();
  const daysInYear = (new Date(year + 1, 0, 1).getTime() - new Date(year, 0, 1).getTime()) / 86_400_000;
  const doy = dayOfYear(now);
  const dayPct = ((now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds()) / 86_400) * 100;
  const yearPct = ((doy - 1 + dayPct / 100) / daysInYear) * 100;
  const localZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

  const remove = (z: string) => setSettings({ worldClocks: zones.filter((x) => x !== z) });
  const add = (z: string) => {
    if (z && !zones.includes(z)) setSettings({ worldClocks: [...zones, z] });
  };

  return (
    <div className={`${s.panel} ${s.clock}`}>
      <section className={s.clockMain}>
        <span className={s.kicker}>{cityOf(localZone)}</span>
        <div className={`${s.bigTime} tnum`}>
          {now.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}
          <span className={s.seconds}>:{String(now.getSeconds()).padStart(2, "0")}</span>
        </div>
        <span className={s.longDate}>{now.toLocaleDateString("en-US", { weekday: "long", month: "long", day: "numeric", year: "numeric" })}</span>

        <dl className={s.factGrid}>
          <div>
            <dt>Week</dt>
            <dd className="tnum">{isoWeek(now)}</dd>
          </div>
          <div>
            <dt>Day of year</dt>
            <dd className="tnum">
              {doy}
              <small> / {daysInYear}</small>
            </dd>
          </div>
          {weather && (
            <>
              <div>
                <dt>Sunrise</dt>
                <dd className="tnum">{weather.sunrise}</dd>
              </div>
              <div>
                <dt>Sunset</dt>
                <dd className="tnum">{weather.sunset}</dd>
              </div>
            </>
          )}
        </dl>

        <Progress label="Day" pct={dayPct} />
        <Progress label={String(year)} pct={yearPct} />
      </section>

      <section className={s.clockSide}>
        <div className={s.sectionHead}>
          <span>World clocks</span>
          <span />
          {zones.length < 8 && (
            <PullDownButton plain label="Add a world clock" options={ZONES.filter(([z]) => !zones.includes(z)).map(([value, label]) => ({ value, label }))} onPick={add}>
              Add City
            </PullDownButton>
          )}
        </div>
        {zones.length === 0 && <p className={s.muted}>Add a city to see its time here.</p>}
        <ul className={s.worldList}>
          {zones.map((z) => {
            let label = "";
            let off = 0;
            let hour = 12;
            try {
              label = now.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit", timeZone: z });
              hour = Number(now.toLocaleString("en-GB", { hour: "2-digit", hour12: false, timeZone: z }));
              off = offsetMinutes(z, now);
            } catch {
              label = "—";
            }
            const there = new Date(now.getTime() + off * 60_000);
            const dayDiff = Math.round((new Date(there.getFullYear(), there.getMonth(), there.getDate()).getTime() - new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime()) / 86_400_000);
            const day = hour >= 7 && hour < 19;
            return (
              <li key={z} className={s.worldRow}>
                <span className={`${s.dayDot} ${day ? s.dayDotSun : s.dayDotMoon}`} title={day ? "Daytime" : "Night"} />
                <span className={s.worldText}>
                  <strong>{cityOf(z)}</strong>
                  <span>
                    {dayDiff === 0 ? "Today" : dayDiff > 0 ? "Tomorrow" : "Yesterday"}, {fmtOffset(off)}
                  </span>
                </span>
                <span className={`${s.worldTime} tnum`}>{label}</span>
                <button className={s.remove} aria-label={`Remove ${cityOf(z)}`} title="Remove" onClick={() => remove(z)}>
                  {/* xmark.circle.fill */}
                  <svg viewBox="0 0 20 20" width="16" height="16" aria-hidden>
                    <circle cx="10" cy="10" r="9" fill="currentColor" />
                    <path d="M7 7l6 6M13 7l-6 6" stroke="var(--c-panel, #fff)" strokeWidth="1.8" strokeLinecap="round" />
                  </svg>
                </button>
              </li>
            );
          })}
        </ul>
      </section>
    </div>
  );
}

function Progress({ label, pct }: { label: string; pct: number }) {
  return (
    <div className={s.progress}>
      <span>{label}</span>
      <span className={s.progressTrack}>
        <span style={{ width: `${pct}%` }} />
      </span>
      <span className="tnum">{Math.floor(pct)}%</span>
    </div>
  );
}
