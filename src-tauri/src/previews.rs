//! Live window previews on hover (like the taskbar's): the page lays out a
//! glass panel with one slot per window, and DWM draws each window's live
//! thumbnail into its slot, on top of the dock's own surface.
//!
//! Also here: the "needs attention" signal. When an app flashes its taskbar
//! button (a new message, a finished download), Windows tells shell-hook
//! windows; the dock shows it on the app's icon and clears it once the app
//! comes to the front.

use std::sync::OnceLock;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION,
    DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE, DWMWA_EXTENDED_FRAME_BOUNDS,
    DwmGetWindowAttribute, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail,
    DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowPlacement, GetWindowTextW, IsIconic, PostMessageW, RegisterShellHookWindow,
    RegisterWindowMessageW, WINDOWPLACEMENT, WM_CLOSE,
};

use crate::apps::{self, AppRef};
use crate::{shell, win};

// ---------------------------------------------------------------- previews

#[derive(Serialize)]
pub struct AppWindow {
    hwnd: isize,
    title: String,
    width: i32,
    height: i32,
    minimized: bool,
}

fn title(h: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// Visible frame size; for a minimized window, the size it will restore to.
fn frame_size(h: HWND) -> (i32, i32) {
    unsafe {
        if IsIconic(h).as_bool() {
            let mut wp = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(h, &mut wp).is_ok() {
                let r = wp.rcNormalPosition;
                return (r.right - r.left, r.bottom - r.top);
            }
        }
        let mut r = RECT::default();
        let _ = DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            std::mem::size_of::<RECT>() as u32,
        );
        (r.right - r.left, r.bottom - r.top)
    }
}

/// Smallest window (physical px) worth a preview slot.
const MIN_PREVIEW_W: i32 = 120;
const MIN_PREVIEW_H: i32 = 80;

/// The app's windows, front-most first.
#[tauri::command]
pub async fn app_windows(app: AppRef) -> Vec<AppWindow> {
    tauri::async_runtime::spawn_blocking(move || {
        let keys = apps::app_keys(&app);
        apps::running_windows()
            .into_iter()
            .filter(|w| keys.contains(&w.key))
            .map(|w| {
                let h = win::hwnd(w.hwnd);
                let (width, height) = frame_size(h);
                AppWindow {
                    hwnd: w.hwnd,
                    title: title(h),
                    width,
                    height,
                    minimized: unsafe { IsIconic(h).as_bool() },
                }
            })
            // Helper windows some apps keep "visible" at a few pixels (game
            // launchers, overlays) have nothing to preview: an empty slot.
            .filter(|w| w.width >= MIN_PREVIEW_W && w.height >= MIN_PREVIEW_H)
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[derive(Deserialize)]
pub struct Slot {
    hwnd: isize,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Registered thumbnails: (source window, thumbnail handle).
static THUMBS: Mutex<Vec<(isize, isize)>> = Mutex::new(Vec::new());

/// Shows a live thumbnail in each slot (CSS px of the page; `scale` is the
/// page's device pixel ratio), letterboxed to keep the window's aspect.
/// Thumbnails of windows no longer listed are removed.
#[tauri::command]
pub fn preview_show(slots: Vec<Slot>, scale: f64) {
    let dest = shell::dock();
    let mut thumbs = THUMBS.lock();
    thumbs.retain(|&(src, thumb)| {
        let keep = slots.iter().any(|s| s.hwnd == src);
        if !keep {
            let _ = unsafe { DwmUnregisterThumbnail(thumb) };
        }
        keep
    });
    for s in &slots {
        let thumb = match thumbs.iter().find(|(src, _)| *src == s.hwnd) {
            Some(&(_, t)) => t,
            None => match unsafe { DwmRegisterThumbnail(dest, win::hwnd(s.hwnd)) } {
                Ok(t) => {
                    thumbs.push((s.hwnd, t));
                    t
                }
                Err(_) => continue,
            },
        };
        let slot = RECT {
            left: (s.x * scale).round() as i32,
            top: (s.y * scale).round() as i32,
            right: ((s.x + s.w) * scale).round() as i32,
            bottom: ((s.y + s.h) * scale).round() as i32,
        };
        let src = unsafe { DwmQueryThumbnailSourceSize(thumb) }.unwrap_or(SIZE {
            cx: slot.right - slot.left,
            cy: slot.bottom - slot.top,
        });
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_VISIBLE
                | DWM_TNP_OPACITY
                | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: fit(slot, src),
            fVisible: true.into(),
            opacity: 255,
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        let _ = unsafe { DwmUpdateThumbnailProperties(thumb, &props) };
    }
}

/// `src` scaled to fit inside `slot`, centred (never upscaled past 1:1).
fn fit(slot: RECT, src: SIZE) -> RECT {
    let (sw, sh) = (
        (slot.right - slot.left) as f64,
        (slot.bottom - slot.top) as f64,
    );
    if src.cx <= 0 || src.cy <= 0 || sw <= 0.0 || sh <= 0.0 {
        return slot;
    }
    let k = (sw / src.cx as f64).min(sh / src.cy as f64).min(1.0);
    let (w, h) = (
        (src.cx as f64 * k).round() as i32,
        (src.cy as f64 * k).round() as i32,
    );
    let left = slot.left + ((sw as i32 - w) / 2);
    let top = slot.top + ((sh as i32 - h) / 2);
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

#[tauri::command]
pub fn preview_hide() {
    for (_, thumb) in THUMBS.lock().drain(..) {
        let _ = unsafe { DwmUnregisterThumbnail(thumb) };
    }
}

/// Click on a preview: that window to the front.
#[tauri::command]
pub async fn window_focus(hwnd: isize) {
    preview_hide();
    let _ = tauri::async_runtime::spawn_blocking(move || apps::focus_window(win::hwnd(hwnd))).await;
}

/// The close button on a preview: asks the window to close (it may prompt to save).
#[tauri::command]
pub fn window_close(hwnd: isize) {
    let _ = unsafe { PostMessageW(Some(win::hwnd(hwnd)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

// ---------------------------------------------------------------- attention

const HSHELL_WINDOWACTIVATED: usize = 4;
const HSHELL_RUDEAPPACTIVATED: usize = 0x8004;
const HSHELL_FLASH: usize = 0x8006;

static SHELL_HOOK_MSG: OnceLock<u32> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();

#[derive(Serialize, Clone)]
struct Attention {
    /// Exe key of the app (`discord.exe`).
    key: String,
    on: bool,
}

/// Registers the dock window for shell notifications (on the UI thread).
pub fn init(app: &AppHandle, dock: HWND) {
    let _ = APP.set(app.clone());
    let msg = unsafe { RegisterWindowMessageW(windows::core::w!("SHELLHOOK")) };
    if msg != 0 && unsafe { RegisterShellHookWindow(dock) }.as_bool() {
        let _ = SHELL_HOOK_MSG.set(msg);
    }
}

/// Called by the dock's window procedure for every message.
pub fn on_message(msg: u32, wparam: WPARAM, lparam: LPARAM) {
    if SHELL_HOOK_MSG.get() != Some(&msg) {
        return;
    }
    let on = match wparam.0 {
        HSHELL_FLASH => true,
        HSHELL_WINDOWACTIVATED | HSHELL_RUDEAPPACTIVATED => false,
        _ => return,
    };
    let h = win::hwnd(lparam.0);
    if h.0.is_null() || h == shell::dock() {
        return;
    }
    // Resolving the exe opens the process: off the UI thread.
    std::thread::spawn(move || {
        let Some(key) = apps::window_key(win::hwnd(lparam.0)) else {
            return;
        };
        if let Some(app) = APP.get() {
            let _ = app.emit("apps://attention", Attention { key, on });
        }
    });
}
