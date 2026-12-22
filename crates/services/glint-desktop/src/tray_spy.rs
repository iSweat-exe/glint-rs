// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The real notification-area icons, so a right click in the dock's tray
//! opens the app's own menu, as the taskbar did.
//!
//! The registry (tray.rs) says which icons exist, but not how to talk to
//! them: the window, id and callback message each app gave
//! `Shell_NotifyIcon`. Only the taskbar knows those, and on Windows 11 it
//! keeps them inside Explorer. So we listen in, as Zebar and others do
//! (technique from glzr-io's systray-util, MIT): a hidden window of class
//! `Shell_TrayWnd`, kept first in z-order, is the one `Shell_NotifyIcon`
//! finds. It notes every icon message and forwards it, and everything else,
//! to the real taskbar unchanged. At start, `TaskbarCreated` is sent to
//! every other app, which makes them add their icons again so we see them.
//!
//! Glint's own windows never get that broadcast: its taskbar code would take
//! it for an Explorer restart.

use std::ffi::c_void;
use std::sync::{Once, OnceLock};

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumWindows,
    GetCursorPos, GetMessageW, GetWindowThreadProcessId, HWND_TOPMOST, IsWindow, MSG, PostMessageW,
    RegisterClassW, RegisterWindowMessageW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageW,
    SendNotifyMessageW, SetTimer, SetWindowPos, TranslateMessage, WM_CONTEXTMENU, WM_COPYDATA,
    WM_RBUTTONDOWN, WM_RBUTTONUP, WM_TIMER, WM_USER, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_OVERLAPPED,
};
use windows::core::{BOOL, GUID, w};

use glint_platform::{hwnd as window, process};

// Shell_NotifyIcon messages and flags (shellapi.h).
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIM_SETVERSION: u32 = 4;
const NIF_MESSAGE: u32 = 0x1;
const NIF_STATE: u32 = 0x8;
const NIF_GUID: u32 = 0x20;
const NIS_HIDDEN: u32 = 0x1;

/// Re-raise the window this often: a re-shown taskbar can get above it.
const RAISE_TIMER: usize = 1;
/// After Explorer restarts (it broadcasts `TaskbarCreated` itself, maybe
/// before we were back on top), ask the apps once more.
const REBROADCAST_TIMER: usize = 2;
/// Once, a few seconds after start: how many icons answered (the log says).
const COUNT_TIMER: usize = 3;

/// `COPYDATASTRUCT`.
#[repr(C)]
struct CopyData {
    kind: usize,
    len: u32,
    data: *const c_void,
}

/// What `Shell_NotifyIcon` sends `Shell_TrayWnd` (`dwData` 1). The icon data
/// is `NOTIFYICONDATAW` with 32-bit handles, as the shell passes it.
#[repr(C)]
#[derive(Clone, Copy)]
struct TrayMessage {
    magic: i32,
    kind: u32,
    data: IconData,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct IconData {
    size: u32,
    hwnd: u32,
    uid: u32,
    flags: u32,
    callback: u32,
    icon: u32,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    /// `uTimeout` / `uVersion`.
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: GUID,
    balloon_icon: u32,
}

/// `Shell_NotifyIconGetRect` asks where an icon is (`dwData` 3).
#[repr(C)]
struct RectQuery {
    magic: i32,
    /// 1: top-left, 2: bottom-right.
    part: i32,
}

#[derive(Clone, Debug, PartialEq)]
struct Icon {
    hwnd: isize,
    uid: u32,
    guid: Option<GUID>,
    callback: Option<u32>,
    version: u32,
    hidden: bool,
}

static ICONS: Mutex<Vec<Icon>> = Mutex::new(Vec::new());
static SPY: OnceLock<isize> = OnceLock::new();

/// Explorer's taskbar. Never another listener: two of them would forward to
/// each other without end.
fn real_tray() -> Option<HWND> {
    glint_platform::taskbar::explorer_tray()
}

/// Starts listening (once). Icons show up as the apps answer `TaskbarCreated`.
pub fn start() {
    if SPY.get().is_some() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("tray-spy".into())
        .spawn(|| unsafe {
            let class = WNDCLASSW {
                lpszClassName: w!("Shell_TrayWnd"),
                lpfnWndProc: Some(proc),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                log::warn!("tray: cannot register the tray listener");
                return;
            }
            let hwnd = match CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                w!("Shell_TrayWnd"),
                w!(""),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            ) {
                Ok(h) => h,
                Err(e) => {
                    log::warn!("tray: cannot create the tray listener: {e}");
                    return;
                }
            };
            let _ = SPY.set(hwnd.0 as isize);
            raise(hwnd);
            SetTimer(Some(hwnd), RAISE_TIMER, 1000, None);
            broadcast_taskbar_created();
            SetTimer(Some(hwnd), COUNT_TIMER, 3000, None);
            log::info!("tray: listening to notification icons");
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}

fn raise(hwnd: HWND) {
    let Some(_in_front) = glint_platform::taskbar::may_go_first() else {
        return;
    };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

fn taskbar_created() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

/// `TaskbarCreated` to every top-level window but Glint's.
fn broadcast_taskbar_created() {
    unsafe extern "system" fn each(h: HWND, _: LPARAM) -> BOOL {
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid != GetCurrentProcessId() {
                let _ = SendNotifyMessageW(h, taskbar_created(), WPARAM(0), LPARAM(0));
            }
            true.into()
        }
    }
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(0));
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                if wparam.0 == COUNT_TIMER {
                    let _ =
                        windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(hwnd), COUNT_TIMER);
                    let icons = ICONS.lock();
                    log::info!(
                        "tray: {} icon(s) known, {} with a callback",
                        icons.len(),
                        icons.iter().filter(|i| i.callback.is_some()).count()
                    );
                    return LRESULT(0);
                }
                if wparam.0 == REBROADCAST_TIMER {
                    let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(
                        Some(hwnd),
                        REBROADCAST_TIMER,
                    );
                    broadcast_taskbar_created();
                }
                raise(hwnd);
                LRESULT(0)
            }
            WM_COPYDATA => on_copy_data(hwnd, wparam, lparam),
            m if m == taskbar_created() => {
                // Explorer restarted: its icons are gone, the apps add theirs again.
                ICONS.lock().clear();
                raise(hwnd);
                SetTimer(Some(hwnd), REBROADCAST_TIMER, 2000, None);
                LRESULT(0)
            }
            m if m >= WM_USER => {
                if let Some(real) = real_tray() {
                    let _ = PostMessageW(Some(real), msg, wparam, lparam);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

// App bar messages and the state's bit (shellapi.h).
const ABM_GETSTATE: u32 = 4;
const ABM_GETAUTOHIDEBAR: u32 = 7;
const ABM_GETAUTOHIDEBAREX: u32 = 11;
const ABS_AUTOHIDE: isize = 1;

/// What an app asks about an auto-hidden taskbar, to leave it two free pixels
/// at the edge of a maximized window. Chromium, so Chrome and Electron, asks
/// for the bar of each edge, and finding none, whether the taskbar hides
/// itself: both are answered no.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Question {
    /// Is there an auto-hidden bar on this edge?
    BarOnEdge,
    /// The taskbar's state.
    State,
}

/// An app bar message (`dwData` 0) is the `APPBARDATA`, 40 bytes on every
/// Windows of today, then which `ABM_` it is.
fn question(message: &[u8]) -> Option<Question> {
    const AT: usize = 40;
    let id = message.get(AT..AT + 4)?.try_into().ok()?;
    match u32::from_le_bytes(id) {
        ABM_GETAUTOHIDEBAR | ABM_GETAUTOHIDEBAREX => Some(Question::BarOnEdge),
        ABM_GETSTATE => Some(Question::State),
        _ => None,
    }
}

/// Says once that an app was answered: a log without it, with the line under
/// the windows still there, means the questions do not come here.
fn answered() {
    static SAID: Once = Once::new();
    SAID.call_once(|| log::info!("tray: told an app the taskbar does not hide itself"));
}

unsafe fn on_copy_data(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let Some(cd) = (lparam.0 as *const CopyData).as_ref() else {
            return LRESULT(0);
        };
        if !cd.data.is_null() {
            match cd.kind {
                // Glint's hidden taskbar is not to come out: no room for it.
                0 if glint_platform::taskbar::is_hidden() => {
                    let data = std::slice::from_raw_parts(cd.data as *const u8, cd.len as usize);
                    match question(data) {
                        Some(Question::BarOnEdge) => {
                            answered();
                            return LRESULT(0);
                        }
                        Some(Question::State) => {
                            answered();
                            let state = forward(hwnd, wparam, lparam);
                            return LRESULT(state.0 & !ABS_AUTOHIDE);
                        }
                        None => {}
                    }
                }
                1 => {
                    // Older apps send a shorter NOTIFYICONDATA: copy what is there.
                    let mut m: TrayMessage = std::mem::zeroed();
                    let n = (cd.len as usize).min(std::mem::size_of::<TrayMessage>());
                    std::ptr::copy_nonoverlapping(
                        cd.data as *const u8,
                        &mut m as *mut _ as *mut u8,
                        n,
                    );
                    note(
                        &mut ICONS.lock(),
                        m.kind,
                        &m.data,
                        n >= std::mem::offset_of!(TrayMessage, data)
                            + std::mem::offset_of!(IconData, balloon_icon),
                    );
                }
                3 if cd.len as usize >= std::mem::size_of::<RectQuery>() => {
                    // Where is the icon? Where the user clicked it: under the cursor.
                    let q = &*(cd.data as *const RectQuery);
                    let mut p = POINT::default();
                    let _ = GetCursorPos(&mut p);
                    let (x, y) = if q.part == 2 {
                        (p.x + 1, p.y + 1)
                    } else {
                        (p.x, p.y)
                    };
                    return LRESULT(((y as u16 as u32) << 16 | x as u16 as u32) as i32 as isize);
                }
                _ => {}
            }
        }
        forward(hwnd, wparam, lparam)
    }
}

/// The message, to Explorer's taskbar, and its answer.
unsafe fn forward(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match real_tray() {
            Some(real) => SendMessageW(real, WM_COPYDATA, Some(wparam), Some(lparam)),
            None => DefWindowProcW(hwnd, WM_COPYDATA, wparam, lparam),
        }
    }
}

/// Updates the icon list with one `Shell_NotifyIcon` message. `has_guid`:
/// the message was long enough to hold `guidItem`.
fn note(icons: &mut Vec<Icon>, kind: u32, d: &IconData, has_guid: bool) {
    let guid = (has_guid && d.flags & NIF_GUID != 0 && d.guid != GUID::zeroed()).then_some(d.guid);
    // Handles travel as 32 bits, sign-extended.
    let hwnd = d.hwnd as i32 as isize;
    let at = icons.iter().position(|i| match guid {
        Some(g) => i.guid == Some(g),
        None => i.hwnd == hwnd && i.uid == d.uid,
    });
    match kind {
        NIM_DELETE => {
            if let Some(i) = at {
                icons.remove(i);
            }
        }
        NIM_ADD | NIM_MODIFY | NIM_SETVERSION => {
            let i = match at {
                Some(i) => i,
                None if kind == NIM_SETVERSION => return,
                None => {
                    icons.push(Icon {
                        hwnd,
                        uid: d.uid,
                        guid,
                        callback: None,
                        version: 0,
                        hidden: false,
                    });
                    icons.len() - 1
                }
            };
            let icon = &mut icons[i];
            if hwnd != 0 {
                (icon.hwnd, icon.uid) = (hwnd, d.uid);
            }
            if d.flags & NIF_MESSAGE != 0 {
                icon.callback = Some(d.callback);
            }
            if d.flags & NIF_STATE != 0 && d.state_mask & NIS_HIDDEN != 0 {
                icon.hidden = d.state & NIS_HIDDEN != 0;
            }
            if kind == NIM_SETVERSION {
                icon.version = d.version;
            }
        }
        _ => {}
    }
}

/// The message Explorer sends an icon's window for mouse event `event`.
fn notify(icon: &Icon, callback: u32, event: u32, at: POINT) {
    // Version 4: wParam = cursor x, y; lParam = event | uid << 16.
    // Before: wParam = uid; lParam = event.
    let (wp, lp) = if icon.version >= 4 {
        (
            (at.y as u16 as usize) << 16 | at.x as u16 as usize,
            (icon.uid as u16 as isize) << 16 | event as u16 as isize,
        )
    } else {
        (icon.uid as usize, event as isize)
    };
    unsafe {
        let _ = SendNotifyMessageW(window(icon.hwnd), callback, WPARAM(wp), LPARAM(lp));
    }
}

/// Opens the tray menu of the app running `path`, at the cursor. False when
/// we don't know its icon (it was added before Glint started and the app
/// ignored `TaskbarCreated`), so there is nothing to send.
pub fn menu(path: &str) -> bool {
    let icons = ICONS.lock().clone();
    let candidates: Vec<(&Icon, u32)> = icons
        .iter()
        .filter_map(|i| Some((i, i.callback?)))
        .filter(|(i, _)| unsafe { IsWindow(Some(window(i.hwnd))) }.as_bool())
        .filter(|(i, _)| {
            process::exe(process::of_window(window(i.hwnd)))
                .is_some_and(|e| e.eq_ignore_ascii_case(path))
        })
        .collect();
    // A visible icon first: some apps keep a hidden one for notifications.
    let Some(&(icon, callback)) = candidates
        .iter()
        .find(|(i, _)| !i.hidden)
        .or(candidates.first())
    else {
        log::debug!("tray: no icon known for {path}");
        return false;
    };
    let mut at = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut at);
        let mut pid = 0u32;
        GetWindowThreadProcessId(window(icon.hwnd), Some(&mut pid));
        // The app's menu must come to the front to close when clicked away.
        let _ = AllowSetForegroundWindow(pid);
    }
    notify(icon, callback, WM_RBUTTONDOWN, at);
    notify(icon, callback, WM_RBUTTONUP, at);
    // Explorer adds WM_CONTEXTMENU for version 3 and up, the mouse messages too.
    if icon.version >= 3 {
        notify(icon, callback, WM_CONTEXTMENU, at);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(hwnd: u32, uid: u32, flags: u32) -> IconData {
        let mut d: IconData = unsafe { std::mem::zeroed() };
        (d.hwnd, d.uid, d.flags) = (hwnd, uid, flags);
        d
    }

    #[test]
    fn the_shell_layout_is_the_documented_size() {
        // NOTIFYICONDATAW with 32-bit handles: 956 bytes (sizeof on x86).
        assert_eq!(std::mem::size_of::<IconData>(), 956);
    }

    #[test]
    fn icons_are_added_updated_and_removed() {
        let mut icons = Vec::new();
        let mut d = data(0x1234, 7, NIF_MESSAGE);
        d.callback = 0x8001;
        note(&mut icons, NIM_ADD, &d, true);
        assert_eq!(icons.len(), 1);
        assert_eq!(icons[0].callback, Some(0x8001));

        let mut v = data(0x1234, 7, 0);
        v.version = 4;
        note(&mut icons, NIM_SETVERSION, &v, true);
        assert_eq!(icons[0].version, 4);

        // A modify without NIF_MESSAGE keeps the callback.
        let mut h = data(0x1234, 7, NIF_STATE);
        (h.state, h.state_mask) = (NIS_HIDDEN, NIS_HIDDEN);
        note(&mut icons, NIM_MODIFY, &h, true);
        assert_eq!((icons[0].callback, icons[0].hidden), (Some(0x8001), true));

        note(&mut icons, NIM_DELETE, &data(0x1234, 7, 0), true);
        assert!(icons.is_empty());
    }

    #[test]
    fn the_questions_about_auto_hide_are_told_apart() {
        let message = |id: u32| {
            let mut m = vec![0u8; 40];
            m.extend(id.to_le_bytes());
            m
        };
        assert_eq!(question(&message(4)), Some(Question::State));
        assert_eq!(question(&message(7)), Some(Question::BarOnEdge));
        assert_eq!(question(&message(11)), Some(Question::BarOnEdge));
        // ABM_SETPOS, and a message too short to say.
        assert_eq!(question(&message(3)), None);
        assert_eq!(question(&[0; 40]), None);
    }

    #[test]
    fn guid_icons_are_matched_by_guid() {
        let mut icons = Vec::new();
        let g = GUID::from_u128(0x1111_2222_3333_4444_5555_6666_7777_8888);
        let mut a = data(0x10, 1, NIF_GUID | NIF_MESSAGE);
        (a.guid, a.callback) = (g, 0x400);
        note(&mut icons, NIM_ADD, &a, true);
        // Same guid from another window handle: the same icon.
        let mut b = data(0x20, 9, NIF_GUID);
        b.guid = g;
        note(&mut icons, NIM_MODIFY, &b, true);
        assert_eq!(icons.len(), 1);
        assert_eq!((icons[0].hwnd, icons[0].callback), (0x20, Some(0x400)));
        // A message too short for guidItem is matched by handle and id.
        note(&mut icons, NIM_DELETE, &data(0x20, 9, NIF_GUID), false);
        assert!(icons.is_empty());
    }
}
