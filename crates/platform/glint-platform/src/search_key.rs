// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Win+S, taken from Windows' search. The shell holds it, so it cannot be
//! registered as a hotkey: a low-level keyboard hook, on a thread of its own,
//! swallows the S and presses [`STAND_IN`] in its place, the Windows key still
//! held. The window that registered Win+`STAND_IN` hears of it like of any
//! hotkey, with the right to come to the front, and Windows does not take the
//! Windows key, released, for a call to the Start menu.
//!
//! Windows does not call the hook while an app run as administrator is in
//! front: Win+S then opens Windows' search.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_F24, VK_LWIN, VK_MENU, VK_RWIN, VK_S,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, KBDLLHOOKSTRUCT, MSG, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_USER,
};

/// The key pressed in place of the S: no keyboard has it.
pub const STAND_IN: u16 = VK_F24.0;

/// The S of a Win+S is being held.
static HELD: AtomicBool = AtomicBool::new(false);

/// Win+S is taken for as long as this lives.
pub struct SearchKey {
    thread: u32,
    running: Option<JoinHandle<()>>,
}

impl SearchKey {
    /// `None` when Windows refuses the hook.
    pub fn take() -> Option<Self> {
        let (ready, started) = mpsc::channel();
        let running = std::thread::Builder::new()
            .name("search-key".into())
            .spawn(move || run(&ready))
            .map_err(|e| log::warn!("search key: {e}"))
            .ok()?;
        let thread = started.recv().ok().flatten()?;
        Some(Self {
            thread,
            running: Some(running),
        })
    }
}

impl Drop for SearchKey {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(running) = self.running.take() {
            let _ = running.join();
        }
        HELD.store(false, Ordering::SeqCst);
    }
}

/// The hook's thread: Windows calls the hook while it waits for messages.
fn run(ready: &mpsc::Sender<Option<u32>>) {
    unsafe {
        let mut msg = MSG::default();
        // Makes the message queue before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), None, 0) {
            Ok(hook) => hook,
            Err(e) => {
                log::warn!("search key: {e}");
                let _ = ready.send(None);
                return;
            }
        };
        let _ = ready.send(Some(GetCurrentThreadId()));
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
        let _ = UnhookWindowsHookEx(hook);
    }
}

fn held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn press_stand_in() {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(STAND_IN),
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
        if code >= 0 && (*(lparam.0 as *const KBDLLHOOKSTRUCT)).vkCode == u32::from(VK_S.0) {
            match wparam.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    let win = held(VK_LWIN) || held(VK_RWIN);
                    // Repeats of the press already taken.
                    if win && HELD.load(Ordering::SeqCst) {
                        return LRESULT(1);
                    }
                    // Its release may have gone unheard (a locked session).
                    HELD.store(false, Ordering::SeqCst);
                    // Win+Shift+S stays the screen capture.
                    let alone = win && ![VK_CONTROL, VK_MENU, VK_SHIFT].into_iter().any(held);
                    if alone {
                        HELD.store(true, Ordering::SeqCst);
                        press_stand_in();
                        return LRESULT(1);
                    }
                }
                WM_KEYUP | WM_SYSKEYUP if HELD.swap(false, Ordering::SeqCst) => {
                    return LRESULT(1);
                }
                _ => {}
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
}
