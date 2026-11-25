// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The local time, and other time zones'.

use std::sync::OnceLock;
use std::time::Duration;

use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Time::{
    DYNAMIC_TIME_ZONE_INFORMATION, EnumDynamicTimeZoneInformation, GetDynamicTimeZoneInformation,
    SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx,
};

/// The local time now: (year, month 1..12, day, weekday 0 = Monday, hour, minute).
pub fn local_now() -> (u16, u16, u16, u16, u16, u16) {
    let st = unsafe { GetLocalTime() };
    // SYSTEMTIME's day of week: 0 = Sunday.
    let weekday = (st.wDayOfWeek + 6) % 7;
    (st.wYear, st.wMonth, st.wDay, weekday, st.wHour, st.wMinute)
}

/// The local hour, minute and second.
pub fn local_hms() -> (u16, u16, u16) {
    let st = unsafe { GetLocalTime() };
    (st.wHour, st.wMinute, st.wSecond)
}

/// How long until the next second starts.
pub fn until_next_second() -> Duration {
    let st = unsafe { GetLocalTime() };
    Duration::from_millis(1000 - (st.wMilliseconds as u64).min(999))
}

/// Windows' name of the local time zone ("Romance Standard Time").
pub fn local_zone() -> String {
    let mut info = DYNAMIC_TIME_ZONE_INFORMATION::default();
    unsafe { GetDynamicTimeZoneInformation(&mut info) };
    key(&info)
}

/// Minutes the zone (Windows' name) is ahead of UTC now, summer time
/// included. `None` when Windows does not know it.
pub fn zone_offset(zone: &str) -> Option<i32> {
    let info = zones().iter().find(|z| key(z) == zone)?;
    unsafe {
        let utc = GetSystemTime();
        let mut there = SYSTEMTIME::default();
        SystemTimeToTzSpecificLocalTimeEx(Some(info), &utc, &mut there).ok()?;
        minutes_between(&utc, &there)
    }
}

/// Minutes the local time is ahead of UTC now.
pub fn local_offset() -> i32 {
    let (utc, local) = unsafe { (GetSystemTime(), GetLocalTime()) };
    minutes_between(&utc, &local).unwrap_or(0)
}

fn minutes_between(from: &SYSTEMTIME, to: &SYSTEMTIME) -> Option<i32> {
    let ticks = |t: &SYSTEMTIME| {
        let mut f = FILETIME::default();
        unsafe { SystemTimeToFileTime(t, &mut f) }.ok()?;
        Some(((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64)
    };
    // 100 ns each; rounded, the two readings are not of the same instant.
    Some(((ticks(to)? - ticks(from)?) as f64 / 6e8).round() as i32)
}

fn zones() -> &'static [DYNAMIC_TIME_ZONE_INFORMATION] {
    static ZONES: OnceLock<Vec<DYNAMIC_TIME_ZONE_INFORMATION>> = OnceLock::new();
    ZONES.get_or_init(|| {
        let mut out = Vec::new();
        let mut info = DYNAMIC_TIME_ZONE_INFORMATION::default();
        while unsafe { EnumDynamicTimeZoneInformation(out.len() as u32, &mut info) } == 0 {
            out.push(info);
        }
        out
    })
}

fn key(info: &DYNAMIC_TIME_ZONE_INFORMATION) -> String {
    let name = &info.TimeZoneKeyName;
    let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..end])
}

/// How long until the next minute starts.
pub fn until_next_minute() -> Duration {
    let st = unsafe { GetLocalTime() };
    let into = Duration::from_millis(st.wSecond as u64 * 1000 + st.wMilliseconds as u64);
    Duration::from_secs(60).saturating_sub(into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_are_found() {
        assert_eq!(zone_offset("Tokyo Standard Time"), Some(9 * 60));
        assert_eq!(zone_offset("No Such Time"), None);
        assert_eq!(zone_offset(&local_zone()), Some(local_offset()));
    }
}
