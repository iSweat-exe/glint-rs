// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows: handles, rectangles, styles, visibility.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{ClientToScreen, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GUI_INMOVESIZE, GUITHREADINFO, GWL_EXSTYLE, GetClientRect, GetForegroundWindow,
    GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect, HWND_NOTOPMOST, HWND_TOPMOST, IsIconic,
    PostMessageW, SC_CLOSE, SC_MINIMIZE, SC_RESTORE, SW_HIDE, SW_MINIMIZE, SW_RESTORE,
    SW_SHOWNOACTIVATE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
    SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
    ShowWindowAsync, SwitchToThisWindow, WM_SYSCOMMAND, WS_EX_NOACTIVATE,
};

// Another program's window. Windows refuses most calls on the window of a
// program run as administrator, but lets through the commands of its system
// menu, as the taskbar sends them.

/// Sends a window one of its system menu's commands.
fn command(window: isize, command: u32) {
    // SAFETY: a queued message without pointers; it fails on a gone window.
    let _ = unsafe {
        PostMessageW(
            Some(hwnd(window)),
            WM_SYSCOMMAND,
            WPARAM(command as usize),
            LPARAM(0),
        )
    };
}

/// Minimizes a window.
pub fn minimize_window(window: isize) {
    // SAFETY: fails without effect on a window that is gone or out of reach.
    if !unsafe { ShowWindowAsync(hwnd(window), SW_MINIMIZE) }.as_bool() {
        command(window, SC_MINIMIZE);
    }
}

/// Restores a minimized window if need be, and gives it the keyboard.
pub fn show_window(window: isize) {
    let h = hwnd(window);
    // SAFETY: calls on a window that fail without effect if it is gone.
    unsafe {
        if IsIconic(h).as_bool() && !ShowWindowAsync(h, SW_RESTORE).as_bool() {
            command(window, SC_RESTORE);
        }
        if !SetForegroundWindow(h).as_bool() {
            // As Alt+Tab does.
            SwitchToThisWindow(h, true);
        }
    }
}

/// Asks a window to close, as its title bar's cross does (it may ask to save).
pub fn close_window(window: isize) {
    command(window, SC_CLOSE);
}

/// Converts a raw handle (as stored in `isize`, which is `Send`) back to an HWND.
pub fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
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

/// The whole window, screen coordinates (physical px).
pub fn window_rect(hwnd: HWND) -> Option<RECT> {
    let mut rc = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rc) }.ok()?;
    Some(rc)
}

/// `p` is in `r` (right and bottom edges excluded).
pub fn contains(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// The window in front, as a raw handle (0: none).
pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Brings a window to the front (it takes the keyboard). Not from the window's
/// own thread in the middle of an update: it is told at once.
pub fn activate(window: isize) {
    if window != 0 {
        let _ = unsafe { SetForegroundWindow(hwnd(window)) };
    }
}

/// Shows a window without activating it, or hides it. Asynchronous: the
/// window's thread is never waited for.
pub fn set_visible(hwnd: HWND, on: bool) {
    unsafe {
        let _ = ShowWindowAsync(hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}

/// Moves and resizes a window, leaving the order and the focus as they are.
/// Asynchronous when another thread's; on the window's own thread it is told at
/// once, so a GPUI window is not moved from inside an update.
pub fn move_to(hwnd: HWND, r: RECT) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_ASYNCWINDOWPOS | SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        );
    }
}

/// Moves and resizes another thread's window and has it drawn at once, so that
/// its old picture stays on screen for as short as can be. Waits for the
/// window's thread: never to call from it.
pub fn resize_and_repaint(hwnd: HWND, r: RECT) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        );
        let _ = RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW);
    }
}

/// Makes a window an overlay: it never takes the focus from the app in use, and has no
/// DWM corner rounding or border of its own (it is a transparent canvas).
pub fn prepare_overlay(ui: HWND) {
    if ui.0.is_null() {
        return;
    }
    unsafe {
        let ex = GetWindowLongPtrW(ui, GWL_EXSTYLE);
        SetWindowLongPtrW(ui, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize);
        let corner = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            ui,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            size_of_val(&corner) as u32,
        );
        let none = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            ui,
            DWMWA_BORDER_COLOR,
            &none as *const _ as *const _,
            size_of_val(&none) as u32,
        );
    }
}

/// A window is being dragged or resized by its frame.
pub fn window_dragged() -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // Thread 0: the one in front.
    unsafe { GetGUIThreadInfo(0, &mut info) }.is_ok() && info.flags.contains(GUI_INMOVESIZE)
}

/// Keeps a window over the others, or lets the topmost ones go over it.
pub fn set_topmost(hwnd: HWND, on: bool) {
    let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    let flags = SWP_ASYNCWINDOWPOS | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(hwnd, Some(after), 0, 0, 0, 0, flags) };
}
