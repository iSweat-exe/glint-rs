// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Screens.

use windows::Win32::Foundation::{LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint,
};
use windows::core::BOOL;

#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub handle: isize,
    /// Full monitor rectangle, physical pixels.
    pub rect: RECT,
    /// Work area (monitor minus a visible taskbar), physical pixels.
    pub work: RECT,
}

fn monitor_info(h: HMONITOR) -> Option<Monitor> {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(h, &mut mi) }
        .as_bool()
        .then_some(Monitor {
            handle: h.0 as isize,
            rect: mi.rcMonitor,
            work: mi.rcWork,
        })
}

/// Monitor by handle; `None` if it was unplugged.
pub fn monitor_by_handle(handle: isize) -> Option<Monitor> {
    if handle == 0 {
        return None;
    }
    monitor_info(HMONITOR(handle as *mut core::ffi::c_void))
}

/// Monitor under a screen point (the nearest one if the point is off-screen).
pub fn monitor_at(x: i32, y: i32) -> Option<Monitor> {
    monitor_info(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
}

/// Every screen.
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(h: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        // The vector below, alive while Windows calls.
        let out = unsafe { &mut *(out.0 as *mut Vec<Monitor>) };
        out.extend(monitor_info(h));
        true.into()
    }
    let mut out: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut out as isize));
    }
    out
}
