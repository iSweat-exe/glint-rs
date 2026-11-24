//! System controls behind the system widgets: volume and microphone, display
//! brightness, light/dark theme, notifications on/off, keyboard layout,
//! Recycle Bin, and one-shot shell actions (Show Desktop, Notification
//! Center, on-screen keyboard, screenshots, wallpaper of the day).
//!
//! State is read by the `controls` provider; changes go through
//! `system_action`. Everything is Win32/COM, no extra dependency.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

use parking_lot::Mutex;
use serde_json::{Value, json};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    EDataFlow, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STGM_READ,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, VK_D, VK_LWIN, VK_N};
use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHQUERYRBINFO, SHQueryRecycleBinW};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, HWND_BROADCAST, PostMessageW, SMTO_ABORTIFHUNG,
    SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageTimeoutW, SystemParametersInfoW,
    WM_INPUTLANGCHANGEREQUEST, WM_SETTINGCHANGE,
};
use windows::core::PCWSTR;

use crate::providers::Provider;
use crate::win;

const NO_WINDOW: u32 = 0x0800_0000;

// ---------------------------------------------------------------- registry

fn reg_dword(key: &str, name: &str) -> Option<u32> {
    let (k, n) = (win::wide(key), win::wide(name));
    let mut v = 0u32;
    let mut size = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            win::pcwstr(&k),
            win::pcwstr(&n),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as *mut _),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    Some(v)
}

fn set_reg_dword(key: &str, name: &str, value: u32) -> Result<(), String> {
    let (k, n) = (win::wide(key), win::wide(name));
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            win::pcwstr(&k),
            win::pcwstr(&n),
            REG_DWORD.0,
            Some(&value as *const u32 as *const _),
            4,
        )
    }
    .ok()
    .map_err(|e| e.to_string())
}

fn broadcast(area: &str) {
    let w = win::wide(area);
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

const THEME_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const TOASTS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const TOASTS: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";

fn light_theme() -> bool {
    reg_dword(THEME_KEY, "AppsUseLightTheme").unwrap_or(1) != 0
}

fn set_theme(light: bool) -> Result<(), String> {
    set_reg_dword(THEME_KEY, "AppsUseLightTheme", light as u32)?;
    set_reg_dword(THEME_KEY, "SystemUsesLightTheme", light as u32)?;
    broadcast("ImmersiveColorSet");
    Ok(())
}

/// Notifications silenced (the "Get notifications" master switch is off).
fn dnd() -> bool {
    reg_dword(TOASTS_KEY, TOASTS) == Some(0)
}

fn set_dnd(on: bool) -> Result<(), String> {
    set_reg_dword(TOASTS_KEY, TOASTS, if on { 0 } else { 1 })?;
    broadcast("Notifications");
    Ok(())
}

// ---------------------------------------------------------------- keyboard layout

/// Three-letter code of the foreground window's layout, as the taskbar shows it ("ENG", "FRA").
fn language() -> Option<(String, String)> {
    use windows::Win32::Globalization::{
        GetLocaleInfoEx, LCIDToLocaleName, LOCALE_SISO639LANGNAME2, LOCALE_SLOCALIZEDDISPLAYNAME,
    };
    unsafe {
        let fg = GetForegroundWindow();
        let thread = GetWindowThreadProcessId(fg, None);
        let hkl = GetKeyboardLayout(thread);
        let lang = (hkl.0 as usize & 0xffff) as u32;
        let mut name = [0u16; 85];
        let n = LCIDToLocaleName(lang, Some(&mut name), 0);
        if n <= 1 {
            return None;
        }
        let read = |what| {
            let mut buf = [0u16; 128];
            let len = GetLocaleInfoEx(PCWSTR(name.as_ptr()), what, Some(&mut buf));
            (len > 1).then(|| String::from_utf16_lossy(&buf[..len as usize - 1]))
        };
        let code = read(LOCALE_SISO639LANGNAME2)?.to_uppercase();
        let label = read(LOCALE_SLOCALIZEDDISPLAYNAME).unwrap_or_default();
        Some((code, label))
    }
}

fn next_language() {
    unsafe {
        let fg = GetForegroundWindow();
        // HKL_NEXT (1): the next installed layout, as Win+Space does.
        let _ = PostMessageW(Some(fg), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(1));
    }
}

// ---------------------------------------------------------------- audio

fn endpoint(flow: EDataFlow) -> Option<IMMDevice> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        en.GetDefaultAudioEndpoint(flow, eConsole).ok()
    }
}

fn volume_of(dev: &IMMDevice) -> Option<IAudioEndpointVolume> {
    unsafe { dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok() }
}

/// Short device name ("Speakers", "Headphones").
fn device_name(dev: &IMMDevice) -> Option<String> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_DeviceDesc;
    unsafe {
        let store = dev.OpenPropertyStore(STGM_READ).ok()?;
        let v = store.GetValue(&PKEY_Device_DeviceDesc).ok()?;
        let s = v.to_string();
        (!s.is_empty()).then_some(s)
    }
}

fn output() -> Option<Value> {
    let dev = endpoint(eRender)?;
    let vol = volume_of(&dev)?;
    let (level, muted) = unsafe {
        (
            vol.GetMasterVolumeLevelScalar().ok()?,
            vol.GetMute().ok()?.as_bool(),
        )
    };
    Some(
        json!({ "name": device_name(&dev).unwrap_or_else(|| "Speakers".into()), "percent": (level * 100.0).round(), "muted": muted }),
    )
}

fn mic_muted() -> Option<bool> {
    let vol = volume_of(&endpoint(eCapture)?)?;
    unsafe { vol.GetMute().ok().map(|b| b.as_bool()) }
}

fn set_volume(percent: f64) -> Result<(), String> {
    let vol = endpoint(eRender)
        .and_then(|d| volume_of(&d))
        .ok_or("no audio output")?;
    unsafe {
        vol.SetMasterVolumeLevelScalar((percent / 100.0).clamp(0.0, 1.0) as f32, std::ptr::null())
            .map_err(|e| e.to_string())?;
        if percent > 0.0 {
            let _ = vol.SetMute(false, std::ptr::null());
        }
    }
    Ok(())
}

fn toggle_mute(flow: EDataFlow) -> Result<(), String> {
    let vol = endpoint(flow)
        .and_then(|d| volume_of(&d))
        .ok_or("no audio device")?;
    unsafe {
        let m = vol.GetMute().map_err(|e| e.to_string())?.as_bool();
        vol.SetMute(!m, std::ptr::null()).map_err(|e| e.to_string())
    }
}

// ---------------------------------------------------------------- brightness

/// WMI brightness (laptop panels); read in the background, it takes a while.
struct Brightness {
    value: Mutex<Option<f64>>,
    read_at: Mutex<Option<Instant>>,
    busy: AtomicBool,
}

fn brightness() -> &'static Brightness {
    static B: OnceLock<Brightness> = OnceLock::new();
    B.get_or_init(|| Brightness {
        value: Mutex::new(None),
        read_at: Mutex::new(None),
        busy: AtomicBool::new(false),
    })
}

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

/// A PC whose screens expose no WMI brightness (most desktops) is asked again
/// this rarely: every read starts a PowerShell process.
const NO_PANEL_RETRY: Duration = Duration::from_secs(10 * 60);

fn brightness_now() -> Option<f64> {
    let b = brightness();
    let every = if b.value.lock().is_some() {
        Duration::from_secs(20)
    } else {
        NO_PANEL_RETRY
    };
    let stale = b.read_at.lock().is_none_or(|t| t.elapsed() > every);
    if stale && !b.busy.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            let b = brightness();
            let v = powershell("(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness -ErrorAction Stop | Select-Object -First 1).CurrentBrightness")
                .and_then(|s| s.parse::<f64>().ok());
            *b.value.lock() = v;
            *b.read_at.lock() = Some(Instant::now());
            b.busy.store(false, Ordering::SeqCst);
        });
    }
    *b.value.lock()
}

fn set_brightness(percent: f64) {
    let p = percent.clamp(0.0, 100.0).round();
    *brightness().value.lock() = Some(p);
    *brightness().read_at.lock() = Some(Instant::now());
    // Only the last of a burst of slider moves actually runs.
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let me = SEQ.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        if SEQ.load(Ordering::SeqCst) != me {
            return;
        }
        let _ = powershell(&format!(
            "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods -ErrorAction Stop | Select-Object -First 1) | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness={p}}}"
        ));
    });
}

// ---------------------------------------------------------------- recycle bin

fn bin() -> Value {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    match unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) } {
        Ok(()) => json!({ "items": info.i64NumItems, "bytes": info.i64Size }),
        Err(_) => Value::Null,
    }
}

// ---------------------------------------------------------------- wallpaper

fn current_wallpaper() -> Option<String> {
    let mut buf = [0u16; 520];
    unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .ok()?;
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let p = String::from_utf16_lossy(&buf[..end]);
    (!p.is_empty()).then_some(p)
}

/// Longest side of the wallpaper preview (physical px): the widget is at most
/// two dock cells wide, so this stays sharp at 2x.
const WALLPAPER_PREVIEW: i32 = 640;
/// Without a shell thumbnail, a picture up to this size is sent as it is.
const WALLPAPER_RAW_MAX: u64 = 2 * 1024 * 1024;

/// The desktop picture for the wallpaper widget, as a data URL.
#[tauri::command]
pub async fn wallpaper_current() -> Option<String> {
    tauri::async_runtime::spawn_blocking(wallpaper_preview)
        .await
        .ok()
        .flatten()
}

/// A small preview of the desktop picture, kept until the file changes. It
/// used to be the whole file (up to 24 MB, ~32 MB as base64), cached here for
/// good, cloned and sent to the page again on every poll of the widget.
pub(crate) fn wallpaper_preview() -> Option<String> {
    use base64::Engine;
    /// (path, size, modified) of the picture, and its preview.
    type Stamped = Option<((String, u64, SystemTime), String)>;
    static LAST: Mutex<Stamped> = Mutex::new(None);
    let path = current_wallpaper()?;
    let meta = std::fs::metadata(&path).ok()?;
    // The path alone is not enough: "Next wallpaper" rewrites the same files.
    let stamp = (path.clone(), meta.len(), meta.modified().ok()?);
    if let Some((at, url)) = LAST.lock().as_ref()
        && *at == stamp
    {
        return Some(url.clone());
    }
    let url = match crate::apps::thumbnail(&path, WALLPAPER_PREVIEW) {
        Some(url) => url,
        None if meta.len() <= WALLPAPER_RAW_MAX => {
            let bytes = std::fs::read(&path).ok()?;
            let mime = if path.to_lowercase().ends_with(".png") {
                "image/png"
            } else {
                "image/jpeg"
            };
            format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(&bytes)
            )
        }
        None => return None,
    };
    *LAST.lock() = Some((stamp, url.clone()));
    Some(url)
}

/// Bing keeps its picture of the day for the last eight days.
const BING_DAYS: usize = 8;

/// The last eight Bing pictures of the day, newest first.
fn bing_archive() -> Result<Vec<Value>, String> {
    let meta = crate::web::get_text(&format!(
        "https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n={BING_DAYS}&mkt=en-US"
    ))?;
    let v: Value = serde_json::from_str(&meta).map_err(|e| e.to_string())?;
    Ok(v["images"].as_array().cloned().unwrap_or_default())
}

/// A picture's address base, checked to stay on bing.com.
fn bing_base(image: &Value) -> Result<&str, String> {
    let base = image["urlbase"].as_str().ok_or("no picture")?;
    if base.starts_with("/th?id=") {
        Ok(base)
    } else {
        Err("unexpected picture address".into())
    }
}

#[derive(serde::Serialize)]
pub struct BingPicture {
    idx: usize,
    title: String,
    copyright: String,
    /// A small version on bing.com, for the panel's grid.
    thumb: String,
    /// It is the desktop picture right now.
    current: bool,
}

/// The Wallpaper Gallery panel: the last eight pictures of the day.
#[tauri::command]
pub async fn wallpaper_gallery() -> Result<Vec<BingPicture>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let now = current_wallpaper().unwrap_or_default().to_lowercase();
        let list = bing_archive()?;
        Ok(list
            .iter()
            .enumerate()
            .filter_map(|(idx, img)| {
                let base = bing_base(img).ok()?;
                Some(BingPicture {
                    idx,
                    title: img["title"].as_str().unwrap_or("").to_string(),
                    copyright: img["copyright"].as_str().unwrap_or("").to_string(),
                    thumb: format!("https://www.bing.com{base}_400x240.jpg"),
                    current: now.ends_with(&format!("bing-{idx}.jpg")),
                })
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Sets one of the last eight pictures of the day (0 = today) as the wallpaper.
#[tauri::command]
pub async fn wallpaper_apply(idx: usize) -> Result<(), String> {
    if idx >= BING_DAYS {
        return Err("no such picture".into());
    }
    tauri::async_runtime::spawn_blocking(move || apply_bing(idx))
        .await
        .map_err(|e| e.to_string())?
}

/// Sets the next Bing picture of the day (the last eight, in turn) as the wallpaper.
fn next_wallpaper() -> Result<(), String> {
    static IDX: AtomicUsize = AtomicUsize::new(0);
    apply_bing(IDX.fetch_add(1, Ordering::SeqCst) % BING_DAYS)
}

fn apply_bing(idx: usize) -> Result<(), String> {
    let meta = crate::web::get_text(&format!(
        "https://www.bing.com/HPImageArchive.aspx?format=js&idx={idx}&n=1&mkt=en-US"
    ))?;
    let v: Value = serde_json::from_str(&meta).map_err(|e| e.to_string())?;
    let base = bing_base(&v["images"][0])?;
    let bytes = crate::web::get_bytes(&format!("https://www.bing.com{base}_UHD.jpg"))?;
    let dir = crate::migrate::local_dir().join("wallpapers");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("bing-{idx}.jpg"));
    std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    let w = win::wide(&file.to_string_lossy());
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(w.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- provider

pub struct ControlsProvider;

impl Provider for ControlsProvider {
    fn id(&self) -> &'static str {
        "controls"
    }
    fn default_interval(&self) -> Duration {
        Duration::from_millis(1500)
    }
    fn snapshot(&self) -> Result<Value, String> {
        let lang = language();
        Ok(json!({
            "language": lang.as_ref().map(|l| l.0.clone()),
            "languageName": lang.map(|l| l.1),
            "theme": if light_theme() { "light" } else { "dark" },
            "dnd": dnd(),
            "output": output(),
            "micMuted": mic_muted(),
            "brightness": brightness_now(),
            "bin": bin(),
        }))
    }
}

// ---------------------------------------------------------------- actions

fn keys(k: &[windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY]) {
    unsafe { crate::apps::key_tap(k) }
}

#[tauri::command]
pub async fn system_action(action: String, value: Option<f64>) -> Result<(), String> {
    match action.as_str() {
        "show-desktop" => keys(&[VK_LWIN, VK_D]),
        "notifications" => keys(&[VK_LWIN, VK_N]),
        "keyboard" => crate::apps::launch("osk.exe", None)?,
        "lock" => unsafe { windows::Win32::System::Shutdown::LockWorkStation() }
            .map_err(|e| e.to_string())?,
        "screenshot-window" => crate::apps::launch("ms-screenclip:?clippingMode=Window", None)?,
        "screenshot-region" => crate::apps::launch("ms-screenclip:?clippingMode=Rectangle", None)?,
        "screenshot-screen" => crate::apps::launch("ms-screenclip:?clippingMode=Fullscreen", None)?,
        "theme-toggle" => set_theme(!light_theme())?,
        "dnd-toggle" => set_dnd(!dnd())?,
        "language-next" => next_language(),
        "volume" => set_volume(value.ok_or("missing value")?)?,
        "mute-output" => toggle_mute(eRender)?,
        "mute-mic" => toggle_mute(eCapture)?,
        "brightness" => set_brightness(value.ok_or("missing value")?),
        // Windows asks for confirmation itself (no SHERB_NOCONFIRMATION).
        "empty-bin" => unsafe { SHEmptyRecycleBinW(Some(HWND::default()), PCWSTR::null(), 0) }
            .map_err(|e| e.to_string())?,
        "wallpaper-next" => next_wallpaper()?,
        _ => return Err(format!("unknown action '{action}'")),
    }
    Ok(())
}

/// Opens a web address or an existing folder/file (the Search widget), or
/// starts a Steam game (the Steam widget).
#[tauri::command]
pub fn system_open(target: String) -> Result<(), String> {
    let t = target.trim();
    let web = t.starts_with("https://") || t.starts_with("http://");
    let path = std::path::Path::new(t);
    if !web && !steam_game(t) && !(path.is_absolute() && path.exists()) {
        return Err("only web addresses and existing paths can be opened".into());
    }
    if t.contains('\0') {
        return Err("invalid target".into());
    }
    crate::apps::launch(t, None)
}

/// `steam://rungameid/<appid>` and nothing else: other steam:// commands can
/// uninstall games or change Steam settings, so they stay out of reach.
fn steam_game(t: &str) -> bool {
    t.strip_prefix("steam://rungameid/")
        .is_some_and(|id| (1..=10).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::steam_game;

    #[test]
    fn only_plain_steam_game_launches() {
        assert!(steam_game("steam://rungameid/620"));
        for bad in [
            "steam://rungameid/",
            "steam://rungameid/620/x",
            "steam://uninstall/620",
            "steam://rungameid/620 -x",
            "steam://rungameid/12345678901",
        ] {
            assert!(!steam_game(bad), "{bad}");
        }
    }
}
