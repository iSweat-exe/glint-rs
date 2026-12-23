// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The local time, and other time zones'.

use std::sync::OnceLock;
use std::time::Duration;

use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::{GetTimeFormatEx, TIME_NOSECONDS};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Time::{
    DYNAMIC_TIME_ZONE_INFORMATION, EnumDynamicTimeZoneInformation, GetDynamicTimeZoneInformation,
    SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx, TzSpecificLocalTimeToSystemTime,
};
use windows::core::PCWSTR;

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

/// Days since 1970-01-01 of a date (Howard Hinnant's algorithm).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date (year, month, day) that many days after 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, doy - (153 * mp + 2) / 5 + 1)
}

/// Milliseconds since 1970 (UTC).
pub fn unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// The local time of an instant: (year, month, day, hour, minute, second).
pub fn local_of(unix_ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    let secs = unix_ms.div_euclid(1000);
    let utc = systemtime(secs);
    let mut there = SYSTEMTIME::default();
    let ok = unsafe { SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut there) };
    let t = if ok.is_ok() { there } else { utc };
    (
        t.wYear.into(),
        t.wMonth.into(),
        t.wDay.into(),
        t.wHour.into(),
        t.wMinute.into(),
        t.wSecond.into(),
    )
}

/// The instant (ms since 1970) of a local time.
pub fn unix_of_local(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 {
    let naive = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s;
    let local = systemtime(naive);
    let mut utc = SYSTEMTIME::default();
    let secs = match unsafe { TzSpecificLocalTimeToSystemTime(None, &local, &mut utc) } {
        Ok(()) => {
            days_from_civil(utc.wYear.into(), utc.wMonth.into(), utc.wDay.into()) * 86_400
                + i64::from(utc.wHour) * 3600
                + i64::from(utc.wMinute) * 60
                + i64::from(utc.wSecond)
        }
        Err(_) => naive,
    };
    secs * 1000
}

fn systemtime(secs: i64) -> SYSTEMTIME {
    let (days, s) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil_from_days(days);
    SYSTEMTIME {
        wYear: y as u16,
        wMonth: m as u16,
        wDay: d as u16,
        wHour: (s / 3600) as u16,
        wMinute: (s / 60 % 60) as u16,
        wSecond: (s % 60) as u16,
        ..Default::default()
    }
}

/// The local time without seconds, as the user's settings write it (12 or 24
/// hours).
pub fn local_time_text() -> String {
    let mut buf = [0u16; 64];
    let len = unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            TIME_NOSECONDS,
            None,
            PCWSTR::null(),
            Some(&mut buf),
        )
    };
    String::from_utf16_lossy(&buf[..(len.max(1) - 1) as usize])
}

/// The days of a month (1..=12).
pub fn days_in(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The weekday of a month's 1st, 0 = Monday (Zeller's, Gregorian).
pub fn first_weekday(year: i32, month: u32) -> u32 {
    let (y, m) = if month < 3 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let h = (1 + (13 * (m as i32 + 1)) / 5 + y + y / 4 - y / 100 + y / 400) % 7;
    // h: 0 = Saturday.
    ((h + 5) % 7) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_go_both_ways() {
        for d in [-1000, 0, 19000, 20410] {
            let (y, m, dd) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, dd), d);
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
    }

    #[test]
    fn local_times_go_both_ways() {
        let ms = 1_790_000_000_000;
        let (y, mo, d, h, mi, s) = local_of(ms);
        assert_eq!(unix_of_local(y, mo, d, h, mi, s), ms);
    }

    #[test]
    fn zones_are_found() {
        assert_eq!(zone_offset("Tokyo Standard Time"), Some(9 * 60));
        assert_eq!(zone_offset("No Such Time"), None);
        assert_eq!(zone_offset(&local_zone()), Some(local_offset()));
    }
}
