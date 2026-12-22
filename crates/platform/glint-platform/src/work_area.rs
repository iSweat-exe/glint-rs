// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The work area (where maximized windows go), set by Glint itself.
//!
//! With Windows' taskbar hidden, it is the whole screen but Glint's bars.
//! Auto-hiding the taskbar would not do: apps leave a couple of pixels free
//! along its edge, where the wallpaper shows. With the taskbar shown, the app
//! bars do the work and this only makes sure their strips are kept.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_SETWORKAREA, SPIF_SENDCHANGE, SystemParametersInfoW,
};

use crate::monitor::{Monitor, monitors};

/// A strip of a screen kept free: at its top (else its bottom), screen px.
pub type Strip = (bool, RECT);

/// The dock's and the top bar's.
static STRIPS: Mutex<[Option<Strip>; 2]> = Mutex::new([None; 2]);

/// The taskbar was hidden at the last call.
static WAS_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Keeps a strip free (`index`: 0 the dock, 1 the top bar), or none. Applied
/// within half a second.
pub fn keep_free(index: usize, strip: Option<Strip>) {
    if let Some(s) = STRIPS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_mut(index)
    {
        *s = strip;
    }
}

/// `base` without the strips of the screen `screen`.
fn without(screen: RECT, base: RECT, strips: &[Option<Strip>]) -> RECT {
    let mut work = base;
    for (top, strip) in strips.iter().flatten() {
        let x = (strip.left + strip.right) / 2;
        let y = (strip.top + strip.bottom) / 2;
        if x < screen.left || x >= screen.right || y < screen.top || y >= screen.bottom {
            continue;
        }
        if *top {
            work.top = work.top.max(strip.bottom);
        } else {
            work.bottom = work.bottom.min(strip.top);
        }
    }
    work
}

fn same(a: RECT, b: RECT) -> bool {
    (a.left, a.top, a.right, a.bottom) == (b.left, b.top, b.right, b.bottom)
}

fn set(mut work: RECT) {
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some((&raw mut work).cast()),
            SPIF_SENDCHANGE,
        );
    }
}

/// The work areas as they were, one screen a line.
fn write(file: &Path, screens: &[Monitor]) -> std::io::Result<()> {
    let text: String = screens
        .iter()
        .map(|m| {
            let w = m.work;
            format!("{} {} {} {}\n", w.left, w.top, w.right, w.bottom)
        })
        .collect();
    std::fs::write(file, text)
}

fn read(text: &str) -> Vec<RECT> {
    text.lines()
        .filter_map(|line| {
            let mut n = line.split_whitespace().map(|v| v.parse::<i32>().ok());
            Some(RECT {
                left: n.next()??,
                top: n.next()??,
                right: n.next()??,
                bottom: n.next()??,
            })
        })
        .collect()
}

/// Applies what is wanted. `file` remembers the areas as they were.
pub(crate) fn apply(taskbar_hidden: bool, file: &Path) {
    let strips = *STRIPS.lock().unwrap_or_else(|e| e.into_inner());
    // The taskbar is back: so is its share of the screen.
    let came_back = WAS_HIDDEN.swap(taskbar_hidden, Ordering::SeqCst) && !taskbar_hidden;
    if came_back {
        restore(file);
    }
    if !taskbar_hidden && strips.iter().all(Option::is_none) {
        restore(file);
        return;
    }
    let screens = monitors();
    for m in &screens {
        let base = if taskbar_hidden { m.rect } else { m.work };
        let wanted = without(m.rect, base, &strips);
        if same(wanted, m.work) {
            continue;
        }
        // Without the way back, nothing is touched.
        if !file.exists() && write(file, &screens).is_err() {
            return;
        }
        set(wanted);
    }
}

/// Puts the work areas back.
pub(crate) fn restore(file: &Path) {
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    for work in read(&text) {
        // A screen still there.
        if monitors()
            .iter()
            .any(|m| work.left >= m.rect.left && work.right <= m.rect.right)
        {
            set(work);
        }
    }
    let _ = std::fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn the_strips_of_a_screen_are_taken_from_it_alone() {
        let screen = rect(0, 0, 1920, 1080);
        let strips = [
            Some((false, rect(0, 990, 1920, 1080))),
            Some((true, rect(0, 0, 1920, 30))),
        ];
        let work = without(screen, screen, &strips);
        assert!(same(work, rect(0, 30, 1920, 990)));
        let other = rect(1920, 0, 3840, 1080);
        assert!(same(without(other, other, &strips), other));
    }

    #[test]
    fn areas_written_are_read_back() {
        let got = read("0 0 1920 1032\nnonsense\n-1920 0 0 1080\n");
        assert_eq!(got.len(), 2);
        assert!(same(got[1], rect(-1920, 0, 0, 1080)));
    }
}
