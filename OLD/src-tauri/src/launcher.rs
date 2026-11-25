//! Global shortcuts. A thread of its own registers the hotkeys and waits on
//! its message queue:
//! - Alt+Space tells the page to toggle the launcher;
//! - Win+Shift+D (or Ctrl+Alt+Shift+D if that is taken) moves keyboard focus
//!   to the dock, the way Win+T reaches the Windows taskbar. Escape (or the
//!   same shortcut again) hands focus back to the window that had it.
//!
//! If another app already owns a shortcut (PowerToys Run takes Alt+Space),
//! registration fails, and Settings says so instead of pretending.

use std::sync::atomic::{AtomicIsize, AtomicU8, Ordering};

use tauri::{AppHandle, Emitter};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
    VK_D, VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetMessageW, IsWindow, MSG, SetForegroundWindow, WM_HOTKEY,
};

const HOTKEY_ID: i32 = 0x0D0C;
const DOCK_FOCUS_ID: i32 = 0x0D0D;

/// 0 = not tried yet, 1 = registered, 2 = taken by another app.
static STATE: AtomicU8 = AtomicU8::new(0);

/// Dock focus shortcuts, tried in order: the first one free is used.
const DOCK_FOCUS_KEYS: [(HOT_KEY_MODIFIERS, u16, &str); 2] = [
    (
        HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_SHIFT.0),
        VK_D.0,
        "Win+Shift+D",
    ),
    (
        HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0),
        VK_D.0,
        "Ctrl+Alt+Shift+D",
    ),
];
/// 0 = not tried yet, 1..=N = that entry of DOCK_FOCUS_KEYS (1-based), 255 = all taken.
static DOCK_FOCUS: AtomicU8 = AtomicU8::new(0);
const TAKEN: u8 = u8::MAX;

/// Foreground window when the dock focus shortcut was pressed: Escape gives
/// focus back to it instead of leaving the person nowhere.
static PREVIOUS: AtomicIsize = AtomicIsize::new(0);

pub fn spawn(app: AppHandle) {
    std::thread::Builder::new()
        .name("launcher-hotkey".into())
        .spawn(move || unsafe {
            if RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32).is_err() {
                STATE.store(2, Ordering::SeqCst);
                log::warn!("[launcher] Alt+Space is taken by another app");
            } else {
                STATE.store(1, Ordering::SeqCst);
            }
            let picked = DOCK_FOCUS_KEYS.iter().position(|(mods, vk, _)| {
                RegisterHotKey(None, DOCK_FOCUS_ID, *mods | MOD_NOREPEAT, *vk as u32).is_ok()
            });
            match picked {
                Some(i) => DOCK_FOCUS.store(i as u8 + 1, Ordering::SeqCst),
                None => {
                    DOCK_FOCUS.store(TAKEN, Ordering::SeqCst);
                    log::warn!("[launcher] every dock focus shortcut is taken by another app");
                }
            }
            if STATE.load(Ordering::SeqCst) != 1 && picked.is_none() {
                return;
            }
            let mut msg = MSG::default();
            // No window: WM_HOTKEY lands in this thread's queue.
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message != WM_HOTKEY {
                    continue;
                }
                match msg.wParam.0 as i32 {
                    HOTKEY_ID => {
                        let _ = app.emit("launcher://toggle", ());
                    }
                    DOCK_FOCUS_ID => {
                        let fg = GetForegroundWindow();
                        // Pressed again while the dock has focus: the page
                        // toggles it off and calls dock_focus_release.
                        if fg != crate::shell::dock() {
                            PREVIOUS.store(fg.0 as isize, Ordering::SeqCst);
                        }
                        let _ = app.emit("dock://focus", ());
                    }
                    _ => {}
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

/// The dock focus shortcut's label ("Win+Shift+D"), "taken" or "pending".
#[tauri::command]
pub fn dock_focus_hotkey() -> &'static str {
    dock_focus_label(DOCK_FOCUS.load(Ordering::SeqCst))
}

fn dock_focus_label(state: u8) -> &'static str {
    match state {
        0 => "pending",
        TAKEN => "taken",
        n => DOCK_FOCUS_KEYS
            .get(n as usize - 1)
            .map(|k| k.2)
            .unwrap_or("taken"),
    }
}

/// Keyboard focus leaves the dock (Escape): back to the window that had it
/// before the shortcut, if the dock still holds the foreground and that
/// window still exists. Anything else (the person clicked another app)
/// already moved focus, and is left alone.
#[tauri::command]
pub fn dock_focus_release() {
    let prev = crate::win::hwnd(PREVIOUS.swap(0, Ordering::SeqCst));
    unsafe {
        if prev.0.is_null()
            || GetForegroundWindow() != crate::shell::dock()
            || !IsWindow(Some(prev)).as_bool()
        {
            return;
        }
        let _ = SetForegroundWindow(prev);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_focus_labels() {
        assert_eq!(dock_focus_label(0), "pending");
        assert_eq!(dock_focus_label(1), "Win+Shift+D");
        assert_eq!(dock_focus_label(2), "Ctrl+Alt+Shift+D");
        assert_eq!(dock_focus_label(TAKEN), "taken");
        assert_eq!(dock_focus_label(9), "taken");
    }
}
