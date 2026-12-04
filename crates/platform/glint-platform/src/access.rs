// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the user asked Windows for, to see and move less: a contrast theme,
//! no transparency effects, no animation effects (Settings › Accessibility).

use std::mem::size_of;

use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};

use crate::input::animations_enabled;
use crate::registry;

/// The colours of a contrast theme, `0xRRGGBB` (the system's `Canvas`,
/// `CanvasText`, `Highlight`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub window: u32,
    pub window_text: u32,
    pub highlight: u32,
    pub highlight_text: u32,
    pub button_face: u32,
    pub button_text: u32,
    pub gray_text: u32,
}

/// The settings that ask for less.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Access {
    /// A contrast theme is on: its colours.
    pub contrast: Option<Palette>,
    /// "Transparency effects" (on when Windows does not say).
    pub transparency: bool,
    /// "Animation effects" (on when Windows does not say).
    pub animations: bool,
}

impl Default for Access {
    fn default() -> Self {
        Self {
            contrast: None,
            transparency: true,
            animations: true,
        }
    }
}

const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// `COLORREF` (0x00BBGGRR) to 0xRRGGBB.
fn rgb(c: u32) -> u32 {
    ((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff)
}

fn sys(index: SYS_COLOR_INDEX) -> u32 {
    rgb(unsafe { GetSysColor(index) })
}

/// The contrast theme in use, if any.
fn contrast() -> Option<Palette> {
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(&mut hc as *mut HIGHCONTRASTW as *mut _),
            Default::default(),
        )
    }
    .ok()?;
    (hc.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0).then(|| Palette {
        window: sys(COLOR_WINDOW),
        window_text: sys(COLOR_WINDOWTEXT),
        highlight: sys(COLOR_HIGHLIGHT),
        highlight_text: sys(COLOR_HIGHLIGHTTEXT),
        button_face: sys(COLOR_BTNFACE),
        button_text: sys(COLOR_BTNTEXT),
        gray_text: sys(COLOR_GRAYTEXT),
    })
}

/// What the user asked for now.
pub fn read() -> Access {
    Access {
        contrast: contrast(),
        // 0: off; missing: on.
        transparency: registry::dword(PERSONALIZE, "EnableTransparency") != Some(0),
        animations: animations_enabled(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorrefs_become_rgb() {
        assert_eq!(rgb(0x00_33_22_11), 0x11_22_33);
        assert_eq!(rgb(0x00_ff_00_00), 0x00_00_ff);
    }

    #[test]
    fn windows_answers() {
        // Whatever this PC has set: it reads without failing.
        let a = read();
        if let Some(p) = a.contrast {
            assert!(p.window <= 0xff_ff_ff);
        }
    }
}
