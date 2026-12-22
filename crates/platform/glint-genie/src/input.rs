// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The minimize button and Win+Down, caught before Windows acts on them, by
//! low-level hooks that run in Glint (nothing goes into other programs).
//! They only look at the watched window, and keep nothing of what is typed.
//! They have a thread of their own: Windows waits for it at every input.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_DOWN, VK_LWIN, VK_MENU, VK_RWIN,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GA_ROOT, GetAncestor, GetForegroundWindow, GetMessageW, GetWindowPlacement,
    GetWindowRect, HTMINBUTTON, IsZoomed, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE,
    PeekMessageW, PostMessageW, PostThreadMessageW, SC_MINIMIZE, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WINDOWPLACEMENT, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_NCHITTEST, WM_QUIT,
    WM_SYSCOMMAND, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_USER, WindowFromPoint,
};

use crate::WATCHED;

/// A key nothing uses: pressed so that Windows does not take the Windows key,
/// released alone, for a call to the Start menu.
const MASK: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
/// A title bar is no taller, px at 96 dpi.
const TITLE_BAR: i32 = 64;

static THREAD: Mutex<Option<u32>> = Mutex::new(None);
/// The window whose minimize button is being held.
static PRESSED: AtomicIsize = AtomicIsize::new(0);
/// Down is being held after Win+Down.
static DOWN_HELD: AtomicBool = AtomicBool::new(false);

/// Starts or stops listening.
pub(crate) fn listen(on: bool) {
    let Ok(mut thread) = THREAD.lock() else {
        return;
    };
    match (*thread, on) {
        (None, true) => {
            let (ready, started) = mpsc::channel();
            let spawned = std::thread::Builder::new()
                .name("genie-input".into())
                .spawn(move || run(&ready));
            match spawned {
                Ok(_) => *thread = started.recv().ok(),
                Err(e) => log::warn!("genie: {e}"),
            }
        }
        (Some(id), false) => {
            unsafe {
                let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
            *thread = None;
        }
        _ => {}
    }
}

fn run(ready: &mpsc::Sender<u32>) {
    unsafe {
        let mut msg = MSG::default();
        // Makes the message queue before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0);
        let key_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), None, 0);
        let _ = ready.send(GetCurrentThreadId());
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
        for hook in [mouse_hook, key_hook].into_iter().flatten() {
            let _ = UnhookWindowsHookEx(hook);
        }
    }
}

/// What the minimize button does.
pub(crate) fn post_minimize(window: isize) {
    unsafe {
        let _ = PostMessageW(
            Some(HWND(window as *mut _)),
            WM_SYSCOMMAND,
            WPARAM(SC_MINIMIZE as usize),
            LPARAM(0),
        );
    }
}

fn minimize(window: isize) {
    if !crate::minimize(window) {
        post_minimize(window);
    }
}

/// The watched window, when `p` is on its minimize button.
fn on_button(p: POINT) -> Option<isize> {
    let window = WATCHED.load(Ordering::SeqCst);
    if window == 0 {
        return None;
    }
    let h = HWND(window as *mut _);
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let bar = TITLE_BAR * GetDpiForWindow(h) as i32 / 96;
        // Cheap first: most clicks are elsewhere.
        if p.x < r.left || p.x >= r.right || p.y < r.top || p.y >= r.top + bar {
            return None;
        }
        if GetAncestor(WindowFromPoint(p), GA_ROOT) != h {
            return None;
        }
        let at = ((p.y as u16 as u32) << 16) | u32::from(p.x as u16);
        let mut part = 0usize;
        let answered = SendMessageTimeoutW(
            h,
            WM_NCHITTEST,
            WPARAM(0),
            LPARAM(at as isize),
            SMTO_ABORTIFHUNG,
            50,
            Some(&mut part),
        );
        (answered.0 != 0 && part == HTMINBUTTON as usize).then_some(window)
    }
}

unsafe extern "system" fn mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code >= 0 {
            let point = || (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt;
            match wparam.0 as u32 {
                WM_LBUTTONDOWN => {
                    if let Some(window) = on_button(point()) {
                        PRESSED.store(window, Ordering::SeqCst);
                        return LRESULT(1);
                    }
                }
                WM_LBUTTONUP => {
                    let window = PRESSED.swap(0, Ordering::SeqCst);
                    if window != 0 {
                        // Released elsewhere: the press is given up.
                        if on_button(point()) == Some(window) {
                            minimize(window);
                        }
                        return LRESULT(1);
                    }
                }
                _ => {}
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}

fn held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

/// The window in front, when Win+Down would minimize it (not when it would
/// only restore a maximized or snapped one).
fn to_minimize() -> Option<isize> {
    let window = WATCHED.load(Ordering::SeqCst);
    let h = HWND(window as *mut _);
    unsafe {
        if window == 0 || GetForegroundWindow() != h || IsZoomed(h).as_bool() {
            return None;
        }
        let mut place = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        let mut r = RECT::default();
        GetWindowPlacement(h, &mut place).ok()?;
        GetWindowRect(h, &mut r).ok()?;
        let normal = place.rcNormalPosition;
        // Snapped: not the size it has on its own.
        (r.right - r.left == normal.right - normal.left
            && r.bottom - r.top == normal.bottom - normal.top)
            .then_some(window)
    }
}

fn mask_windows_key() {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: MASK,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let both = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    unsafe {
        SendInput(&both, size_of::<INPUT>() as i32);
    }
}

unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code >= 0 && (*(lparam.0 as *const KBDLLHOOKSTRUCT)).vkCode == u32::from(VK_DOWN.0) {
            match wparam.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    // Repeats of the press already taken.
                    if DOWN_HELD.load(Ordering::SeqCst) {
                        return LRESULT(1);
                    }
                    let alone = (held(VK_LWIN) || held(VK_RWIN))
                        && ![VK_CONTROL, VK_MENU, VK_SHIFT].into_iter().any(held);
                    if alone && let Some(window) = to_minimize() {
                        DOWN_HELD.store(true, Ordering::SeqCst);
                        mask_windows_key();
                        minimize(window);
                        return LRESULT(1);
                    }
                }
                WM_KEYUP | WM_SYSKEYUP if DOWN_HELD.swap(false, Ordering::SeqCst) => {
                    return LRESULT(1);
                }
                _ => {}
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}
