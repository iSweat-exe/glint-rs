/**
 * Weather: Open-Meteo (free, no key, no account) behind a provider interface.
 * The location is chosen by the user (city search or Windows location); only
 * coordinates rounded to 2 decimals (~1 km) are sent.
 */
import type { WeatherCondition, WeatherData, WeatherDay, WeatherHour } from "./types";
import { messages } from "../i18n";

export interface WeatherLocation {
  name: string;
  lat: number;
  lon: number;
  /** e.g. "Île-de-France, France" — shown in the picker only. */
  region?: string;
}

export interface WeatherProvider {
  current(location: WeatherLocation): Promise<WeatherData>;
}

/** WMO weather interpretation code → condition. */
export function conditionFromCode(code: number): WeatherCondition {
  if (code === 0) return "clear";
  if (code === 1) return "mostly-clear";
  if (code === 2) return "partly-cloudy";
  if (code === 3) return "cloudy";
  if (code === 45 || code === 48) return "fog";
  if (code >= 51 && code <= 57) return "drizzle";
  if (code === 65 || code === 67 || code === 82) return "heavy-rain";
  if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return "rain";
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return "snow";
  if (code >= 95) return "storm";
  return "cloudy";
}

export function conditionLabel(c: WeatherCondition, isDay: boolean): string {
  const t = messages().weather.conditions;
  switch (c) {
    case "clear":
      return isDay ? t.sunny : t.clear;
    case "mostly-clear":
      return isDay ? t.mostlySunny : t.mostlyClear;
    case "partly-cloudy":
      return t.partlyCloudy;
    case "cloudy":
      return t.cloudy;
    case "fog":
      return t.fog;
    case "drizzle":
      return t.drizzle;
    case "rain":
      return t.rain;
    case "heavy-rain":
      return t.heavyRain;
    case "snow":
      return t.snow;
    case "storm":
      return t.storm;
  }
}

const hhmm = (iso: string) => iso.slice(11, 16);
const round = (v: number) => Math.round(v * 100) / 100;

interface OpenMeteoResponse {
  current: {
    time: string;
    temperature_2m: number;
    apparent_temperature: number;
    relative_humidity_2m: number;
    wind_speed_10m: number;
    weather_code: number;
    is_day: number;
  };
  hourly: { time: string[]; temperature_2m: number[]; weather_code: number[]; is_day: number[]; precipitation_probability: number[] };
  daily: {
    time: string[];
    weather_code: number[];
    temperature_2m_max: number[];
    temperature_2m_min: number[];
    sunrise: string[];
    sunset: string[];
    uv_index_max: number[];
    precipitation_probability_max: number[];
  };
}

/** Pure mapping, unit-tested. */
export function fromOpenMeteo(r: OpenMeteoResponse, location: string): WeatherData {
  const c = r.current;
  // Hourly series starts at local midnight: begin at the current hour.
  const start = Math.max(0, r.hourly.time.findIndex((t) => t.slice(0, 13) === c.time.slice(0, 13)));
  const hourly: WeatherHour[] = r.hourly.time.slice(start, start + 24).map((t, i) => ({
    time: hhmm(t),
    temp: r.hourly.temperature_2m[start + i] ?? 0,
    condition: conditionFromCode(r.hourly.weather_code[start + i] ?? 3),
    isDay: (r.hourly.is_day[start + i] ?? 1) === 1,
    pop: r.hourly.precipitation_probability[start + i] ?? 0,
  }));
  const daily: WeatherDay[] = r.daily.time.map((date, i) => ({
    date,
    condition: conditionFromCode(r.daily.weather_code[i] ?? 3),
    high: r.daily.temperature_2m_max[i] ?? 0,
    low: r.daily.temperature_2m_min[i] ?? 0,
    pop: r.daily.precipitation_probability_max[i] ?? 0,
  }));
  return {
    location,
    temperature: c.temperature_2m,
    apparent: c.apparent_temperature,
    humidity: c.relative_humidity_2m,
    wind: c.wind_speed_10m,
    uv: r.daily.uv_index_max[0] ?? 0,
    condition: conditionFromCode(c.weather_code),
    isDay: c.is_day === 1,
    high: daily[0]?.high ?? c.temperature_2m,
    low: daily[0]?.low ?? c.temperature_2m,
    now: hhmm(c.time),
    // Fallbacks must be full ISO strings: hhmm() reads characters 11-16.
    sunrise: hhmm(r.daily.sunrise[0] ?? "1970-01-01T07:00"),
    sunset: hhmm(r.daily.sunset[0] ?? "1970-01-01T19:00"),
    hourly,
    daily,
  };
}

export const openMeteo: WeatherProvider = {
  async current(loc) {
    const q = new URLSearchParams({
      latitude: String(round(loc.lat)),
      longitude: String(round(loc.lon)),
      current: "temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day",
      hourly: "temperature_2m,weather_code,is_day,precipitation_probability",
      daily: "weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_probability_max",
      timezone: "auto",
      forecast_days: "7",
    });
    const res = await fetch(`https://api.open-meteo.com/v1/forecast?${q}`);
    if (!res.ok) throw new Error(`Open-Meteo ${res.status}`);
    return fromOpenMeteo((await res.json()) as OpenMeteoResponse, loc.name);
  },
};

/** City search (Open-Meteo geocoding). */
export async function searchCities(query: string, language = "en"): Promise<WeatherLocation[]> {
  if (query.trim().length < 2) return [];
  const q = new URLSearchParams({ name: query.trim(), count: "6", language, format: "json" });
  const res = await fetch(`https://geocoding-api.open-meteo.com/v1/search?${q}`);
  if (!res.ok) throw new Error(`Geocoding ${res.status}`);
  const data = (await res.json()) as {
    results?: { name: string; latitude: number; longitude: number; admin1?: string; country?: string }[];
  };
  return (data.results ?? []).map((r) => ({
    name: r.name,
    lat: r.latitude,
    lon: r.longitude,
    region: [r.admin1, r.country].filter(Boolean).join(", "),
  }));
}

// ---- runtime wiring ---------------------------------------------------------------

export let weatherProvider: WeatherProvider = openMeteo;
export const setWeatherProvider = (p: WeatherProvider) => {
  weatherProvider = p;
};

let location: WeatherLocation | null = null;
export const setWeatherLocation = (loc: WeatherLocation | null) => {
  location = loc;
};

/** Fetch used by the `weather` data source. */
export async function fetchWeather(): Promise<WeatherData> {
  if (!location) throw Object.assign(new Error("Choose a location in the widget gallery"), { unconfigured: true });
  return weatherProvider.current(location);
}

// ---- sample data (gallery previews, tests) ----------------------------------------

export const SAMPLE_WEATHER: WeatherData = {
  location: "Paris",
  temperature: 23,
  apparent: 24,
  humidity: 48,
  wind: 11,
  uv: 5,
  condition: "mostly-clear",
  isDay: true,
  high: 25,
  low: 14,
  now: "16:12",
  sunrise: "07:42",
  sunset: "18:57",
  hourly: [
    ["16:00", 23, "mostly-clear", 0],
    ["17:00", 23, "partly-cloudy", 0],
    ["18:00", 21, "partly-cloudy", 10],
    ["19:00", 19, "clear", 0],
    ["20:00", 17, "clear", 0],
    ["21:00", 16, "mostly-clear", 0],
    ["22:00", 15, "cloudy", 20],
    ["23:00", 15, "rain", 60],
  ].map(([time, temp, condition, pop]) => ({
    time: time as string,
    temp: temp as number,
    condition: condition as WeatherCondition,
    isDay: Number((time as string).slice(0, 2)) < 19,
    pop: pop as number,
  })),
  daily: [
    ["2026-10-15", "mostly-clear", 25, 14, 0],
    ["2026-10-16", "partly-cloudy", 22, 13, 10],
    ["2026-10-17", "rain", 18, 12, 70],
    ["2026-10-18", "heavy-rain", 16, 11, 90],
    ["2026-10-19", "cloudy", 17, 10, 30],
    ["2026-10-20", "clear", 20, 9, 0],
    ["2026-10-21", "storm", 19, 12, 80],
  ].map(([date, condition, high, low, pop]) => ({
    date: date as string,
    condition: condition as WeatherCondition,
    high: high as number,
    low: low as number,
    pop: pop as number,
  })),
};
