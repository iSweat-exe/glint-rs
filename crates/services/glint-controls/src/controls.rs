// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Theme, notifications, keyboard layout, microphone, brightness, Recycle
//! Bin, and Windows' own actions.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use glint_core::feed::Feed;
use glint_platform::{process, registry, text, winrt};
use parking_lot::Mutex;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Globalization::{
    GetLocaleInfoEx, LCIDToLocaleName, LOCALE_SISO639LANGNAME2, LOCALE_SLOCALIZEDDISPLAYNAME,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, GetKeyboardLayoutList, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_A, VK_D, VK_LWIN, VK_N,
};
use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHQUERYRBINFO, SHQueryRecycleBinW};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, HWND_BROADCAST, PostMessageW, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, WM_INPUTLANGCHANGEREQUEST, WM_SETTINGCHANGE,
};
use windows::core::PCWSTR;

const NO_WINDOW: u32 = 0x0800_0000;
const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const TOASTS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const TOASTS: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";

#[derive(Clone, Debug, PartialEq)]
pub struct Controls {
    /// The keyboard's language, "FRA", and its name.
    pub language: Option<(String, String)>,
    /// The keyboard layouts installed.
    pub layouts: usize,
    pub light_theme: bool,
    /// Notifications are off.
    pub quiet: bool,
    /// None: no microphone.
    pub mic_muted: Option<bool>,
    /// 0..1; none: a screen Windows does not dim.
    pub brightness: Option<f32>,
    /// What the Recycle Bin holds: items, bytes.
    pub bin: Option<(i64, i64)>,
}

static FEED: Feed<Controls> = Feed::new("controls", Duration::from_millis(1500), || {
    winrt::multithreaded();
    Ok(Controls {
        language: language(),
        layouts: layouts(),
        light_theme: light_theme(),
        quiet: quiet(),
        mic_muted: mic()
            .and_then(|v| unsafe { v.GetMute().ok() })
            .map(|b| b.as_bool()),
        brightness: brightness(),
        bin: bin(),
    })
});

pub fn controls() -> Option<Arc<Controls>> {
    FEED.get()
}

/// Off the interface's thread, then read again.
fn act(name: &'static str, f: impl FnOnce() -> Result<(), String> + Send + 'static) {
    std::thread::spawn(move || {
        winrt::multithreaded();
        if let Err(e) = f() {
            log::warn!("{name}: {e}");
        }
        FEED.refresh();
    });
}

fn broadcast(area: &str) {
    let w = text::wide(area);
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            200,
            None,
        );
    }
}

fn light_theme() -> bool {
    registry::dword(THEME, "AppsUseLightTheme").unwrap_or(1) != 0
}

/// Windows' light or dark mode.
pub fn toggle_theme() {
    act("theme", || {
        let light = u32::from(!light_theme());
        registry::set_dword(THEME, "AppsUseLightTheme", light)?;
        registry::set_dword(THEME, "SystemUsesLightTheme", light)?;
        broadcast("ImmersiveColorSet");
        Ok(())
    });
}

fn quiet() -> bool {
    registry::dword(TOASTS_KEY, TOASTS) == Some(0)
}

/// Notifications, off or on again.
pub fn toggle_quiet() {
    act("do not disturb", || {
        registry::set_dword(TOASTS_KEY, TOASTS, u32::from(quiet()))?;
        broadcast("Notifications");
        Ok(())
    });
}

fn layouts() -> usize {
    usize::try_from(unsafe { GetKeyboardLayoutList(None) }).unwrap_or(0)
}

fn language() -> Option<(String, String)> {
    unsafe {
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let lang = (GetKeyboardLayout(thread).0 as usize & 0xffff) as u32;
        let mut name = [0u16; 85];
        if LCIDToLocaleName(lang, Some(&mut name), 0) <= 1 {
            return None;
        }
        let read = |what| {
            let mut buf = [0u16; 128];
            let len = GetLocaleInfoEx(PCWSTR(name.as_ptr()), what, Some(&mut buf));
            (len > 1).then(|| String::from_utf16_lossy(&buf[..len as usize - 1]))
        };
        let code = read(LOCALE_SISO639LANGNAME2)?.to_uppercase();
        Some((code, read(LOCALE_SLOCALIZEDDISPLAYNAME).unwrap_or_default()))
    }
}

/// The next keyboard layout, for the window in front.
pub fn next_language() {
    unsafe {
        // HKL_NEXT (1), as Win+Space.
        let front = GetForegroundWindow();
        let _ = PostMessageW(Some(front), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(1));
    }
    FEED.refresh();
}

fn mic() -> Option<IAudioEndpointVolume> {
    unsafe {
        let all: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let dev = all.GetDefaultAudioEndpoint(eCapture, eConsole).ok()?;
        dev.Activate(CLSCTX_ALL, None).ok()
    }
}

pub fn toggle_mic() {
    FEED.update(|c| c.mic_muted = c.mic_muted.map(|m| !m));
    act("microphone", || {
        let v = mic().ok_or("no microphone")?;
        unsafe {
            let muted = v.GetMute().map_err(|e| e.message())?.as_bool();
            v.SetMute(!muted, std::ptr::null()).map_err(|e| e.message())
        }
    });
}

/// The screen's brightness as last read or set, and when.
static BRIGHTNESS: Mutex<(Option<f32>, Option<Instant>)> = Mutex::new((None, None));

fn powershell(script: &str) -> Option<String> {
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(NO_WINDOW)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Asked to WMI, seldom: every 20 s (10 min for a screen that has none).
fn brightness() -> Option<f32> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (value, at) = *BRIGHTNESS.lock();
    let every = Duration::from_secs(if value.is_some() { 20 } else { 600 });
    if at.is_none_or(|t| t.elapsed() > every) && !BUSY.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            let v = powershell(
                "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness \
                 -ErrorAction Stop | Select-Object -First 1).CurrentBrightness",
            )
            .and_then(|s| s.parse::<f32>().ok());
            *BRIGHTNESS.lock() = (v.map(|v| v / 100.0), Some(Instant::now()));
            BUSY.store(false, Ordering::SeqCst);
            FEED.refresh();
        });
    }
    value
}

/// 0..1.
pub fn set_brightness(to: f32) {
    let to = to.clamp(0.0, 1.0);
    *BRIGHTNESS.lock() = (Some(to), Some(Instant::now()));
    FEED.update(|c| c.brightness = Some(to));
    // Only the last of a drag's many values is set.
    static TURN: AtomicUsize = AtomicUsize::new(0);
    let mine = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        if TURN.load(Ordering::SeqCst) == mine {
            let percent = (to * 100.0).round();
            powershell(&format!(
                "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods \
                 -ErrorAction Stop | Select-Object -First 1) | Invoke-CimMethod -MethodName \
                 WmiSetBrightness -Arguments @{{Timeout=1;Brightness={percent}}}"
            ));
        }
    });
}

fn bin() -> Option<(i64, i64)> {
    let mut info = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.ok()?;
    Some((info.i64NumItems, info.i64Size))
}

/// Empties the Recycle Bin: Windows asks to confirm first.
pub fn empty_bin() {
    std::thread::spawn(|| {
        winrt::single_threaded();
        let done = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) };
        if let Err(e) = done {
            log::warn!("recycle bin: {}", e.message());
        }
        FEED.refresh();
    });
}

fn tap(keys: &[VIRTUAL_KEY]) {
    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                ..Default::default()
            },
        },
    };
    let down = keys.iter().map(|k| key(*k, false));
    let up = keys.iter().rev().map(|k| key(*k, true));
    let all: Vec<INPUT> = down.chain(up).collect();
    unsafe { SendInput(&all, size_of::<INPUT>() as i32) };
}

/// Win+D.
pub fn show_desktop() {
    tap(&[VK_LWIN, VK_D]);
}

/// Win+A: the quick settings.
pub fn quick_settings() {
    tap(&[VK_LWIN, VK_A]);
}

/// Win+N: the notification centre.
pub fn notifications() {
    tap(&[VK_LWIN, VK_N]);
}

/// Windows' on-screen keyboard.
pub fn on_screen_keyboard() {
    process::open("osk.exe");
}

pub fn lock() {
    if let Err(e) = unsafe { LockWorkStation() } {
        log::warn!("lock: {}", e.message());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture {
    Window,
    Region,
    Screen,
}

/// Windows' snipping tool.
pub fn capture(what: Capture) {
    let mode = match what {
        Capture::Window => "Window",
        Capture::Region => "Rectangle",
        Capture::Screen => "Fullscreen",
    };
    process::open(&format!("ms-screenclip:?clippingMode={mode}"));
}
