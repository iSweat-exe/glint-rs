//! Native shell integration for the dock window:
//! geometry + rounded hit region, DWM blur, intelligent hiding (see `dodge`),
//! optional native-taskbar hiding and guaranteed cleanup.
//!
//! Locking rule: never hold `STATE` while calling a Win32 function that may
//! send a message to the UI thread (SetWindowPos, SetWindowRgn, ShowWindow...),
//! because the subclass procedure below runs on that thread and also reads it.

mod dodge;
pub mod taskbar;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE, HWND_TOPMOST, MA_NOACTIVATE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_ENDSESSION, WM_MOUSEACTIVATE, WM_NCACTIVATE, WM_NCPAINT, WM_SETTINGCHANGE, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

use crate::win;

/// A rounded rectangle the UI wants to be visible and clickable, in CSS pixels.
/// `bottom` is measured from the bottom edge of the window so it stays valid
/// while the window grows (gallery open) or shrinks (bar only).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ShapeRect {
    pub x: f64,
    pub bottom: f64,
    pub w: f64,
    pub h: f64,
    pub r: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    #[default]
    Bottom,
    Top,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeRequest {
    /// Gallery / overlay open: window covers the whole monitor above the dock line.
    pub expanded: bool,
    /// Height of the window in bar mode (CSS px).
    pub strip_height: f64,
    /// Screen edge the dock sits on: "bottom" (default) or "top".
    #[serde(default)]
    pub edge: Edge,
    pub rects: Vec<ShapeRect>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ShellInfo {
    pub scale: f64,
    pub monitor_width: f64,
    pub monitor_height: f64,
    pub hidden: bool,
}

#[derive(Default)]
struct State {
    shape: Option<ShapeRequest>,
    interactive: bool,
    hide_taskbar: bool,
    /// Slid away because the active window overlaps the dock (or is full screen).
    hidden: bool,
    /// Bumped on every hide/show, so a delayed hide never wins over a newer show.
    hide_gen: u64,
    shown: bool,
    marker: PathBuf,
    glass: Option<GlassTarget>,
    /// Monitor the dock lives on (0 = primary). Changes like the macOS Dock:
    /// push the cursor against the bottom edge of another screen.
    monitor: isize,
    /// Follow the cursor to other screens (otherwise: primary only).
    follow: bool,
    /// The dock is sliding between screens: don't re-show or re-apply meanwhile.
    moving: bool,
}

/// How long the cursor must rest on another screen's bottom edge to call the dock.
const SUMMON_DWELL: Duration = Duration::from_millis(280);
/// Distance from the bottom edge (physical px) that counts as "pushing" it.
const SUMMON_EDGE: i32 = 2;
/// Length of the UI's slide-down before the window jumps screens.
const SLIDE_OUT: Duration = Duration::from_millis(190);

/// Where the dock pill is on screen, for the Liquid Glass capture (physical px).
#[derive(Clone, Copy, Debug)]
pub struct GlassTarget {
    /// Dock pill, screen coordinates.
    pub dock: RECT,
    /// Every glass surface (dock, gallery, popovers): what the capture must cover.
    pub bounds: RECT,
    pub edge: Edge,
    /// Window client origin, screen coordinates.
    pub origin: (i32, i32),
    pub monitor: RECT,
    pub scale: f64,
}

static HWND_RAW: AtomicIsize = AtomicIsize::new(0);
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();
static CLEANED: AtomicBool = AtomicBool::new(false);

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State::default()))
}

pub fn dock() -> HWND {
    win::hwnd(HWND_RAW.load(Ordering::SeqCst))
}

/// Dock geometry for the glass capture; `None` while hidden (window over it, not shown yet).
pub fn glass_target() -> Option<GlassTarget> {
    let s = state().lock();
    if s.hidden || !s.shown { None } else { s.glass }
}

/// Called once from `setup`, on the UI thread.
pub fn init(app: &AppHandle, window: &WebviewWindow) {
    let _ = APP.set(app.clone());
    let hwnd = win::hwnd(window.hwnd().map(|h| h.0 as isize).unwrap_or(0));
    HWND_RAW.store(hwnd.0 as isize, Ordering::SeqCst);

    let marker = app
        .path()
        .app_data_dir()
        .map(|d| taskbar::marker_path(&d))
        .unwrap_or_else(|_| PathBuf::from("taskbar-restore.json"));
    // Crash recovery: a marker left behind means a previous run died with the taskbar hidden.
    taskbar::restore(&marker);
    {
        let mut s = state().lock();
        s.marker = marker;
        s.follow = true;
    }

    unsafe {
        // Tool window: never appears in Alt+Tab. No-activate: clicking the bar
        // does not steal focus from the app the user is working in.
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize);
        let _ = SetWindowSubclass(hwnd, Some(subclass_proc), 0x0D0C, 0);
    }

    // DWM blur-behind (SetWindowCompositionAttribute) is opt-in: it paints the
    // whole window rectangle and ignores the window region, which shows as a
    // dark strip across the screen. The glass is drawn by the UI instead.
    if std::env::var_os("OPENDOCK_DWM_BLUR").is_some() {
        if let Err(e) = window_vibrancy::apply_blur(window, Some((18, 18, 22, 0))) {
            log::warn!("blur unavailable: {e}");
        }
    }

    install_exit_guards();
    dodge::spawn();
    spawn_follow();
}

/// The dock's monitor; falls back to the primary if it was unplugged.
fn current_monitor() -> Option<win::Monitor> {
    let handle = state().lock().monitor;
    win::monitor_by_handle(handle).or_else(|| {
        state().lock().monitor = 0;
        win::primary_monitor()
    })
}

/// Window position + region, from the last shape the UI sent.
fn apply() {
    let (shape, hidden, shown) = {
        let s = state().lock();
        (s.shape.clone(), s.hidden, s.shown)
    };
    let Some(shape) = shape else { return };
    let hwnd = dock();
    let Some(mon) = current_monitor() else { return };
    let scale = win::scale_of_monitor(mon.handle);

    // Nothing is reserved: maximized windows use the whole screen and the dock
    // slides away over them. The work area still excludes a visible taskbar.
    let width = mon.rect.right - mon.rect.left;
    let height = if shape.expanded {
        mon.work.bottom - mon.work.top
    } else {
        (shape.strip_height * scale).round() as i32
    };
    let top = if shape.edge == Edge::Top { mon.work.top } else { mon.work.bottom - height };

    let screen_rect = |r: &ShapeRect| {
        let x1 = mon.rect.left + (r.x * scale).round() as i32;
        let y2 = top + height - (r.bottom * scale).round() as i32;
        RECT { left: x1, top: y2 - (r.h * scale).round() as i32, right: x1 + (r.w * scale).round() as i32, bottom: y2 }
    };
    let glass = shape.rects.first().map(|first| {
        let dock = screen_rect(first);
        let bounds = shape.rects.iter().map(screen_rect).fold(dock, |a, b| RECT {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        });
        GlassTarget { dock, bounds, edge: shape.edge, origin: (mon.rect.left, top), monitor: mon.rect, scale }
    });
    state().lock().glass = glass;

    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), mon.rect.left, top, width, height, SWP_NOACTIVATE);
        set_region(hwnd, &shape.rects, scale, height);
        if !shown && !hidden {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            state().lock().shown = true;
        }
    }
}

/// Extra room (CSS px) around each shape in the window region. A region is a
/// 1-bit mask: if it followed the rounded corners exactly, they would be cut
/// pixel by pixel (jagged). With this margin the region only bounds clicks,
/// and the visible edge is the CSS border-radius, anti-aliased against the
/// transparent window.
const REGION_MARGIN: f64 = 3.0;

unsafe fn set_region(hwnd: HWND, rects: &[ShapeRect], scale: f64, win_h: i32) {
    let region = CreateRectRgn(0, 0, 0, 0);
    let m = (REGION_MARGIN * scale).ceil() as i32;
    for r in rects {
        let x1 = (r.x * scale).round() as i32 - m;
        let y2 = win_h - (r.bottom * scale).round() as i32 + m;
        let x2 = x1 + (r.w * scale).round() as i32 + 2 * m;
        let y1 = y2 - (r.h * scale).round() as i32 - 2 * m;
        // Same curve, pushed outwards by the margin: the fringe stays even.
        let d = ((r.r * scale).round() as i32 + m) * 2;
        let part = CreateRoundRectRgn(x1, y1, x2 + 1, y2 + 1, d, d);
        CombineRgn(Some(region), Some(region), Some(part), RGN_OR);
        let _ = DeleteObject(part.into());
    }
    // The system owns the region after this call.
    SetWindowRgn(hwnd, Some(region), true);
}

/// Slides the dock away (the UI animates, then the window is hidden so it
/// neither catches clicks nor shows in the capture) or brings it back.
fn set_hidden(on: bool) {
    let gen = {
        let mut s = state().lock();
        if s.hidden == on {
            return;
        }
        s.hidden = on;
        s.hide_gen += 1;
        s.hide_gen
    };
    if on {
        emit_hidden(true);
        std::thread::spawn(move || {
            std::thread::sleep(SLIDE_OUT);
            if state().lock().hide_gen == gen {
                on_ui(|| unsafe {
                    let _ = ShowWindow(dock(), SW_HIDE);
                });
            }
        });
    } else {
        on_ui(|| unsafe {
            let hwnd = dock();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        });
        emit_hidden(false);
    }
}

fn emit_hidden(on: bool) {
    if let Some(app) = APP.get() {
        let _ = app.emit("shell://hidden", on);
    }
}

/// Runs window-manipulating code on the UI thread that owns the dock window.
fn on_ui(f: fn()) {
    match APP.get() {
        Some(app) => {
            let _ = app.run_on_main_thread(f);
        }
        None => f(),
    }
}

/// macOS-style screen switching: when the cursor rests on the bottom edge of
/// another monitor, the dock slides down here and rises over there.
fn spawn_follow() {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    std::thread::spawn(|| {
        let mut dwell: Option<(isize, std::time::Instant)> = None;
        let mut tick = 0u32;
        loop {
            std::thread::sleep(Duration::from_millis(40));
            tick = tick.wrapping_add(1);
            // Explorer re-shows hidden taskbars when app bars move or the cursor
            // reaches an edge: put them back quickly (~120 ms) so it is barely visible.
            if tick % 3 == 0 && state().lock().hide_taskbar && !CLEANED.load(Ordering::SeqCst) {
                taskbar::keep_hidden();
            }
            let (follow, busy, current, top) = {
                let s = state().lock();
                let expanded = s.shape.as_ref().is_some_and(|x| x.expanded);
                let top = s.shape.as_ref().is_some_and(|x| x.edge == Edge::Top);
                (s.follow, expanded || s.interactive || s.moving || !s.shown, s.monitor, top)
            };
            if !follow || busy {
                dwell = None;
                continue;
            }
            let mut pt = POINT::default();
            if unsafe { GetCursorPos(&mut pt) }.is_err() {
                continue;
            }
            let Some(m) = win::monitor_at(pt.x, pt.y) else { continue };
            let current = if current == 0 { win::primary_monitor().map(|p| p.handle).unwrap_or(0) } else { current };
            let pushing = if top { pt.y <= m.rect.top + SUMMON_EDGE } else { pt.y >= m.rect.bottom - 1 - SUMMON_EDGE };
            if m.handle == current || !pushing {
                dwell = None;
                continue;
            }
            match dwell {
                Some((h, since)) if h == m.handle => {
                    if since.elapsed() >= SUMMON_DWELL {
                        dwell = None;
                        move_to(m.handle);
                    }
                }
                _ => dwell = Some((m.handle, std::time::Instant::now())),
            }
        }
    });
}

/// Moves the dock to another monitor with the slide-out / slide-in handshake.
fn move_to(handle: isize) {
    state().lock().moving = true;
    if let Some(app) = APP.get() {
        let _ = app.emit("shell://monitor-leaving", ());
    }
    std::thread::sleep(SLIDE_OUT);
    {
        let mut s = state().lock();
        s.monitor = handle;
        s.moving = false;
    }
    // Called from under a window on the old screen: show up on the new one.
    set_hidden(false);
    on_ui(apply);
    if state().lock().hide_taskbar {
        taskbar::keep_hidden();
    }
    if let Some(app) = APP.get() {
        let _ = app.emit("shell://monitor-arrived", ());
    }
}

fn reapply_later() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(120));
        on_ui(apply);
        if let Some(app) = APP.get() {
            let _ = app.emit("shell://display-changed", ());
        }
    });
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => {
            let interactive = state().try_lock().map(|s| s.interactive).unwrap_or(false);
            if !interactive {
                return LRESULT(MA_NOACTIVATE as isize);
            }
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
            let r = DefSubclassProc(hwnd, msg, wparam, lparam);
            reapply_later();
            return r;
        }
        // The undecorated window still carries WS_CAPTION (tao strips the
        // frame in WM_NCCALCSIZE only). On (de)activation — edit mode, gallery,
        // popovers — DefWindowProc would paint that caption (a small tool-window
        // title bar, ~22 px) into the window surface, where it shows through the
        // transparent page as a white bar above the dock. lParam -1 keeps the
        // activation (tao still tracks focus) without the repaint.
        WM_NCACTIVATE => return DefSubclassProc(hwnd, msg, wparam, LPARAM(-1)),
        // No visible non-client area: nothing to paint.
        WM_NCPAINT => return LRESULT(0),
        WM_ENDSESSION if wparam.0 != 0 => cleanup(),
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

/// Restores the native taskbar. Idempotent.
pub fn cleanup() {
    if CLEANED.swap(true, Ordering::SeqCst) {
        return;
    }
    // Stop the watchdog from re-hiding the taskbar right after we restore it.
    let marker = STATE.get().map(|s| {
        let mut s = s.lock();
        s.hide_taskbar = false;
        s.marker.clone()
    });
    if let Some(m) = marker {
        taskbar::restore(&m);
    }
}

fn install_exit_guards() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        cleanup();
        prev(info);
    }));
    unsafe extern "system" fn on_ctrl(_: u32) -> windows::core::BOOL {
        cleanup();
        false.into()
    }
    unsafe {
        let _ = windows::Win32::System::Console::SetConsoleCtrlHandler(Some(on_ctrl), true);
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn shell_set_shape(shape: ShapeRequest) {
    state().lock().shape = Some(shape);
    on_ui(apply);
}

/// Interactive = the dock may take keyboard focus (edit mode, gallery search).
#[tauri::command]
pub fn shell_set_interactive(interactive: bool) {
    state().lock().interactive = interactive;
    let hwnd = dock();
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = if interactive { ex & !(WS_EX_NOACTIVATE.0 as isize) } else { ex | WS_EX_NOACTIVATE.0 as isize };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        // Windows refuses foreground to a window that was clicked while
        // WS_EX_NOACTIVATE; without it, a later click elsewhere never blurs
        // the dock and edit mode stays on. A synthetic Alt tap grants the right.
        if interactive && !SetForegroundWindow(hwnd).as_bool() {
            crate::apps::key_tap(&[windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU]);
            let _ = SetForegroundWindow(hwnd);
        }
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

#[tauri::command]
pub fn shell_set_hide_taskbar(hide: bool) {
    let marker = {
        let mut s = state().lock();
        s.hide_taskbar = hide;
        s.marker.clone()
    };
    if hide { taskbar::hide(&marker) } else { taskbar::restore(&marker) }
    reapply_later();
}

/// Follow the cursor to other screens (macOS behaviour) or stay on the primary.
#[tauri::command]
pub fn shell_set_follow(follow: bool) {
    let moved = {
        let mut s = state().lock();
        s.follow = follow;
        let away = !follow && s.monitor != 0;
        if away {
            s.monitor = 0;
        }
        away
    };
    if moved {
        on_ui(apply);
    }
}

#[tauri::command]
pub fn shell_info() -> ShellInfo {
    let hwnd = dock();
    let mon = current_monitor();
    let scale = mon.map(|m| win::scale_of_monitor(m.handle)).unwrap_or_else(|| win::scale_of(hwnd));
    let (w, h) = mon
        .map(|m| ((m.rect.right - m.rect.left) as f64, (m.rect.bottom - m.rect.top) as f64))
        .unwrap_or((1920.0, 1080.0));
    ShellInfo {
        scale,
        monitor_width: w / scale,
        monitor_height: h / scale,
        hidden: state().lock().hidden,
    }
}

/// Quits cleanly: restores the native taskbar first.
#[tauri::command]
pub fn app_quit(app: AppHandle) {
    cleanup();
    app.exit(0);
}
