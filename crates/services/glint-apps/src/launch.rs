// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Starting an app, or bringing it to the front.

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_LWIN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, SW_MINIMIZE, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
};
use windows::core::PCWSTR;

use crate::running::window_of;
use crate::{App, START, wide};

/// Click on an app: Start opens Start; an app in front (its window `front`)
/// is minimized; a running one comes to the front; otherwise it starts. On a
/// thread of its own: `ShellExecuteW` may pump messages, which would draw the
/// dock in the middle of a GPUI update.
pub fn activate(app: &App, front: Option<isize>) {
    let app = app.clone();
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        activate_now(&app, front);
    });
}

/// `activate`, by an exe's path (a tray icon's app): its window comes to the
/// front, or it is started again, which makes it show one.
pub fn activate_path(path: &str) {
    activate(&App::new("", path.to_string(), vec![]), None);
}

fn activate_now(app: &App, front: Option<isize>) {
    unsafe {
        if app.path == START {
            let key = |flags| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_LWIN,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            };
            SendInput(
                &[key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)],
                size_of::<INPUT>() as i32,
            );
            return;
        }
        if let Some(hwnd) = window_of(app) {
            if front == Some(hwnd.0 as isize) && !IsIconic(hwnd).as_bool() {
                if !glint_genie::minimize(hwnd.0 as isize) {
                    let _ = ShowWindow(hwnd, SW_MINIMIZE);
                }
                return;
            }
            if IsIconic(hwnd).as_bool() {
                // Out of the dock with the genie, which restores it itself.
                if glint_genie::restore(hwnd.0 as isize) {
                    return;
                }
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
            return;
        }
        let path = wide(&app.path);
        let verb = wide("open");
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}
