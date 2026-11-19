import { useWidgetData } from "../../../data/useWidgetData";
import { conditionLabel } from "../../../data/weather";
import { deg, minutes, skyGradient, weekday } from "../../widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../widget-kit/weather/WeatherIcon";
import s from "./panels.module.css";

const uvLabel = (uv: number) => (uv < 3 ? "Low" : uv < 6 ? "Moderate" : uv < 8 ? "High" : uv < 11 ? "Very high" : "Extreme");

/**
 * The forecast in full: now, the next 24 hours, ten days with each day's
 * range against the week's, and the details (feels like, wind, UV, sun).
 */
export function WeatherPanel() {
  const { data, status } = useWidgetData("weather");

  if (!data) {
    return (
      <div className={`${s.panel} ${s.weatherEmpty}`}>
        <strong>Weather</strong>
        <p className={s.muted}>{status === "loading" ? "Loading the forecast…" : "Pick a location in Settings to see the forecast."}</p>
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
          H:{deg(data.high)} L:{deg(data.low)}
        </span>

        <dl className={s.weatherFacts}>
          <div>
            <dt>Feels like</dt>
            <dd className="tnum">{deg(data.apparent)}</dd>
          </div>
          <div>
            <dt>Humidity</dt>
            <dd className="tnum">{Math.round(data.humidity)}%</dd>
          </div>
          <div>
            <dt>Wind</dt>
            <dd className="tnum">{Math.round(data.wind)} km/h</dd>
          </div>
          <div>
            <dt>UV index</dt>
            <dd className="tnum">
              {Math.round(data.uv)} <small>{uvLabel(data.uv)}</small>
            </dd>
          </div>
        </dl>

        <div className={s.sunTrack} aria-label={`Sunrise ${data.sunrise}, sunset ${data.sunset}`}>
          <span className="tnum">↑ {data.sunrise}</span>
          <span className={s.sunBar}>
            <span style={{ left: `${sunPct}%` }} />
          </span>
          <span className="tnum">↓ {data.sunset}</span>
        </div>
      </section>

      <section className={s.weatherSide}>
        <div className={s.sectionHead}>
          <span>Next 24 hours</span>
        </div>
        <div className={s.hourStrip}>
          {hours.map((h, i) => (
            <div key={`${h.time}-${i}`} className={s.hourCell}>
              <span className="tnum">{i === 0 ? "Now" : h.time.slice(0, 2)}</span>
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
