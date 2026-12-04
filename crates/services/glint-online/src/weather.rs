// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Weather by Open-Meteo (free, no key, no account), for the city chosen or
//! the PC's location (OLD/src/data/weather.ts, OLD/src-tauri/src/geo.rs). Only
//! coordinates rounded to two decimals (about 1 km) are sent.

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::http;
use glint_platform::winrt::{self, wait};
use parking_lot::Mutex;
use serde::Deserialize;
use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator, PositionAccuracy};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    MostlyClear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    HeavyRain,
    Snow,
    Storm,
}

impl Sky {
    /// Its icon in assets/icons (WeatherIcon.tsx, multicolour).
    pub fn icon(self, day: bool) -> &'static str {
        match (self, day) {
            (Sky::Clear, true) => "weather-clear",
            (Sky::Clear, false) => "weather-clear-night",
            (Sky::MostlyClear, true) => "weather-mostly-clear",
            (Sky::MostlyClear, false) => "weather-mostly-clear-night",
            (Sky::PartlyCloudy, true) => "weather-partly-cloudy",
            (Sky::PartlyCloudy, false) => "weather-partly-cloudy-night",
            (Sky::Cloudy, _) => "weather-cloudy",
            (Sky::Fog, _) => "weather-fog",
            (Sky::Drizzle, _) => "weather-drizzle",
            (Sky::Rain, _) => "weather-rain",
            (Sky::HeavyRain, _) => "weather-heavy-rain",
            (Sky::Snow, _) => "weather-snow",
            (Sky::Storm, _) => "weather-storm",
        }
    }

    /// Of a WMO weather code.
    fn of_code(code: i64) -> Sky {
        match code {
            0 => Sky::Clear,
            1 => Sky::MostlyClear,
            2 => Sky::PartlyCloudy,
            45 | 48 => Sky::Fog,
            51..=57 => Sky::Drizzle,
            65 | 67 | 82 => Sky::HeavyRain,
            61..=66 | 80 | 81 => Sky::Rain,
            71..=77 | 85 | 86 => Sky::Snow,
            95.. => Sky::Storm,
            _ => Sky::Cloudy,
        }
    }
}

/// Where the weather is asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

/// A city found by its name.
#[derive(Clone, Debug, PartialEq)]
pub struct City {
    pub place: Place,
    /// "Île-de-France, France".
    pub region: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Forecast {
    pub city: String,
    pub temp: f32,
    pub feels_like: f32,
    pub sky: Sky,
    /// The sun is up.
    pub day: bool,
    pub humidity: u32,
    pub wind_kmh: f32,
    pub uv: f32,
    /// Of today.
    pub high: f32,
    pub low: f32,
    /// The place's time, minutes since midnight.
    pub now: u32,
    /// "07:59".
    pub sunrise: String,
    pub sunset: String,
    /// From this hour.
    pub hourly: Vec<Hour>,
    /// From today.
    pub daily: Vec<Day>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hour {
    /// 0..24.
    pub hour: u32,
    pub temp: f32,
    pub sky: Sky,
    pub day: bool,
    /// Chance of rain, percent.
    pub rain: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub low: f32,
    pub high: f32,
    pub sky: Sky,
    /// Chance of rain, percent.
    pub rain: u32,
}

static FEED: Feed<Forecast> = Feed::new("weather", Duration::from_secs(900), || {
    let place = PLACE.lock().clone().ok_or("no place chosen")?;
    let round = |v: f64| (v * 100.0).round() / 100.0;
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}\
         &current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day\
         &hourly=temperature_2m,weather_code,is_day,precipitation_probability\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_probability_max\
         &timezone=auto&forecast_days=10",
        round(place.lat),
        round(place.lon)
    );
    parse(&http::get(url).text()?, place.name)
});

static PLACE: Mutex<Option<Place>> = Mutex::new(None);

/// The place chosen in the settings.
pub fn set_place(place: Option<Place>) {
    let mut p = PLACE.lock();
    if *p != place {
        *p = place;
        drop(p);
        FEED.clear();
    }
}

/// The place chosen.
pub fn place() -> Option<Place> {
    PLACE.lock().clone()
}

/// A place is chosen.
pub fn configured() -> bool {
    PLACE.lock().is_some()
}

/// The weather there, once known.
pub fn forecast() -> Option<Arc<Forecast>> {
    if configured() { FEED.get() } else { None }
}

pub fn error() -> Option<String> {
    FEED.error()
}

/// The cities of that name (blocking: not on the interface's thread).
pub fn search(query: &str, language: &str) -> Result<Vec<City>, String> {
    #[derive(Deserialize)]
    struct Found {
        #[serde(default)]
        results: Vec<Result_>,
    }
    #[derive(Deserialize)]
    struct Result_ {
        name: String,
        latitude: f64,
        longitude: f64,
        admin1: Option<String>,
        country: Option<String>,
    }
    let query = query.trim();
    if query.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=6&language={language}&format=json",
        http::encode(query)
    );
    let found: Found =
        serde_json::from_str(&http::get(url).text()?).map_err(|_| "unexpected answer")?;
    Ok(found
        .results
        .into_iter()
        .map(|r| City {
            region: [r.admin1, r.country]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", "),
            place: Place {
                name: r.name,
                lat: r.latitude,
                lon: r.longitude,
            },
        })
        .collect())
}

/// Where the PC is (latitude, longitude), by Windows' location service, to
/// about 1 km (blocking).
pub fn locate() -> Result<(f64, f64), String> {
    const LIMIT: Duration = Duration::from_secs(20);
    let text = |e: windows::core::Error| e.message();
    winrt::multithreaded();
    let access = wait(&Geolocator::RequestAccessAsync().map_err(text)?, LIMIT)?;
    if access != GeolocationAccessStatus::Allowed {
        return Err("location is off".into());
    }
    let locator = Geolocator::new().map_err(text)?;
    locator
        .SetDesiredAccuracy(PositionAccuracy::Default)
        .map_err(text)?;
    let at = wait(&locator.GetGeopositionAsync().map_err(text)?, LIMIT)?
        .Coordinate()
        .and_then(|c| c.Point())
        .and_then(|p| p.Position())
        .map_err(text)?;
    let round = |v: f64| (v * 100.0).round() / 100.0;
    Ok((round(at.Latitude), round(at.Longitude)))
}

#[derive(Deserialize)]
struct Answer {
    current: Current,
    hourly: Hourly,
    daily: Daily,
}

#[derive(Deserialize)]
struct Current {
    time: String,
    temperature_2m: f32,
    apparent_temperature: f32,
    relative_humidity_2m: f32,
    wind_speed_10m: f32,
    weather_code: i64,
    #[serde(default = "one")]
    is_day: i64,
}

fn one() -> i64 {
    1
}

#[derive(Deserialize)]
struct Hourly {
    time: Vec<String>,
    temperature_2m: Vec<Option<f32>>,
    weather_code: Vec<Option<i64>>,
    #[serde(default)]
    is_day: Vec<Option<i64>>,
    #[serde(default)]
    precipitation_probability: Vec<Option<f32>>,
}

#[derive(Deserialize)]
struct Daily {
    weather_code: Vec<Option<i64>>,
    temperature_2m_max: Vec<Option<f32>>,
    temperature_2m_min: Vec<Option<f32>>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
    #[serde(default)]
    uv_index_max: Vec<Option<f32>>,
    #[serde(default)]
    precipitation_probability_max: Vec<Option<f32>>,
}

const HOURS: usize = 24;

fn parse(json: &str, city: String) -> Result<Forecast, String> {
    let a: Answer = serde_json::from_str(json).map_err(|_| "unexpected answer")?;
    let sky = |c: Option<i64>| Sky::of_code(c.unwrap_or(3));
    let hhmm = |s: Option<&String>| {
        s.and_then(|s| s.get(11..16))
            .unwrap_or_default()
            .to_string()
    };
    // The hours start at midnight: the one now, then the next.
    let now = a
        .hourly
        .time
        .iter()
        .position(|t| t.get(..13) == a.current.time.get(..13))
        .unwrap_or(0);
    let hourly: Vec<Hour> = (now..a.hourly.time.len())
        .take(HOURS)
        .filter_map(|i| {
            Some(Hour {
                hour: a.hourly.time[i].get(11..13)?.parse().ok()?,
                temp: (*a.hourly.temperature_2m.get(i)?)?,
                sky: sky(a.hourly.weather_code.get(i).copied().flatten()),
                day: a.hourly.is_day.get(i).copied().flatten() != Some(0),
                rain: a
                    .hourly
                    .precipitation_probability
                    .get(i)
                    .copied()
                    .flatten()
                    .unwrap_or(0.0) as u32,
            })
        })
        .collect();
    let daily: Vec<Day> = (0..a.daily.temperature_2m_max.len())
        .filter_map(|i| {
            Some(Day {
                low: (*a.daily.temperature_2m_min.get(i)?)?,
                high: a.daily.temperature_2m_max[i]?,
                sky: sky(a.daily.weather_code.get(i).copied().flatten()),
                rain: a
                    .daily
                    .precipitation_probability_max
                    .get(i)
                    .copied()
                    .flatten()
                    .unwrap_or(0.0) as u32,
            })
        })
        .collect();
    let temp = a.current.temperature_2m;
    let minutes = |s: &str| {
        let (h, m) = s.get(11..16)?.split_once(':')?;
        Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
    };
    Ok(Forecast {
        city,
        temp,
        feels_like: a.current.apparent_temperature,
        sky: Sky::of_code(a.current.weather_code),
        day: a.current.is_day != 0,
        humidity: a.current.relative_humidity_2m.round() as u32,
        wind_kmh: a.current.wind_speed_10m,
        uv: a
            .daily
            .uv_index_max
            .first()
            .copied()
            .flatten()
            .unwrap_or(0.0),
        high: daily.first().map_or(temp, |d| d.high),
        low: daily.first().map_or(temp, |d| d.low),
        now: minutes(&a.current.time).unwrap_or(0),
        sunrise: hhmm(a.daily.sunrise.first()),
        sunset: hhmm(a.daily.sunset.first()),
        hourly,
        daily,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_read_from_the_current_hour() {
        let json = r#"{
            "current": { "time": "2026-11-25T14:15", "temperature_2m": 9.4, "apparent_temperature": 6.0,
                "relative_humidity_2m": 78, "wind_speed_10m": 14.2, "weather_code": 61 },
            "hourly": { "time": ["2026-11-25T13:00", "2026-11-25T14:00", "2026-11-25T15:00", "2026-11-25T16:00"],
                "temperature_2m": [8, 9, 10, null], "weather_code": [0, 1, 71, 3] },
            "daily": { "weather_code": [95], "temperature_2m_max": [11], "temperature_2m_min": [4],
                "sunrise": ["2026-11-25T08:13"], "sunset": ["2026-11-25T16:57"] }
        }"#;
        let f = parse(json, "Paris".into()).unwrap();
        assert_eq!((f.sky, f.humidity), (Sky::Rain, 78));
        let hours: Vec<_> = f.hourly.iter().map(|h| (h.hour, h.temp, h.sky)).collect();
        assert_eq!(
            hours,
            [(14, 9.0, Sky::MostlyClear), (15, 10.0, Sky::Snow)],
            "this hour first"
        );
        let d = f.daily[0];
        assert_eq!((d.low, d.high, d.sky), (4.0, 11.0, Sky::Storm));
        assert_eq!((f.high, f.now, f.day), (11.0, 14 * 60 + 15, true));
        assert_eq!((f.sunrise.as_str(), f.sunset.as_str()), ("08:13", "16:57"));
        assert!(parse("{}", String::new()).is_err());
    }

    /// Asks Open-Meteo: `cargo test -p glint-online weather -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let city = search("Paris", "fr").unwrap().remove(0);
        println!("{city:?}");
        set_place(Some(city.place));
        let start = std::time::Instant::now();
        while forecast().is_none() && start.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("{:?} {:?}", forecast(), error());
    }
}
