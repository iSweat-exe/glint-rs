// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Window regions: where a window shows and takes clicks.

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreatePolygonRgn, CreateRectRgn, DeleteObject, HRGN, RGN_OR, SetWindowRgn, WINDING,
};

/// Rectangles with continuous corners of the given radius (`glint_geometry::corner`),
/// in window coordinates (physical px), joined.
pub fn region(parts: &[(RECT, i32)]) -> HRGN {
    unsafe {
        let region = CreateRectRgn(0, 0, 0, 0);
        for (r, radius) in parts {
            let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
            let points: Vec<POINT> =
                glint_geometry::corner::polygon(r.left as f32, r.top as f32, w, h, *radius as f32)
                    .into_iter()
                    .map(|(x, y)| POINT {
                        x: x.round() as i32,
                        y: y.round() as i32,
                    })
                    .collect();
            let part = CreatePolygonRgn(&points, WINDING);
            CombineRgn(Some(region), Some(region), Some(part), RGN_OR);
            let _ = DeleteObject(part.into());
        }
        region
    }
}

/// Sets a window's region (the system owns it once set; freed here on failure).
pub fn set_region(hwnd: HWND, region: HRGN) {
    unsafe {
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
        }
    }
}
