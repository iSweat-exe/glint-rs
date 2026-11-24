//! Apps: the first-run pins, Start's "All apps", the apps with a window
//! open, their icons, launching them. Ported from src-tauri/src/apps.rs
//! (`default_pins`, `installed_apps`, `app_icon`, `app_activate`), without
//! its icon cropping, disk cache and window previews.
//!
//! Icons come from the shell (`IShellItemImageFactory`, what Explorer
//! shows), extracted on a background thread (`warm`) and cached; until then
//! a view draws the app's initial (the Tauri letter tile).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use gpui::{RenderImage, SharedString};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, SIZE};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_LWIN,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, IShellItem, IShellItemImageFactory,
    SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE, SW_SHOWNORMAL,
    SetForegroundWindow, ShowWindow, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PCWSTR, PWSTR};

/// The Start button's path (the Tauri app's `START_MENU`).
pub const START: &str = "start:";

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub name: SharedString,
    /// An .exe, a .lnk, or `shell:AppsFolder\<id>`; `START` for Start.
    pub path: SharedString,
    /// Exe file names (lowercase) whose windows are this app's.
    pub matches: Vec<String>,
    pub pinned: bool,
    pub running: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// `C:\X\Brave.exe` -> `brave.exe`.
fn file_key(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_lowercase()
}

impl App {
    fn new(name: &str, path: String, mut matches: Vec<String>) -> Self {
        if path.to_lowercase().ends_with(".exe") {
            matches.push(file_key(&path));
        }
        Self {
            name: name.to_string().into(),
            path: path.into(),
            matches,
            pinned: true,
            running: false,
        }
    }
}

/// First-run pins: Start and common apps that exist on this PC (`default_pins`).
fn default_pins() -> Vec<App> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let (local, pf, pf86, windir) = (
        env("LOCALAPPDATA"),
        env("ProgramFiles"),
        env("ProgramFiles(x86)"),
        env("WINDIR"),
    );
    let exists = |p: &str| std::path::Path::new(p).exists();
    let mut out = vec![
        App::new("Start", START.into(), vec![]),
        App::new("File Explorer", format!("{windir}\\explorer.exe"), vec![]),
    ];
    let browsers = [
        ("Brave", format!("{pf}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe")),
        ("Brave", format!("{local}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe")),
        ("Google Chrome", format!("{pf}\\Google\\Chrome\\Application\\chrome.exe")),
        ("Microsoft Edge", format!("{pf86}\\Microsoft\\Edge\\Application\\msedge.exe")),
    ];
    if let Some((name, p)) = browsers.into_iter().find(|(_, p)| exists(p)) {
        out.push(App::new(name, p, vec![]));
    }
    for p in [
        format!("{local}\\Programs\\Microsoft VS Code\\Code.exe"),
        format!("{pf}\\Microsoft VS Code\\Code.exe"),
    ] {
        if exists(&p) {
            out.push(App::new("Visual Studio Code", p, vec![]));
            break;
        }
    }
    if exists(&format!("{local}\\Microsoft\\WindowsApps\\wt.exe")) {
        out.push(App::new(
            "Terminal",
            "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(),
            vec!["windowsterminal.exe".into()],
        ));
    }
    out
}

/// The apps pinned in the dock, in order, with the running ones marked.
/// TODO(port): the pins the user arranged (layout model), not the first-run ones.
pub fn pinned() -> Vec<App> {
    let running = running_exes();
    default_pins()
        .into_iter()
        .map(|mut a| {
            a.running = a.matches.iter().any(|m| running.contains_key(m));
            a
        })
        .collect()
}

/// Processes with windows that are not apps a dock shows.
const IGNORED: &[&str] = &[
    "explorer.exe",
    "glint-dock.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
    "systemsettings.exe",
    "shellexperiencehost.exe",
    "searchhost.exe",
    "startmenuexperiencehost.exe",
    "lockapp.exe",
];

/// Apps with a window open that are not pinned (`RunningApps.tsx`).
pub fn running_unpinned() -> Vec<App> {
    let pinned: Vec<String> = default_pins().into_iter().flat_map(|a| a.matches).collect();
    let mut out: Vec<App> = running_exes()
        .into_iter()
        .filter(|(key, _)| !pinned.contains(key) && !IGNORED.contains(&key.as_str()))
        .map(|(key, path)| {
            let stem = key.trim_end_matches(".exe");
            let mut chars = stem.chars();
            let name = chars
                .next()
                .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect());
            let mut a = App::new(&name, path, vec![key]);
            a.pinned = false;
            a.running = true;
            a
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Exe file name -> full path, for every visible, titled, unowned window.
fn running_exes() -> HashMap<String, String> {
    unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(lp.0 as *mut HashMap<String, String>);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            if !IsWindowVisible(hwnd).as_bool()
                || GetWindowTextLengthW(hwnd) == 0
                || ex & WS_EX_TOOLWINDOW.0 != 0
                || GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.0.is_null())
            {
                return BOOL(1);
            }
            if let Some(path) = window_exe(hwnd) {
                out.entry(file_key(&path)).or_insert(path);
            }
            BOOL(1)
        }
    }
    let mut out = HashMap::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

fn window_exe(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn window_of(app: &App) -> Option<HWND> {
    struct Find<'a> {
        keys: &'a [String],
        found: Option<HWND>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> BOOL {
        unsafe {
            let f = &mut *(lp.0 as *mut Find);
            if IsWindowVisible(hwnd).as_bool()
                && GetWindowTextLengthW(hwnd) > 0
                && window_exe(hwnd).is_some_and(|p| f.keys.contains(&file_key(&p)))
            {
                f.found = Some(hwnd);
                return BOOL(0);
            }
            BOOL(1)
        }
    }
    let mut f = Find {
        keys: &app.matches,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut f as *mut _ as isize));
    }
    f.found
}

/// Click on an app: Start opens Start; a running app comes to the front;
/// otherwise it starts. On a thread of its own: `ShellExecuteW` may pump
/// messages, which would draw the dock in the middle of a GPUI update.
pub fn activate(app: &App) {
    let app = app.clone();
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        activate_now(&app);
    });
}

fn activate_now(app: &App) {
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
            if IsIconic(hwnd).as_bool() {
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

// ------------------------------------------------------------ Start's apps

static INSTALLED: OnceLock<Vec<App>> = OnceLock::new();

/// Everything in Start > All apps, by name (empty until `warm` listed it).
pub fn installed_apps() -> Vec<App> {
    let pins: Vec<String> = default_pins().into_iter().flat_map(|a| a.matches).collect();
    INSTALLED
        .get()
        .map(|v| {
            v.iter()
                .cloned()
                .map(|mut a| {
                    a.pinned = a.matches.iter().any(|m| pins.contains(m));
                    a
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `System.Link.TargetParsingPath`: the target of a Start-menu shortcut.
const PKEY_LINK_TARGET: windows::Win32::Foundation::PROPERTYKEY =
    windows::Win32::Foundation::PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25),
        pid: 2,
    };

fn list_installed() -> Vec<App> {
    use windows::Win32::UI::Shell::IShellItem2;
    use windows::core::Interface;
    let mut out = Vec::new();
    unsafe {
        let folder = wide("shell:AppsFolder");
        let Ok(root) =
            SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(folder.as_ptr()), None)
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
                    CoTaskMemFree(Some(p.0 as *const _));
                    s
                })
            };
            let (Some(name), Some(id)) =
                (text(SIGDN_NORMALDISPLAY), text(SIGDN_PARENTRELATIVEPARSING))
            else {
                continue;
            };
            let lname = name.to_lowercase();
            if name.is_empty()
                || id.is_empty()
                || lname.starts_with("uninstall")
                || lname.contains("désinstaller")
                || lname.ends_with(" help")
            {
                continue;
            }
            let mut matches = Vec::new();
            if let Ok(i2) = item.cast::<IShellItem2>()
                && let Ok(t) = i2.GetString(&PKEY_LINK_TARGET)
            {
                let target = t.to_string().unwrap_or_default();
                CoTaskMemFree(Some(t.0 as *const _));
                if target.to_lowercase().ends_with(".exe") {
                    matches.push(file_key(&target));
                }
            }
            if id.to_lowercase().ends_with(".exe") {
                matches.push(file_key(&id));
            }
            matches.dedup();
            let mut a = App::new(&name, format!(r"shell:AppsFolder\{id}"), matches);
            a.pinned = false;
            out.push(a);
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.path == b.path);
    out
}

// ------------------------------------------------------------ icons

type IconCache = Mutex<HashMap<String, Option<Arc<RenderImage>>>>;

/// Icons extracted so far (None: the shell has none for this path).
fn cache() -> &'static IconCache {
    static C: OnceLock<IconCache> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// The app's icon, if extracted already.
pub fn icon(path: &str) -> Option<Arc<RenderImage>> {
    cache().lock().ok()?.get(path).cloned().flatten()
}

/// Extracts the icons of `first` (the bar's apps), then lists Start's apps
/// and extracts theirs. Blocking (COM, the shell): a background thread.
pub fn warm(first: Vec<SharedString>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    for path in &first {
        extract_into_cache(path);
    }
    for a in INSTALLED.get_or_init(list_installed) {
        extract_into_cache(&a.path);
    }
}

fn extract_into_cache(path: &str) {
    if path == START || cache().lock().is_ok_and(|c| c.contains_key(path)) {
        return;
    }
    let icon = extract(path, 96);
    if let Ok(mut c) = cache().lock() {
        c.insert(path.to_string(), icon);
    }
}

/// The shell's icon of a file or `shell:AppsFolder` entry, as a GPUI image.
fn extract(path: &str, size: i32) -> Option<Arc<RenderImage>> {
    unsafe {
        let w = wide(path);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok()?;
        let hbmp = factory
            .GetImage(SIZE { cx: size, cy: size }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let bgra = bitmap_bgra(hbmp);
        let _ = DeleteObject(hbmp.into());
        let (w, h, px) = bgra?;
        let frame = image::Frame::new(image::RgbaImage::from_raw(w, h, px)?);
        Some(Arc::new(RenderImage::new(vec![frame])))
    }
}

/// The bitmap's pixels as straight-alpha BGRA (what GPUI's images hold).
unsafe fn bitmap_bgra(hbmp: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(
            hbmp.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as _),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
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
        // Premultiplied -> straight alpha.
        for p in buf.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        Some((w as u32, h as u32, buf))
    }
}
