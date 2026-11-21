//! Global Alt+Space shortcut for the launcher. A thread of its own registers
//! the hotkey and waits on its message queue; each press tells the page to
//! toggle the launcher. If another app already owns Alt+Space (PowerToys Run,
//! for one), registration fails, and Settings says so instead of pretending.

use std::sync::atomic::{AtomicU8, Ordering};

use tauri::{AppHandle, Emitter};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_SPACE};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

const HOTKEY_ID: i32 = 0x0D0C;

/// 0 = not tried yet, 1 = registered, 2 = taken by another app.
static STATE: AtomicU8 = AtomicU8::new(0);

pub fn spawn(app: AppHandle) {
    std::thread::Builder::new()
        .name("launcher-hotkey".into())
        .spawn(move || unsafe {
            if RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32).is_err() {
                STATE.store(2, Ordering::SeqCst);
                log::warn!("[launcher] Alt+Space is taken by another app");
                return;
            }
            STATE.store(1, Ordering::SeqCst);
            let mut msg = MSG::default();
            // No window: WM_HOTKEY lands in this thread's queue.
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID {
                    let _ = app.emit("launcher://toggle", ());
                }
            }
        })
        .ok();
}

/// "ready", "taken" or "pending" (still starting).
#[tauri::command]
pub fn launcher_hotkey() -> &'static str {
    match STATE.load(Ordering::SeqCst) {
        1 => "ready",
        2 => "taken",
        _ => "pending",
    }
}
