// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! When the frame being made now will be on screen: the next vblank of the
//! DWM composition. The UI and the glass both evaluate the dock's `Slide`
//! there, so two windows presented apart still show the same instant.

use std::time::Instant;

/// The next vblank.
pub fn next_vblank() -> Instant {
    use std::time::Duration;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

    let now = Instant::now();
    let mut info = DWM_TIMING_INFO {
        cbSize: size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    // Windows 8.1+: the HWND must be null (timing of the whole composition).
    if unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) }.is_err() {
        return now;
    }
    let (mut qpc, mut freq) = (0i64, 0i64);
    unsafe {
        if QueryPerformanceCounter(&mut qpc).is_err()
            || QueryPerformanceFrequency(&mut freq).is_err()
        {
            return now;
        }
    }
    let period = info.qpcRefreshPeriod as i64;
    if freq <= 0 || period <= 0 {
        return now;
    }
    match vblank_after(info.qpcVBlank as i64, period, qpc) {
        Some(next) => now + Duration::from_secs_f64((next - qpc) as f64 / freq as f64),
        None => now,
    }
}

/// Waits for the screen's next picture (blocking: not on the interface's
/// thread).
pub fn wait_vblank() {
    use windows::Win32::Graphics::Dwm::DwmFlush;
    // SAFETY: takes nothing, only waits.
    if unsafe { DwmFlush() }.is_err() {
        std::thread::sleep(refresh_period());
    }
}

/// How long the screen shows a frame (the composition's refresh period), 60 Hz
/// when Windows does not say.
pub fn refresh_period() -> std::time::Duration {
    use std::time::Duration;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};

    let fallback = Duration::from_micros(16_667);
    let mut info = DWM_TIMING_INFO {
        cbSize: size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    if unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) }.is_err() {
        return fallback;
    }
    let rate = info.rateRefresh;
    let (num, den) = (rate.uiNumerator, rate.uiDenominator);
    if num == 0 || den == 0 {
        return fallback;
    }
    let period = Duration::from_secs_f64(f64::from(den) / f64::from(num));
    // Anything else is not a screen's.
    period.clamp(Duration::from_millis(2), Duration::from_millis(50))
}

/// The first vblank strictly after `now`, given one vblank and the period
/// (QPC ticks).
fn vblank_after(vblank: i64, period: i64, now: i64) -> Option<i64> {
    if period <= 0 {
        return None;
    }
    if vblank > now {
        // DWM reports the next one already, or one a few periods ahead.
        let back = (vblank - now - 1) / period;
        return Some(vblank - back * period);
    }
    Some(vblank + ((now - vblank) / period + 1) * period)
}

#[cfg(test)]
mod tests {
    use super::vblank_after;

    #[test]
    fn next_vblank_after_a_past_one() {
        assert_eq!(vblank_after(1000, 100, 1000), Some(1100));
        assert_eq!(vblank_after(1000, 100, 1050), Some(1100));
        assert_eq!(vblank_after(1000, 100, 1100), Some(1200));
        assert_eq!(vblank_after(1000, 100, 1399), Some(1400));
    }

    #[test]
    fn next_vblank_when_dwm_reports_a_future_one() {
        assert_eq!(vblank_after(1100, 100, 1050), Some(1100));
        assert_eq!(vblank_after(1300, 100, 1050), Some(1100));
    }

    #[test]
    fn no_period_no_answer() {
        assert_eq!(vblank_after(1000, 0, 1050), None);
    }
}
