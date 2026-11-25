// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Fallback backend: `BitBlt` of the screen under the dock, with the dock
//! window excluded from capture (`WDA_EXCLUDEFROMCAPTURE`). Sees every window
//! behind the dock, but hides the dock from screenshots and recordings.

use super::Backend;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, HBITMAP, HDC, ReleaseDC, SRCCOPY,
    SelectObject,
};

struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    w: i32,
    h: i32,
}

impl Surface {
    unsafe fn new(screen: HDC, w: i32, h: i32) -> Option<Self> {
        unsafe {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let dc = CreateCompatibleDC(Some(screen));
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            SelectObject(dc, bmp.into());
            Some(Self {
                dc,
                bmp,
                bits: bits as *mut u8,
                w,
                h,
            })
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bmp.into());
        }
    }
}

pub struct ScreenCapture {
    screen: HDC,
    surface: Option<Surface>,
}

impl ScreenCapture {
    pub fn new() -> Result<Self, String> {
        crate::windows_pair::exclude_ours_from_capture(true)
            .map_err(|e| format!("cannot exclude the dock from capture: {e}"))?;
        Ok(Self {
            screen: unsafe { GetDC(None) },
            surface: None,
        })
    }
}

impl Backend for ScreenCapture {
    fn name(&self) -> &'static str {
        "screen"
    }

    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if self.surface.as_ref().is_none_or(|s| s.w != w || s.h != h) {
            self.surface = unsafe { Surface::new(self.screen, w, h) };
        }
        let Some(s) = self.surface.as_ref() else {
            return false;
        };
        unsafe {
            if BitBlt(s.dc, 0, 0, w, h, Some(self.screen), r.left, r.top, SRCCOPY).is_err() {
                return false;
            }
            let _ = GdiFlush();
            out.clear();
            out.extend_from_slice(std::slice::from_raw_parts(s.bits, (w * h * 4) as usize));
        }
        true
    }
}

impl Drop for ScreenCapture {
    fn drop(&mut self) {
        self.surface = None;
        unsafe {
            ReleaseDC(None, self.screen);
        }
        let _ = crate::windows_pair::exclude_ours_from_capture(false);
    }
}
