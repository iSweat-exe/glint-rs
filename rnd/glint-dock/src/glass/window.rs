//! The glass window: a top-level window of its own, right under the dock's
//! GPUI window, holding only the DirectComposition visual of `native.rs`.
//!
//! Why a window: GPUI composes its window with
//! `CreateTargetForHwnd(hwnd, topmost = false)`, the very target the Tauri
//! app put its glass on (under WebView2). A window has one target per
//! `topmost` value, and the other one (`true`) would draw the glass *over*
//! the UI. A child window under GPUI's content is no answer either: DWM clips
//! sibling children by each other's whole rectangle. Two top-level windows
//! are blended by DWM like any two windows, transparent pixels included.
//!
//! Keeping them together:
//! - order: the dock window is *owned* by this one, so Windows keeps it right
//!   above, whatever gets activated or raised (no z-order bookkeeping);
//! - place: `place` puts this window on the dock's client area (physical
//!   px), done whenever the dock moves (rare: it is anchored to a screen);
//! - motion: nothing moves windows during a slide. Both draw the same `Slide`
//!   for the same vblank (`slide.rs`).
//!
//! The window never takes the mouse or the focus (`HTTRANSPARENT`,
//! `MA_NOACTIVATE`, `WS_EX_NOACTIVATE`): it is always fully under the dock
//! window anyway.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_HWNDPARENT, HTTRANSPARENT, MA_NOACTIVATE,
    RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSEXW, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

pub struct GlassWindow {
    hwnd: HWND,
    /// The window `own` made ours: given back before this one is destroyed,
    /// since destroying an owner destroys the windows it owns.
    owned: std::cell::Cell<HWND>,
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

impl GlassWindow {
    /// Creates the (hidden) window on the calling thread, which must pump
    /// messages: GPUI's main thread does.
    pub fn create() -> windows::core::Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: instance.into(),
                lpszClassName: w!("GlintGlass"),
                ..Default::default()
            };
            // Fails harmlessly when already registered (a second window).
            RegisterClassExW(&class);
            let hwnd = CreateWindowExW(
                // No redirection bitmap: the window is only its composition visual.
                WS_EX_NOREDIRECTIONBITMAP
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT,
                w!("GlintGlass"),
                w!("Glint glass"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            Ok(Self {
                hwnd,
                owned: std::cell::Cell::new(HWND::default()),
            })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// Makes `ui` owned by the glass window: Windows then keeps it right
    /// above the glass. `GWLP_HWNDPARENT` on a top-level window sets its
    /// owner (SetParent would make it a child window).
    pub fn own(&self, ui: HWND) {
        unsafe {
            SetWindowLongPtrW(ui, GWLP_HWNDPARENT, self.hwnd.0 as isize);
        }
        self.owned.set(ui);
    }

    /// Covers `r` (screen, physical px): the dock window's client area.
    pub fn place(&self, r: RECT) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
    }

    pub fn show(&self, on: bool) {
        unsafe {
            let _ = ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
}

impl Drop for GlassWindow {
    fn drop(&mut self) {
        unsafe {
            let ui = self.owned.take();
            if !ui.0.is_null() {
                SetWindowLongPtrW(ui, GWLP_HWNDPARENT, 0);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
