//! Pinned / running applications: window enumeration, icon extraction,
//! launch-or-focus, and a first-run list of sensible pins.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, UNIX_EPOCH};

use base64::Engine;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HWND, LPARAM, SIZE};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LWIN,
    VK_MENU,
};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    SIIGBF_THUMBNAILONLY, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindow,
    GetWindowLongPtrW, GetWindowTextLengthW, IsIconic, IsWindowVisible, SW_MINIMIZE, SW_RESTORE,
    SW_SHOWNORMAL, SetForegroundWindow, ShowWindow, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, w};

use crate::win;

pub const START_MENU: &str = "shell:start";

#[derive(Clone, Debug)]
pub struct RunningWindow {
    pub hwnd: isize,
    /// Lower-cased exe file name, e.g. `code.exe`.
    pub key: String,
    /// Full executable path.
    pub exe: String,
}

/// Store apps run inside `ApplicationFrameHost.exe`: the real app is the
/// process owning its `Windows.UI.Core.CoreWindow` child.
fn uwp_exe(frame: HWND) -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
    let child =
        unsafe { FindWindowExW(Some(frame), None, w!("Windows.UI.Core.CoreWindow"), None) }.ok()?;
    win::window_exe(child)
}

/// Exe key (`code.exe`) of the app a window belongs to, resolving Store apps
/// hosted in `ApplicationFrameHost.exe` to the real app.
pub fn window_key(h: HWND) -> Option<String> {
    let mut exe = win::window_exe(h)?;
    if win::file_key(&exe) == "applicationframehost.exe" {
        exe = uwp_exe(h)?;
    }
    Some(win::file_key(&exe))
}

/// Exe keys whose windows belong to `app` (its own, plus its `match` list).
pub fn app_keys(app: &AppRef) -> Vec<String> {
    let mut keys: Vec<String> = app.matches.iter().map(|m| m.to_lowercase()).collect();
    keys.push(win::file_key(&app.path));
    keys
}

/// Brings a window to the front, restoring it if minimized.
pub fn focus_window(h: HWND) {
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        if !SetForegroundWindow(h).as_bool() {
            // Foreground lock fallback: a synthetic Alt tap grants the right.
            key_tap(&[VK_MENU]);
            let _ = SetForegroundWindow(h);
        }
    }
}

/// Top-level, user-facing windows in z-order (front first).
pub fn running_windows() -> Vec<RunningWindow> {
    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(lparam.0 as *mut Vec<isize>);
            out.push(hwnd.0 as isize);
            true.into()
        }
    }
    let mut handles: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut handles as *mut _ as isize));
    }
    let own_pid = std::process::id();
    handles
        .into_iter()
        .filter_map(|raw| {
            let h = win::hwnd(raw);
            unsafe {
                if !IsWindowVisible(h).as_bool() || GetWindowTextLengthW(h) == 0 {
                    return None;
                }
                if GetWindow(h, GW_OWNER).is_ok_and(|o| !o.0.is_null()) {
                    return None;
                }
                if GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as isize != 0 {
                    return None;
                }
                let mut cloaked = 0u32;
                let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
                if cloaked != 0 {
                    return None;
                }
                let mut class = [0u16; 64];
                let n = GetClassNameW(h, &mut class) as usize;
                let class = String::from_utf16_lossy(&class[..n]);
                if matches!(
                    class.as_str(),
                    "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
                ) {
                    return None;
                }
                let mut pid = 0u32;
                windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(
                    h,
                    Some(&mut pid),
                );
                if pid == own_pid {
                    return None;
                }
            }
            let mut exe = win::window_exe(h)?;
            if win::file_key(&exe) == "applicationframehost.exe" {
                exe = uwp_exe(h)?;
            }
            Some(RunningWindow {
                hwnd: raw,
                key: win::file_key(&exe),
                exe,
            })
        })
        .collect()
}

// ---------------------------------------------------------------- icons

/// Recently served icons, newest last. Failures are not cached: the shell
/// often has no icon yet for an app right after login or install, and the
/// next request retries. Bounded: each entry is a 256 px PNG data URL, and
/// the app picker asks for every installed app; the disk cache below makes
/// an evicted icon a file read, not a new extraction.
#[derive(Default)]
struct IconCache {
    map: HashMap<String, String>,
    order: VecDeque<String>,
}

const ICON_CACHE_MAX: usize = 160;

impl IconCache {
    fn get(&self, path: &str) -> Option<String> {
        self.map.get(path).cloned()
    }

    fn insert(&mut self, path: String, icon: String) {
        if self.map.insert(path.clone(), icon).is_none() {
            self.order.push_back(path);
        }
        while self.order.len() > ICON_CACHE_MAX {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            }
        }
    }
}

fn icon_cache() -> &'static Mutex<IconCache> {
    static C: OnceLock<Mutex<IconCache>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// Icons kept on disk between launches (%LOCALAPPDATA%\app.glint.dock\icons),
/// so the dock paints from a file read instead of asking the shell again.
static DISK_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Store-app icons have no file to date-check: re-extract them after a week.
const DISK_TTL: Duration = Duration::from_secs(7 * 24 * 3600);

pub fn init_icon_cache(dir: PathBuf) {
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = DISK_DIR.set(dir);
    }
}

/// Cache file for a path. A file path's key includes its modified time, so an
/// updated exe or shortcut gets a fresh icon; stale files are simply orphaned.
fn disk_entry(path: &str) -> Option<(PathBuf, bool)> {
    let dir = DISK_DIR.get()?;
    let mtime = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    // FNV-1a: stable across builds, unlike std's hasher. The size is part of
    // the key, so icons cached at an older, smaller size are not served again.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let size = (ICON_SIZE as u32).to_le_bytes();
    for b in path
        .to_lowercase()
        .bytes()
        .chain(mtime.unwrap_or(0).to_le_bytes())
        .chain(size)
    {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    Some((dir.join(format!("{h:016x}.png")), mtime.is_some()))
}

const DATA_URL: &str = "data:image/png;base64,";

fn disk_read(path: &str) -> Option<String> {
    let (file, dated) = disk_entry(path)?;
    if !dated {
        let age = std::fs::metadata(&file)
            .and_then(|m| m.modified())
            .ok()?
            .elapsed()
            .unwrap_or_default();
        if age > DISK_TTL {
            return None;
        }
    }
    let png = std::fs::read(file).ok()?;
    Some(format!(
        "{DATA_URL}{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

fn disk_write(path: &str, url: &str) {
    let Some((file, _)) = disk_entry(path) else {
        return;
    };
    let Some(png) = url
        .strip_prefix(DATA_URL)
        .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok())
    else {
        return;
    };
    // Write then rename: a crash mid-write never leaves a truncated PNG behind.
    let tmp = file.with_extension("tmp");
    if std::fs::write(&tmp, png).is_ok() {
        let _ = std::fs::rename(&tmp, &file);
    }
}

/// Memory, then disk, then the shell (saving the result to both caches).
fn cached_icon(path: &str) -> Option<String> {
    if let Some(hit) = disk_read(path) {
        return Some(hit);
    }
    let icon = extract_icon(path, ICON_SIZE)?;
    disk_write(path, &icon);
    Some(icon)
}

/// Extraction size (physical px). The dock magnifies icons to ~2x their
/// resting size on high-DPI screens: 256 keeps them sharp at the peak, where
/// 128 was visibly upscaled.
const ICON_SIZE: i32 = 256;

/// An old exe may only carry a 32 or 48 px icon: the shell then centres it in
/// the 256 px canvas, and the dock would show a tiny glyph in a big tile.
/// When the visible pixels fill less than this share of the canvas, crop to
/// them (the browser scales the crop up, softer but at the right size).
const TINY_CONTENT: f64 = 0.4;

/// Crops a centred small icon out of a mostly transparent canvas; anything
/// that already fills its canvas is returned untouched.
fn crop_tiny(w: u32, h: u32, px: Vec<u8>) -> (u32, u32, Vec<u8>) {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            if px[((y * w + x) * 4 + 3) as usize] > 8 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return (w, h, px);
    }
    let extent = (x1 - x0).max(y1 - y0);
    if extent as f64 >= w.min(h) as f64 * TINY_CONTENT {
        return (w, h, px);
    }
    // Square around the content's centre, with the usual ~6% icon margin.
    let side = ((extent as f64 * 1.12).round() as u32).clamp(1, w.min(h));
    let cx = (x0 + x1) / 2;
    let cy = (y0 + y1) / 2;
    let left = cx.saturating_sub(side / 2).min(w - side);
    let top = cy.saturating_sub(side / 2).min(h - side);
    let mut out = Vec::with_capacity((side * side * 4) as usize);
    for y in top..top + side {
        let row = ((y * w + left) * 4) as usize;
        out.extend_from_slice(&px[row..row + (side * 4) as usize]);
    }
    (side, side, out)
}

/// Shell icon of a file or `shell:AppsFolder\<AUMID>` entry, as a PNG data URL.
fn extract_icon(path: &str, size: i32) -> Option<String> {
    // The shell icon cache hands out generic icons under concurrent first use:
    // extract one at a time.
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wpath = win::wide(path);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(win::pcwstr(&wpath), None).ok()?;
        let hbmp = factory
            .GetImage(
                SIZE { cx: size, cy: size },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?;
        let rgba = bitmap_rgba(hbmp);
        let _ = DeleteObject(hbmp.into());
        let (w, h, px) = rgba?;
        let (w, h, px) = crop_tiny(w, h, px);
        let png = encode_png(w, h, &px, png::ColorType::Rgba)?;
        Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        ))
    }
}

/// Shell thumbnail of a picture (what Explorer shows), shrunk to fit `size`
/// px, as an opaque PNG data URL.
pub fn thumbnail(path: &str, size: i32) -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wpath = win::wide(path);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(win::pcwstr(&wpath), None).ok()?;
        let hbmp = factory
            .GetImage(SIZE { cx: size, cy: size }, SIIGBF_THUMBNAILONLY)
            .ok()?;
        let rgba = bitmap_rgba(hbmp);
        let _ = DeleteObject(hbmp.into());
        let (w, h, px) = rgba?;
        let rgb: Vec<u8> = px
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        let png = encode_png(w, h, &rgb, png::ColorType::Rgb)?;
        Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        ))
    }
}

unsafe fn bitmap_rgba(hbmp: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(
            hbmp.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as _),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            dc,
            hbmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as _),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        // BGRA premultiplied -> RGBA straight alpha.
        for px in buf.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            let un = |c: u8| {
                if a > 0 && a < 255 {
                    (c as u32 * 255 / a).min(255) as u8
                } else {
                    c
                }
            };
            let (b, g, r) = (px[0], px[1], px[2]);
            px[0] = un(r);
            px[1] = un(g);
            px[2] = un(b);
        }
        Some((w as u32, h as u32, buf))
    }
}

fn encode_png(w: u32, h: u32, pixels: &[u8], color: png::ColorType) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(color);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(pixels).ok()?;
    }
    Some(out)
}

// ---------------------------------------------------------------- activation

pub(crate) unsafe fn key_tap(keys: &[VIRTUAL_KEY]) {
    unsafe {
        let mut inputs: Vec<INPUT> = Vec::new();
        let mk = |vk: VIRTUAL_KEY, up: bool| INPUT {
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
        for &k in keys {
            inputs.push(mk(k, false));
        }
        for &k in keys.iter().rev() {
            inputs.push(mk(k, true));
        }
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

pub fn launch(path: &str, args: Option<&str>) -> Result<(), String> {
    let file = win::wide(path);
    let params = args.map(win::wide);
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            win::pcwstr(&file),
            params
                .as_ref()
                .map(|p| win::pcwstr(p))
                .unwrap_or(windows::core::PCWSTR::null()),
            None,
            SW_SHOWNORMAL,
        )
    };
    if r.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("could not launch {path}"))
    }
}

// ---------------------------------------------------------------- commands

#[derive(Deserialize)]
pub struct AppRef {
    pub path: String,
    pub args: Option<String>,
    /// Extra exe names whose windows belong to this app (e.g. `windowsterminal.exe`).
    #[serde(default, rename = "match")]
    pub matches: Vec<String>,
}

#[derive(Serialize)]
pub struct PinnedApp {
    pub name: String,
    pub path: String,
    #[serde(rename = "match", skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<String>,
}

#[tauri::command]
pub async fn app_icon(path: String) -> Option<String> {
    if path == START_MENU {
        return None;
    }
    if let Some(hit) = icon_cache().lock().get(&path) {
        return Some(hit);
    }
    let p = path.clone();
    let icon = tauri::async_runtime::spawn_blocking(move || cached_icon(&p))
        .await
        .ok()
        .flatten();
    if let Some(i) = &icon {
        icon_cache().lock().insert(path, i.clone());
    }
    icon
}

/// Click on a dock icon: focus (or minimize) its window, otherwise launch it.
/// Async + blocking pool: enumerating windows and opening every owning process
/// takes long enough to stall the UI thread a sync command would run on.
#[tauri::command]
pub async fn app_activate(app: AppRef) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || activate(app))
        .await
        .map_err(|e| e.to_string())?
}

fn activate(app: AppRef) -> Result<(), String> {
    if app.path == START_MENU {
        unsafe { key_tap(&[VK_LWIN]) };
        return Ok(());
    }
    let keys = app_keys(&app);
    let wins: Vec<_> = running_windows()
        .into_iter()
        .filter(|w| keys.contains(&w.key))
        .collect();
    let Some(front) = wins.first() else {
        return launch(&app.path, app.args.as_deref());
    };
    unsafe {
        let fg = GetForegroundWindow();
        if wins.iter().any(|w| w.hwnd == fg.0 as isize) {
            let _ = ShowWindow(fg, SW_MINIMIZE);
            return Ok(());
        }
    }
    focus_window(win::hwnd(front.hwnd));
    Ok(())
}

/// First-run pins: Start + common apps that actually exist on this machine.
#[tauri::command]
pub fn default_pins() -> Vec<PinnedApp> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let (local, pf, pf86, windir) = (
        env("LOCALAPPDATA"),
        env("ProgramFiles"),
        env("ProgramFiles(x86)"),
        env("WINDIR"),
    );
    let exists = |p: &str| std::path::Path::new(p).exists();
    let mut out = vec![PinnedApp {
        name: "Start".into(),
        path: START_MENU.into(),
        matches: vec![],
    }];
    let mut push = |name: &str, path: String, matches: &[&str]| {
        out.push(PinnedApp {
            name: name.into(),
            path,
            matches: matches.iter().map(|s| s.to_string()).collect(),
        })
    };

    push("File Explorer", format!("{windir}\\explorer.exe"), &[]);
    for p in [
        format!("{local}\\Programs\\Microsoft VS Code\\Code.exe"),
        format!("{pf}\\Microsoft VS Code\\Code.exe"),
    ] {
        if exists(&p) {
            push("Visual Studio Code", p, &[]);
            break;
        }
    }
    if exists(&format!("{local}\\Microsoft\\WindowsApps\\wt.exe")) {
        push(
            "Terminal",
            "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(),
            &["windowsterminal.exe"],
        );
    }
    let browsers = [
        (
            "Brave",
            format!("{pf}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ),
        (
            "Brave",
            format!("{local}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ),
        (
            "Google Chrome",
            format!("{pf}\\Google\\Chrome\\Application\\chrome.exe"),
        ),
        (
            "Microsoft Edge",
            format!("{pf86}\\Microsoft\\Edge\\Application\\msedge.exe"),
        ),
    ];
    if let Some((name, p)) = browsers.into_iter().find(|(_, p)| exists(p)) {
        push(name, p, &[]);
    }
    out
}

// ---------------------------------------------------------------- installed apps

/// `System.Link.TargetParsingPath`: the target of a Start-menu shortcut.
const PKEY_LINK_TARGET: windows::Win32::Foundation::PROPERTYKEY =
    windows::Win32::Foundation::PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25),
        pid: 2,
    };

/// Everything in Start > All apps (`shell:AppsFolder`): desktop and Store apps.
fn list_installed() -> Vec<PinnedApp> {
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, IShellItem2, SIGDN_NORMALDISPLAY,
        SIGDN_PARENTRELATIVEPARSING,
    };
    use windows::core::Interface;
    let mut out = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let folder = win::wide("shell:AppsFolder");
        let Ok(root) = SHCreateItemFromParsingName::<_, _, IShellItem>(win::pcwstr(&folder), None)
        else {
            return out;
        };
        let Ok(items) = root.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else {
            return out;
        };
        loop {
            let mut batch: [Option<IShellItem>; 1] = [None];
            let mut fetched = 0u32;
            if items.Next(&mut batch, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = batch[0].take() else { break };
            let text = |sigdn| {
                item.GetDisplayName(sigdn).ok().map(|p| {
                    let s = p.to_string().unwrap_or_default();
                    windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
                    s
                })
            };
            let (Some(name), Some(id)) =
                (text(SIGDN_NORMALDISPLAY), text(SIGDN_PARENTRELATIVEPARSING))
            else {
                continue;
            };
            if name.is_empty() || id.is_empty() {
                continue;
            }
            let lname = name.to_lowercase();
            if lname.starts_with("uninstall")
                || lname.contains("désinstaller")
                || lname.ends_with(" help")
            {
                continue;
            }
            // Exe behind the entry, so running windows light the dot up.
            let mut matches = Vec::new();
            if let Ok(i2) = item.cast::<IShellItem2>()
                && let Ok(t) = i2.GetString(&PKEY_LINK_TARGET)
            {
                let target = t.to_string().unwrap_or_default();
                windows::Win32::System::Com::CoTaskMemFree(Some(t.0 as *const _));
                if target.to_lowercase().ends_with(".exe") {
                    matches.push(win::file_key(&target));
                }
            }
            if id.to_lowercase().ends_with(".exe") {
                matches.push(win::file_key(&id));
            }
            matches.dedup();
            out.push(PinnedApp {
                name,
                path: format!(r"shell:AppsFolder\{id}"),
                matches,
            });
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.path == b.path);
    out
}

#[tauri::command]
pub async fn installed_apps() -> Vec<PinnedApp> {
    tauri::async_runtime::spawn_blocking(list_installed)
        .await
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    /// Extracts the AI apps' icons to the temp dir: `cargo test --lib apps -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn ai_app_icons() {
        use base64::Engine;
        for (name, path) in [
            ("claude", r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude"),
            (
                "chatgpt",
                r"shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App",
            ),
        ] {
            match super::extract_icon(path, 128) {
                Some(url) => {
                    let b64 = url.split(',').nth(1).unwrap();
                    let bytes = base64::engine::general_purpose::STANDARD
                        .decode(b64)
                        .unwrap();
                    let out = std::env::temp_dir().join(format!("glint-icon-{name}.png"));
                    std::fs::write(&out, bytes).unwrap();
                    println!("{name}: {}", out.display());
                }
                None => println!("{name}: none"),
            }
        }
    }
}
