//! Small Win32 helpers (a subset of src-tauri/src/win.rs, plus what the
//! dock needs to read its own window).

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint,
};
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos, GetWindowRect};

/// Converts a raw handle (as stored in `isize`, which is `Send`) back to an HWND.
pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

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

/// The client area of a window, screen coordinates (physical px).
pub fn client_rect(hwnd: HWND) -> Option<RECT> {
    let mut rc = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetClientRect(hwnd, &mut rc).ok()?;
        ClientToScreen(hwnd, &mut origin).ok().ok()?;
    }
    Some(RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x + rc.right - rc.left,
        bottom: origin.y + rc.bottom - rc.top,
    })
}

pub fn window_rect(hwnd: HWND) -> Option<RECT> {
    let mut rc = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rc) }.ok()?;
    Some(rc)
}

pub fn cursor() -> Option<POINT> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok()?;
    Some(p)
}

pub fn contains(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}
