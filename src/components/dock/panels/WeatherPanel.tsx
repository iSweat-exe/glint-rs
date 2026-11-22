import { useWidgetData } from "../../../data/useWidgetData";
import { conditionLabel } from "../../../data/weather";
import { deg, minutes, skyGradient, weekday } from "../../widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../widget-kit/weather/WeatherIcon";
import s from "./panels.module.css";
import { fmt, messages } from "../../../i18n";
import { percent, unit } from "../../../i18n/intl";

const uvLabel = (uv: number) => {
  const t = messages().weather;
  return uv < 3 ? t.uvLow : uv < 6 ? t.uvModerate : uv < 8 ? t.uvHigh : uv < 11 ? t.uvVeryHigh : t.uvExtreme;
};

/**
 * The forecast in full: now, the next 24 hours, ten days with each day's
 * range against the week's, and the details (feels like, wind, UV, sun).
 */
export function WeatherPanel() {
  const { data, status } = useWidgetData("weather");

  if (!data) {
    return (
      <div className={`${s.panel} ${s.weatherEmpty}`}>
        <strong>{messages().weather.title}</strong>
        <p className={s.muted}>{status === "loading" ? messages().weather.loading : messages().weather.pickLocation}</p>
      </div>
    );
  }

  const nowMin = minutes(data.now);
  const startAt = Math.max(0, data.hourly.findIndex((h) => minutes(h.time) >= nowMin - 59));
  const hours = data.hourly.slice(startAt, startAt + 24);
  const days = data.daily.slice(0, 10);
  const lo = Math.min(...days.map((d) => d.low));
  const hi = Math.max(...days.map((d) => d.high));
  const span = Math.max(1, hi - lo);
  const sunUp = minutes(data.sunrise);
  const sunDown = minutes(data.sunset);
  const daylight = Math.max(0, sunDown - sunUp);
  const sunPct = Math.min(100, Math.max(0, ((nowMin - sunUp) / Math.max(1, daylight)) * 100));

  return (
    <div className={`${s.panel} ${s.weather}`}>
      <section className={s.weatherNow} style={{ background: skyGradient(data.condition, data.isDay) }}>
        <span className={s.weatherPlace}>{data.location}</span>
        <div className={s.weatherTemp}>
          <span className="tnum">{deg(data.temperature)}</span>
          <WeatherIcon condition={data.condition} isDay={data.isDay} size={46} />
        </div>
        <span className={s.weatherCond}>{conditionLabel(data.condition, data.isDay)}</span>
        <span className={`${s.weatherRange} tnum`}>
          {fmt(messages().weather.highLow, { high: deg(data.high), low: deg(data.low) })}
        </span>

        <dl className={s.weatherFacts}>
          <div>
            <dt>{messages().weather.feelsLike}</dt>
            <dd className="tnum">{deg(data.apparent)}</dd>
          </div>
          <div>
            <dt>{messages().weather.humidity}</dt>
            <dd className="tnum">{percent(Math.round(data.humidity) / 100)}</dd>
          </div>
          <div>
            <dt>{messages().weather.wind}</dt>
            <dd className="tnum">{unit(Math.round(data.wind), "kilometer-per-hour")}</dd>
          </div>
          <div>
            <dt>{messages().weather.uv}</dt>
            <dd className="tnum">
              {Math.round(data.uv)} <small>{uvLabel(data.uv)}</small>
            </dd>
          </div>
        </dl>

        <div className={s.sunTrack} aria-label={fmt(messages().weather.sun, { sunrise: data.sunrise, sunset: data.sunset })}>
          <span className="tnum">↑ {data.sunrise}</span>
          <span className={s.sunBar}>
            <span style={{ left: `${sunPct}%` }} />
          </span>
          <span className="tnum">↓ {data.sunset}</span>
        </div>
      </section>

      <section className={s.weatherSide}>
        <div className={s.sectionHead}>
          <span>{messages().weather.next24}</span>
        </div>
        <div className={s.hourStrip}>
          {hours.map((h, i) => (
            <div key={`${h.time}-${i}`} className={s.hourCell}>
              <span className="tnum">{i === 0 ? messages().weather.now : h.time.slice(0, 2)}</span>
              <WeatherIcon condition={h.condition} isDay={h.isDay} size={22} />
              <span className={s.pop}>{h.pop >= 20 ? `${Math.round(h.pop)}%` : ""}</span>
              <strong className="tnum">{deg(h.temp)}</strong>
            </div>
          ))}
        </div>

        <div className={s.sectionHead}>
          <span>{days.length}-day forecast</span>
        </div>
        <ul className={s.dayList}>
          {days.map((d, i) => (
            <li key={d.date}>
              <span className={s.dayName}>{weekday(d.date, i)}</span>
              <WeatherIcon condition={d.condition} isDay size={20} />
              <span className={s.pop}>{d.pop >= 20 ? `${Math.round(d.pop)}%` : ""}</span>
              <span className={`${s.dayLow} tnum`}>{deg(d.low)}</span>
              <span className={s.rangeTrack}>
                <span style={{ left: `${((d.low - lo) / span) * 100}%`, right: `${100 - ((d.high - lo) / span) * 100}%` }} />
              </span>
              <span className="tnum">{deg(d.high)}</span>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
