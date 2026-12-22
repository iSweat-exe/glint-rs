// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The glass window: a top-level window of its own, right under the dock's
//! GPUI window, holding only the DirectComposition visual of `renderer.rs`.
//!
//! Why a window: GPUI composes its window with
//! `CreateTargetForHwnd(hwnd, topmost = false)`, the very target a glass
//! visual would need in that window. A window has one target per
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
//!   for the same vblank (glint-geometry, `motion.rs`).
//!
//! The window never takes the mouse or the focus (`HTTRANSPARENT`,
//! `MA_NOACTIVATE`, `WS_EX_NOACTIVATE`), and both windows share one window
//! region (the dock's shapes): elsewhere, clicks reach the apps behind.
//!
//! It also receives the launcher's hotkeys (Alt+Space, and Win+S through
//! `search_key`), being a plain Win32 window on the dock's thread.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
    VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_HWNDPARENT, HTTRANSPARENT, MA_NOACTIVATE,
    RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_MOUSEACTIVATE, WM_NCHITTEST,
    WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

use glint_platform::search_key::{STAND_IN, SearchKey};

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct GlassWindow {
    hwnd: HWND,
    /// The window `own` made ours: given back before this one is destroyed,
    /// since destroying an owner destroys the windows it owns.
    owned: std::cell::Cell<HWND>,
    /// Held while Win+S opens the launcher.
    search: RefCell<Option<SearchKey>>,
}

/// The launcher's hotkey (Alt+Space or Win+S) was pressed.
static LAUNCHER_HOTKEY: AtomicBool = AtomicBool::new(false);
const HOTKEY_LAUNCHER: i32 = 1;
/// The keyboard goes to the dock.
static FOCUS_HOTKEY: AtomicBool = AtomicBool::new(false);
const HOTKEY_FOCUS: i32 = 2;
/// The stand-in `search_key` presses for Win+S.
const HOTKEY_SEARCH: i32 = 3;

/// The dock's hotkey was pressed since the last call.
pub fn take_focus_hotkey() -> bool {
    FOCUS_HOTKEY.swap(false, Ordering::SeqCst)
}

/// Alt+Space or Win+S was pressed since the last call.
pub fn take_launcher_hotkey() -> bool {
    LAUNCHER_HOTKEY.swap(false, Ordering::SeqCst)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY if matches!(wp.0 as i32, HOTKEY_LAUNCHER | HOTKEY_SEARCH) => {
            LAUNCHER_HOTKEY.store(true, Ordering::SeqCst);
            LRESULT(0)
        }
        WM_HOTKEY if wp.0 as i32 == HOTKEY_FOCUS => {
            FOCUS_HOTKEY.store(true, Ordering::SeqCst);
            LRESULT(0)
        }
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
                search: RefCell::new(None),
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

    /// Alt+Space anywhere: `LAUNCHER_HOTKEY`. False if another app holds it.
    pub fn register_launcher_hotkey(&self) -> bool {
        unsafe {
            RegisterHotKey(
                Some(self.hwnd),
                HOTKEY_LAUNCHER,
                MOD_ALT | MOD_NOREPEAT,
                VK_SPACE.0 as u32,
            )
        }
        .is_ok()
    }

    /// Win+S opens the launcher instead of Windows' search, or goes back to
    /// Windows. False if it could not be taken.
    pub fn take_search_key(&self, on: bool) -> bool {
        let mut search = self.search.borrow_mut();
        if on == search.is_some() {
            return true;
        }
        if !on {
            *search = None;
            unsafe {
                let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_SEARCH);
            }
            return true;
        }
        // Heard of first: a Win+S swallowed must open something.
        let heard = unsafe {
            RegisterHotKey(
                Some(self.hwnd),
                HOTKEY_SEARCH,
                MOD_WIN | MOD_NOREPEAT,
                u32::from(STAND_IN),
            )
        }
        .is_ok();
        if !heard {
            return false;
        }
        *search = SearchKey::take();
        if search.is_none() {
            unsafe {
                let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_SEARCH);
            }
        }
        search.is_some()
    }

    /// Win+Shift+D, else Ctrl+Alt+Shift+D: the keyboard goes to the dock.
    /// False if both are taken.
    pub fn register_focus_hotkey(&self) -> bool {
        [MOD_WIN | MOD_SHIFT, MOD_CONTROL | MOD_ALT | MOD_SHIFT]
            .into_iter()
            .any(|m| {
                unsafe {
                    RegisterHotKey(
                        Some(self.hwnd),
                        HOTKEY_FOCUS,
                        m | MOD_NOREPEAT,
                        u32::from(b'D'),
                    )
                }
                .is_ok()
            })
    }

    /// Clips the window to `region` (window coordinates, physical px): the
    /// same shapes as the dock window's, so the glass window never takes a
    /// click outside them either. The system owns the region afterwards.
    pub fn set_region(&self, region: windows::Win32::Graphics::Gdi::HRGN) {
        glint_platform::set_region(self.hwnd, region);
    }

    pub fn show(&self, on: bool) {
        unsafe {
            let _ = ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
            // Owning `ui` after both were created does not reorder them, and
            // the glass, created last, starts above it: put it right under.
            let ui = self.owned.get();
            if on && !ui.0.is_null() {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(ui),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                );
            }
        }
    }
}

impl Drop for GlassWindow {
    fn drop(&mut self) {
        self.take_search_key(false);
        unsafe {
            let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_LAUNCHER);
            let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_FOCUS);
            let ui = self.owned.take();
            if !ui.0.is_null() {
                SetWindowLongPtrW(ui, GWLP_HWNDPARENT, 0);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
