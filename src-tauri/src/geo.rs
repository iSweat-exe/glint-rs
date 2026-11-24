//! Device location for the weather widgets, through the Windows location
//! service (Settings › Privacy › Location must allow desktop apps). Only the
//! coordinates rounded to ~1 km leave this function.

use serde::Serialize;
use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator, PositionAccuracy};

#[derive(Serialize)]
pub struct Position {
    pub lat: f64,
    pub lon: f64,
}

fn locate() -> windows::core::Result<Result<Position, String>> {
    let access = Geolocator::RequestAccessAsync()?.get()?;
    if access != GeolocationAccessStatus::Allowed {
        return Ok(Err(crate::i18n::tr(crate::i18n::Msg::LocationOff)));
    }
    let locator = Geolocator::new()?;
    locator.SetDesiredAccuracy(PositionAccuracy::Default)?;
    let p = locator
        .GetGeopositionAsync()?
        .get()?
        .Coordinate()?
        .Point()?
        .Position()?;
    let round = |v: f64| (v * 100.0).round() / 100.0;
    Ok(Ok(Position {
        lat: round(p.Latitude),
        lon: round(p.Longitude),
    }))
}

#[tauri::command]
pub async fn geo_locate() -> Result<Position, String> {
    tauri::async_runtime::spawn_blocking(|| {
        locate()
            .map_err(|e| e.message().to_string())
            .and_then(|r| r)
    })
    .await
    .map_err(|e| e.to_string())?
}
