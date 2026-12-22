// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! An app's windows, and their live previews drawn by DWM in a window of
//! Glint's.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION,
    DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE, DWMWA_EXTENDED_FRAME_BOUNDS,
    DwmGetWindowAttribute, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail,
    DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowPlacement, GetWindowRect, GetWindowTextW, IsIconic, PostMessageW, SW_RESTORE,
    SetForegroundWindow, ShowWindow, WINDOWPLACEMENT, WM_CLOSE,
};

use crate::App;
use crate::running::all_windows;

#[derive(Clone, Debug, PartialEq)]
pub struct AppWindow {
    /// Its handle.
    pub id: isize,
    pub title: String,
    pub width: i32,
    pub height: i32,
}

/// Smaller windows (launchers' helpers, overlays) have nothing to show.
const MIN: (i32, i32) = (120, 80);

/// The app's windows, the front one first.
pub fn windows_of(app: &App) -> Vec<AppWindow> {
    all_windows()
        .into_iter()
        .filter(|(_, key)| app.matches.contains(key))
        .map(|(h, _)| {
            let (width, height) = frame_size(h);
            let mut buf = [0u16; 256];
            let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
            AppWindow {
                id: h.0 as isize,
                title: String::from_utf16_lossy(&buf[..n]),
                width,
                height,
            }
        })
        .filter(|w| w.width >= MIN.0 && w.height >= MIN.1)
        .collect()
}

/// The visible frame; of a minimized window, the one it will have again.
fn frame_size(h: HWND) -> (i32, i32) {
    unsafe {
        if IsIconic(h).as_bool() {
            let mut p = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(h, &mut p).is_ok() {
                let r = p.rcNormalPosition;
                return (r.right - r.left, r.bottom - r.top);
            }
        }
        let mut r = RECT::default();
        let _ = DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        );
        (r.right - r.left, r.bottom - r.top)
    }
}

fn hwnd(id: isize) -> HWND {
    HWND(id as *mut _)
}

/// Brings a window to the front.
pub fn focus_window(id: isize) {
    std::thread::spawn(move || unsafe {
        let h = hwnd(id);
        if IsIconic(h).as_bool() {
            if glint_genie::restore(id) {
                return;
            }
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    });
}

/// Asks a window to close (it may ask to save).
pub fn close_window(id: isize) {
    let _ = unsafe { PostMessageW(Some(hwnd(id)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

/// A window drawn live in another one, until dropped.
pub struct Preview {
    thumbnail: isize,
    /// The window it is drawn in.
    target: isize,
    /// Where it was last put (px from that window's corner).
    at: Option<RECT>,
}

impl Preview {
    /// `source` drawn in `target`, a window of this process.
    pub fn new(target: isize, source: isize) -> Option<Self> {
        let thumbnail = unsafe { DwmRegisterThumbnail(hwnd(target), hwnd(source)) }
            .map_err(|e| log::debug!("preview: {e}"))
            .ok()?;
        Some(Self {
            thumbnail,
            target,
            at: None,
        })
    }

    /// Shows it in a slot (px of the target's client area): whole, centred,
    /// never enlarged.
    pub fn place(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        // DWM counts from the window's corner, and a window of GPUI's has an
        // invisible border before its client area.
        let (dx, dy) = client_inset(hwnd(self.target));
        let slot = RECT {
            left: left + dx,
            top: top + dy,
            right: right + dx,
            bottom: bottom + dy,
        };
        if self.at == Some(slot) {
            return;
        }
        self.at = Some(slot);
        let source = unsafe { DwmQueryThumbnailSourceSize(self.thumbnail) }.unwrap_or(SIZE {
            cx: right - left,
            cy: bottom - top,
        });
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_VISIBLE
                | DWM_TNP_OPACITY
                | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: fit(slot, source),
            fVisible: true.into(),
            opacity: 255,
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        if let Err(e) = unsafe { DwmUpdateThumbnailProperties(self.thumbnail, &properties) } {
            log::debug!("preview: {e}");
        }
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        let _ = unsafe { DwmUnregisterThumbnail(self.thumbnail) };
    }
}

/// From the window's corner to its client area's.
fn client_inset(window: HWND) -> (i32, i32) {
    let mut frame = RECT::default();
    let mut client = POINT::default();
    let read = unsafe {
        GetWindowRect(window, &mut frame).is_ok() && ClientToScreen(window, &mut client).as_bool()
    };
    if read {
        (client.x - frame.left, client.y - frame.top)
    } else {
        (0, 0)
    }
}

fn fit(slot: RECT, source: SIZE) -> RECT {
    let (w, h) = (
        f64::from(slot.right - slot.left),
        f64::from(slot.bottom - slot.top),
    );
    if source.cx <= 0 || source.cy <= 0 || w <= 0.0 || h <= 0.0 {
        return slot;
    }
    let k = (w / f64::from(source.cx))
        .min(h / f64::from(source.cy))
        .min(1.0);
    let (tw, th) = (
        (f64::from(source.cx) * k).round() as i32,
        (f64::from(source.cy) * k).round() as i32,
    );
    let left = slot.left + (w as i32 - tw) / 2;
    let top = slot.top + (h as i32 - th) / 2;
    RECT {
        left,
        top,
        right: left + tw,
        bottom: top + th,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_fit_centred_and_are_never_enlarged() {
        let slot = RECT {
            left: 10,
            top: 20,
            right: 210,
            bottom: 120,
        };
        let r = fit(slot, SIZE { cx: 1920, cy: 1080 });
        assert_eq!((r.right - r.left, r.bottom - r.top), (178, 100));
        assert_eq!((r.left, r.top), (21, 20));
        let r = fit(slot, SIZE { cx: 50, cy: 40 });
        assert_eq!((r.left, r.top, r.right, r.bottom), (85, 50, 135, 90));
    }
}
