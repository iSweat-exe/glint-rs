//! Weather by Open-Meteo, for the chosen city or the PC's location.
//! TODO(port): src/data/weather.ts (Open-Meteo requests, moved to Rust) and
//! src-tauri/src/geo.rs (`geo_locate`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    /// Its icon in assets/icons (WeatherIcon.tsx, multicolour).
    pub fn icon(self) -> &'static str {
        match self {
            Sky::Clear => "weather-clear",
            Sky::PartlyCloudy => "weather-partly-cloudy",
            Sky::Cloudy => "weather-cloudy",
            Sky::Rain => "weather-rain",
            Sky::Snow => "weather-snow",
            Sky::Storm => "weather-storm",
        }
    }

}

#[derive(Clone, Debug)]
pub struct Forecast {
    pub city: &'static str,
    pub temp: f32,
    pub feels_like: f32,
    pub sky: Sky,
    pub humidity: u32,
    pub wind_kmh: f32,
    /// (hour, temp, sky), from the next hour.
    pub hourly: Vec<(u32, f32, Sky)>,
    /// (days from today, min, max, sky).
    pub daily: Vec<(i32, f32, f32, Sky)>,
}

pub fn forecast(_city: Option<&str>) -> Forecast {
    Forecast {
        city: "Paris",
        temp: 9.0,
        feels_like: 6.0,
        sky: Sky::PartlyCloudy,
        humidity: 78,
        wind_kmh: 14.0,
        hourly: vec![
            (12, 9.0, Sky::PartlyCloudy),
            (13, 10.0, Sky::PartlyCloudy),
            (14, 11.0, Sky::Clear),
            (15, 11.0, Sky::Clear),
            (16, 10.0, Sky::Cloudy),
            (17, 8.0, Sky::Rain),
        ],
        daily: vec![
            (0, 4.0, 11.0, Sky::PartlyCloudy),
            (1, 5.0, 9.0, Sky::Rain),
            (2, 3.0, 8.0, Sky::Cloudy),
            (3, 1.0, 7.0, Sky::Clear),
            (4, 2.0, 6.0, Sky::Snow),
        ],
    }
}
