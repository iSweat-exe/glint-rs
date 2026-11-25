// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Apps asking for attention: those that flash their taskbar button (a new
//! message, a finished download), until they come to the front
//! (OLD/src-tauri/src/previews.rs, OLD/src/store/attention.ts). Windows tells
//! it to shell-hook windows: this is one, hidden, on a thread of its own.

use std::collections::HashMap;
use std::sync::{Once, OnceLock};
use std::time::Instant;

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, RegisterClassW,
    RegisterShellHookWindow, RegisterWindowMessageW, TranslateMessage, WNDCLASSW, WS_EX_TOOLWINDOW,
    WS_POPUP,
};
use windows::core::w;

use crate::App;
use crate::running::window_key;

const ACTIVATED: usize = 4;
const RUDE_ACTIVATED: usize = 0x8004;
const FLASH: usize = 0x8006;

/// Exe (lowercase file name) -> since when.
static WANTING: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);

/// When the app started asking for attention, if it does.
pub fn wants_attention(app: &App) -> Option<Instant> {
    let wanting = WANTING.lock();
    let wanting = wanting.as_ref().filter(|w| !w.is_empty())?;
    app.matches.iter().find_map(|m| wanting.get(m)).copied()
}

/// Starts listening, once.
pub fn watch_attention() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let thread = std::thread::Builder::new()
            .name("attention".into())
            .spawn(run);
        if let Err(e) = thread {
            log::warn!("attention: {e}");
        }
    });
}

fn shell_message() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) })
}

fn run() {
    unsafe {
        let class = WNDCLASSW {
            lpszClassName: w!("GlintAttention"),
            lpfnWndProc: Some(proc),
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("GlintAttention"),
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        );
        let listening = window.is_ok_and(|h| RegisterShellHookWindow(h).as_bool());
        if !listening {
            log::warn!("attention: not told by the shell");
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == shell_message() {
        match wparam.0 {
            FLASH => note(lparam.0, true),
            ACTIVATED | RUDE_ACTIVATED => note(lparam.0, false),
            _ => {}
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, wparam, lparam) }
}

fn note(window: isize, on: bool) {
    let h = HWND(window as *mut _);
    if h.0.is_null() {
        return;
    }
    let Some(key) = window_key(h) else { return };
    let mut wanting = WANTING.lock();
    let wanting = wanting.get_or_insert_default();
    let changed = if on {
        // Flashing again does not start it over.
        let new = !wanting.contains_key(&key);
        wanting.entry(key).or_insert_with(Instant::now);
        new
    } else {
        wanting.remove(&key).is_some()
    };
    if changed {
        glint_core::feed::changed();
    }
}
