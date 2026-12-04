// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Icons: the shell's (`IShellItemImageFactory`, what Explorer shows), or the
//! app's window's. `loader.rs` says when they are extracted.

use image::imageops::FilterType;
use windows::Win32::Foundation::{LPARAM, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::UI::Shell::{
    ExtractIconExW, IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
    SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GCLP_HICON, GCLP_HICONSM, GetClassLongPtrW, GetIconInfo, HICON, ICON_BIG, ICON_SMALL2,
    ICONINFO, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_GETICON,
};
use windows::core::PCWSTR;

use crate::running::window_of_path;
use crate::wide;

/// The bar's icons: magnified to twice their size on a high-DPI screen, they
/// stay sharp.
const BAR_SIZE: u32 = 256;
/// The largest the shell gives without its 256 px images, all of which it
/// keeps in this process for good (256 KB each).
const SMALL: u32 = 48;

/// An icon: premultiplied BGRA pixels, top-down.
pub struct AppIcon {
    width: u32,
    height: u32,
    bgra: Vec<u8>,
    /// A larger one may exist.
    small: bool,
}

impl AppIcon {
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// It was asked for small: a larger one may exist.
    pub fn is_small(&self) -> bool {
        self.small
    }

    /// The icon scaled down to fit `size` px (never up), filtered, with
    /// straight alpha: its width, height and BGRA pixels.
    pub fn scaled(&self, size: u32) -> (u32, u32, Vec<u8>) {
        let icon = self.shrunk(size);
        let mut bgra = icon.bgra;
        for p in bgra.as_chunks_mut::<4>().0 {
            let a = u32::from(p[3]);
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        (icon.width, icon.height, bgra)
    }

    /// Filtered with premultiplied alpha: no dark fringe around the icon.
    fn shrunk(&self, size: u32) -> AppIcon {
        let longest = self.width.max(self.height).max(1);
        if size >= longest {
            return AppIcon {
                bgra: self.bgra.clone(),
                ..*self
            };
        }
        let fit = |v: u32| ((v * size + longest / 2) / longest).max(1);
        let (width, height) = (fit(self.width), fit(self.height));
        let bgra = image::RgbaImage::from_raw(self.width, self.height, self.bgra.clone())
            .map(|i| image::imageops::resize(&i, width, height, FilterType::CatmullRom))
            .map(image::RgbaImage::into_raw)
            .unwrap_or_default();
        // The filter overshoots at sharp edges: a colour cannot be above its
        // alpha once premultiplied, and would turn to white un-premultiplied.
        let mut bgra = bgra;
        for p in bgra.as_chunks_mut::<4>().0 {
            let a = p[3];
            for c in &mut p[..3] {
                *c = (*c).min(a);
            }
        }
        AppIcon {
            width,
            height,
            bgra,
            small: self.small,
        }
    }

    /// The shell's bitmaps have straight alpha (their colours go up to 255
    /// where the pixel is half see-through): premultiplied here, as the rest
    /// expects. Taken as premultiplied, edges came out brighter, up to white.
    fn premultiply(&mut self) {
        for p in self.bgra.as_chunks_mut::<4>().0 {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
    }

    /// A bitmap without alpha has it at 0 everywhere: opaque, then.
    fn make_visible(&mut self) {
        let pixels = self.bgra.as_chunks_mut::<4>().0;
        if pixels.iter().all(|p| p[3] == 0) && pixels.iter().any(|p| p[..3] != [0; 3]) {
            for p in pixels {
                p[3] = 255;
            }
        }
    }

    /// An old exe may only carry a 32 or 48 px icon: the shell then centres
    /// it in the 256 px canvas, a tiny glyph in a big tile. A canvas that
    /// empty is cropped to its content, with the usual 6 % icon margin.
    fn cropped(self) -> AppIcon {
        const TINY: f32 = 0.4;
        let (w, h) = (self.width, self.height);
        // The shell draws a thin frame around some of them: nothing between
        // the frame and the middle.
        let from_edge = |x: u32, y: u32| x.min(y).min(w - 1 - x).min(h - 1 - y);
        let (outer, inner) = (w.min(h) / 24, w.min(h) / 4);
        let framed = self
            .bgra
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .all(|(i, p)| {
                let edge = from_edge(i as u32 % w, i as u32 / w);
                edge < outer || edge >= inner || p[3] <= 8
            });
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (i, p) in self.bgra.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i as u32 % w, i as u32 / w);
            if p[3] > 8 && (!framed || from_edge(x, y) >= inner) {
                (x0, y0) = (x0.min(x), y0.min(y));
                (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return self;
        }
        let extent = (x1 - x0).max(y1 - y0);
        if extent as f32 >= w.min(h) as f32 * TINY {
            return self;
        }
        let side = ((extent as f32 * 1.12).round() as u32).clamp(1, w.min(h));
        let left = ((x0 + x1) / 2).saturating_sub(side / 2).min(w - side);
        let top = ((y0 + y1) / 2).saturating_sub(side / 2).min(h - side);
        let mut bgra = Vec::with_capacity((side * side * 4) as usize);
        for y in top..top + side {
            let from = ((y * w + left) * 4) as usize;
            bgra.extend_from_slice(&self.bgra[from..from + (side * 4) as usize]);
        }
        AppIcon {
            width: side,
            height: side,
            bgra,
            small: self.small,
        }
    }
}

/// The app's icon to draw at `px` (device px), from the first source that
/// has one. On the loader's thread.
pub(crate) fn extract(path: &str, px: u32) -> Option<AppIcon> {
    // The shell draws a generic picture for an exe that carries no icon: the
    // app's window often has one.
    if is_exe(path) && !has_own_icon(path) {
        return from_window(path).or_else(|| from_shell(path, px));
    }
    from_shell(path, px).or_else(|| from_window(path))
}

fn is_exe(path: &str) -> bool {
    path.to_lowercase().ends_with(".exe")
}

/// The exe carries at least one icon.
fn has_own_icon(path: &str) -> bool {
    let path = wide(path);
    unsafe { ExtractIconExW(PCWSTR(path.as_ptr()), -1, None, None, 0) > 0 }
}

/// The shell's icon of a file or `shell:AppsFolder` entry.
fn from_shell(path: &str, px: u32) -> Option<AppIcon> {
    let small = px <= SMALL;
    let size = if small { SMALL } else { BAR_SIZE } as i32;
    unsafe {
        let w = wide(path);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok()?;
        let hbmp = factory
            .GetImage(
                SIZE { cx: size, cy: size },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?;
        let bgra = bitmap_bgra(hbmp);
        let _ = DeleteObject(hbmp.into());
        let (width, height, bgra) = bgra?;
        let mut icon = AppIcon {
            width,
            height,
            bgra,
            small,
        };
        icon.make_visible();
        icon.premultiply();
        Some(icon.cropped())
    }
}

/// The icon of the app's open window (its title bar's, the taskbar's).
fn from_window(path: &str) -> Option<AppIcon> {
    let hwnd = window_of_path(path)?;
    let sent = |kind: u32| {
        let mut icon = 0usize;
        // A window that does not answer is not waited for.
        unsafe {
            SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(kind as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                200,
                Some(&mut icon),
            )
        };
        icon
    };
    let class = |index| unsafe { GetClassLongPtrW(hwnd, index) };
    let icon = [
        sent(ICON_BIG),
        class(GCLP_HICON),
        sent(ICON_SMALL2),
        class(GCLP_HICONSM),
    ]
    .into_iter()
    .find(|icon| *icon != 0)?;
    // Still the window's: not destroyed here.
    from_hicon(HICON(icon as *mut _))
}

fn from_hicon(icon: HICON) -> Option<AppIcon> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let bgra = bitmap_bgra(info.hbmColor);
        let mask = bitmap_bgra(info.hbmMask);
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        let (width, height, bgra) = bgra?;
        let mut icon = AppIcon {
            width,
            height,
            bgra,
            small: false,
        };
        let pixels = icon.bgra.as_chunks_mut::<4>().0;
        if pixels.iter().all(|p| p[3] == 0) {
            // No alpha (old icons): what the mask leaves white is see-through.
            let mask = mask.map(|m| m.2).unwrap_or_default();
            let mask = mask.as_chunks::<4>().0;
            for (i, p) in pixels.iter_mut().enumerate() {
                if mask.get(i).is_some_and(|m| m[0] != 0) {
                    *p = [0; 4];
                } else {
                    p[3] = 255;
                }
            }
        } else {
            // Icons have straight alpha.
            for p in pixels {
                let a = u32::from(p[3]);
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * a + 127) / 255) as u8;
                }
            }
        }
        Some(icon)
    }
}

/// The bitmap's pixels as BGRA, as the bitmap holds them.
unsafe fn bitmap_bgra(hbmp: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(
            hbmp.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as _),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            dc,
            hbmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as _),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        Some((w as u32, h as u32, buf))
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

    use super::*;
    use crate::START;
    use crate::installed::list_installed;

    /// A canvas of `size` px with an opaque white square of `content` px in
    /// its middle.
    fn icon(size: u32, content: u32) -> AppIcon {
        let from = (size - content) / 2;
        let inside = |v: u32| v >= from && v < from + content;
        let bgra = (0..size * size)
            .flat_map(|i| {
                let on = inside(i % size) && inside(i / size);
                [if on { 255 } else { 0 }; 4]
            })
            .collect();
        AppIcon {
            width: size,
            height: size,
            bgra,
            small: false,
        }
    }

    #[test]
    fn a_tiny_icon_is_cropped_out_of_its_canvas() {
        assert_eq!(icon(256, 32).cropped().size(), (36, 36));
        assert_eq!(icon(256, 200).cropped().size(), (256, 256));
        assert_eq!(icon(256, 0).cropped().size(), (256, 256));
    }

    #[test]
    fn the_frame_around_a_tiny_icon_goes_too() {
        let mut framed = icon(256, 32);
        for (i, p) in framed.bgra.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i as u32 % 256, i as u32 / 256);
            if x.min(y) == 0 || x.max(y) == 255 {
                *p = [255; 4];
            }
        }
        assert_eq!(framed.cropped().size(), (36, 36));
    }

    #[test]
    fn icons_shrink_and_never_grow() {
        let (w, h, px) = icon(256, 256).scaled(64);
        assert_eq!((w, h, px.len()), (64, 64, 64 * 64 * 4));
        assert_eq!(icon(48, 48).scaled(256).0, 48);
    }

    #[test]
    fn the_shells_straight_alpha_is_premultiplied() {
        // A dark tile's edge: colour 30, half see-through, from the shell.
        let mut tile = AppIcon {
            width: 1,
            height: 1,
            bgra: vec![30, 30, 30, 128],
            small: true,
        };
        tile.premultiply();
        assert_eq!(tile.bgra, [15, 15, 15, 128]);
        // Back to straight for drawing: the colour it started with.
        assert_eq!(tile.scaled(1).2, [30, 30, 30, 128]);
    }

    #[test]
    fn edges_have_no_dark_fringe() {
        let (_, _, px) = icon(256, 130).scaled(64);
        for p in px.as_chunks::<4>().0.iter().filter(|p| p[3] > 16) {
            assert!(p[0] > 240, "{p:?}");
        }
    }

    /// What the shell gives on this PC: `cargo test -p glint-apps -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads the apps of this PC"]
    fn icons_of_this_pc() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let mut apps = crate::running_unpinned(&crate::running_now(), &[]);
        apps.extend(crate::default_pins());
        let running = apps.len();
        apps.extend(list_installed());
        for (i, app) in apps.iter().enumerate().filter(|(_, a)| a.path != START) {
            let start = std::time::Instant::now();
            let icon = extract(&app.path, BAR_SIZE).map(|i| i.size());
            if i < running || icon.is_none() {
                println!("{:?} {:?} {} {}", icon, start.elapsed(), app.name, app.path);
            }
        }
        println!("{} apps", apps.len());
    }
}
