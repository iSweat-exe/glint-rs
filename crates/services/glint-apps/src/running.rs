// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The apps with a window open.

use std::collections::HashMap;

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PWSTR, w};

use crate::installed::installed_name;
use crate::{App, file_key};

/// Processes with windows that are not apps a dock shows.
const IGNORED: &[&str] = &[
    "explorer.exe",
    "glint.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
    "shellexperiencehost.exe",
    "searchhost.exe",
    "startmenuexperiencehost.exe",
    "lockapp.exe",
];

/// The apps with a window open, by exe (lowercase file name).
pub type Running = HashMap<String, RunningApp>;

/// An app with a window open.
#[derive(Clone, Debug, PartialEq)]
pub struct RunningApp {
    hwnd: isize,
    exe: String,
    /// The id of a packaged (Store) app.
    id: Option<String>,
}

impl RunningApp {
    /// What the app is started by: a packaged app by its id, which outlives
    /// its updates (its exe's folder carries the version).
    pub(crate) fn path(&self) -> String {
        match &self.id {
            Some(id) => format!(r"shell:AppsFolder\{id}"),
            None => self.exe.clone(),
        }
    }
}

/// Apps with a window open that are not pinned (`RunningApps.tsx`).
pub fn running_unpinned(running: &Running, pinned: &[String]) -> Vec<App> {
    let mut out: Vec<App> = running
        .iter()
        .filter(|(key, _)| !pinned.contains(key) && !IGNORED.contains(&key.as_str()))
        .map(|(key, r)| {
            let path = r.path();
            let name = installed_name(&path).unwrap_or_else(|| {
                let mut chars = key.trim_end_matches(".exe").chars();
                chars
                    .next()
                    .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
            });
            let mut a = App::new(&name, path, vec![key.clone()]);
            a.pinned = false;
            a.running = true;
            a
        })
        .collect();
    // By exe, not by name: names come once Start's apps are listed, and the
    // icons must not move then.
    out.sort_by(|a, b| a.matches.cmp(&b.matches));
    out
}

/// What runs now, for every window a taskbar would show.
pub fn running_now() -> Running {
    let mut out = HashMap::new();
    for hwnd in windows() {
        let Some(owner) = app_window(hwnd) else {
            continue;
        };
        if let Some((exe, id)) = process_of(owner) {
            out.entry(file_key(&exe)).or_insert(RunningApp {
                hwnd: hwnd.0 as isize,
                exe,
                id,
            });
        }
    }
    out
}

/// Visible, titled, unowned windows, front first.
fn windows() -> Vec<HWND> {
    unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> BOOL {
        unsafe { (*(lp.0 as *mut Vec<HWND>)).push(hwnd) };
        BOOL(1)
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize));
    }
    all.retain(|h| is_app_window(*h));
    all
}

fn is_app_window(hwnd: HWND) -> bool {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if !IsWindowVisible(hwnd).as_bool()
            || GetWindowTextLengthW(hwnd) == 0
            || ex & WS_EX_TOOLWINDOW.0 != 0
            || GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.0.is_null())
        {
            return false;
        }
        // Suspended Store apps keep a window that does not show.
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            size_of::<u32>() as u32,
        );
        cloaked == 0
    }
}

/// The window of the app itself: a Store app's is inside a frame that belongs
/// to `ApplicationFrameHost.exe`.
fn app_window(hwnd: HWND) -> Option<HWND> {
    let (exe, _) = process_of(hwnd)?;
    if file_key(&exe) != "applicationframehost.exe" {
        return Some(hwnd);
    }
    unsafe { FindWindowExW(Some(hwnd), None, w!("Windows.UI.Core.CoreWindow"), None) }.ok()
}

/// The exe of a window's process, and its id if it is a packaged app.
fn process_of(hwnd: HWND) -> Option<(String, Option<String>)> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let exe = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .ok()
        .map(|()| String::from_utf16_lossy(&buf[..len as usize]));
        let mut len = buf.len() as u32;
        let id = GetApplicationUserModelId(process, &mut len, Some(PWSTR(buf.as_mut_ptr())))
            .is_ok()
            // The length counts the final zero.
            .then(|| String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]))
            .filter(|id| !id.is_empty());
        let _ = CloseHandle(process);
        Some((exe?, id))
    }
}

/// Every app window, front first, and its exe (lowercase file name).
pub(crate) fn all_windows() -> Vec<(HWND, String)> {
    windows()
        .into_iter()
        .filter_map(|h| Some((h, window_key(h)?)))
        .collect()
}

/// The exe (lowercase file name) of the app a window belongs to.
pub(crate) fn window_key(hwnd: HWND) -> Option<String> {
    let (exe, _) = process_of(app_window(hwnd)?)?;
    Some(file_key(&exe))
}

pub(crate) fn window_of(app: &App) -> Option<HWND> {
    all_windows()
        .into_iter()
        .find(|(_, key)| app.matches.contains(key))
        .map(|w| w.0)
}

/// The window of the app started by `path`, if one is open.
pub(crate) fn window_of_path(path: &str) -> Option<HWND> {
    running_now()
        .into_values()
        .find(|r| r.exe.eq_ignore_ascii_case(path) || r.path().eq_ignore_ascii_case(path))
        .map(|r| HWND(r.hwnd as *mut _))
}
