//! Native shell integration for the dock window:
//! geometry + rounded hit region, DWM blur, intelligent hiding (see `dodge`),
//! optional native-taskbar hiding and guaranteed cleanup.
//!
//! Locking rule: never hold `STATE` while calling a Win32 function that may
//! send a message to the UI thread (SetWindowPos, SetWindowRgn, ShowWindow...),
//! because the subclass procedure below runs on that thread and also reads it.

mod appbar;
mod dodge;
mod events;
pub mod taskbar;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, RGN_OR, SetWindowRgn,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, MA_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, WM_ACTIVATE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ENDSESSION, WM_MOUSEACTIVATE,
    WM_NCACTIVATE, WM_NCPAINT, WM_SETTINGCHANGE, WM_WINDOWPOSCHANGED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

use crate::win;

/// A rounded rectangle the UI wants to be visible and clickable, in CSS pixels.
/// `bottom` is measured from the bottom edge of the window.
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
    /// Gallery / panel / menu open: the dock must not hide or change screens.
    pub expanded: bool,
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
    geometry: Option<DockGeometry>,
    /// Monitor the dock lives on (0 = primary). Changes like the macOS Dock:
    /// push the cursor against the bottom edge of another screen.
    monitor: isize,
    /// Follow the cursor to other screens (otherwise: primary only).
    follow: bool,
    /// The dock is sliding between screens: don't re-show or re-apply meanwhile.
    moving: bool,
    /// Reserve a strip along the edge (maximized windows stop above the dock,
    /// which then stays shown). Off: nothing is reserved, the dock slides away.
    reserve: bool,
}

/// How long the cursor must rest on another screen's bottom edge to call the dock.
const SUMMON_DWELL: Duration = Duration::from_millis(280);
/// Distance from the bottom edge (physical px) that counts as "pushing" it.
const SUMMON_EDGE: i32 = 2;
/// Length of the UI's slide-down before the window jumps screens.
const SLIDE_OUT: Duration = Duration::from_millis(190);

/// Where the dock pill is on screen, for auto-hide and the glass backdrop (physical px).
#[derive(Clone, Copy, Debug)]
pub struct DockGeometry {
    /// Dock pill, screen coordinates.
    pub dock: RECT,
    /// Every glass surface (dock, gallery, popovers): what the backdrop capture must cover.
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
/// The taskbar marker, outside `STATE` so cleanup never needs its lock.
static MARKER: OnceLock<PathBuf> = OnceLock::new();

/// Dock geometry for the backdrop capture; `None` while hidden (window over it, not shown yet).
pub fn glass_target() -> Option<DockGeometry> {
    let s = state().lock();
    if s.hidden || !s.shown {
        None
    } else {
        s.geometry
    }
}

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State::default()))
}

pub fn dock() -> HWND {
    win::hwnd(HWND_RAW.load(Ordering::SeqCst))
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
    if marker.exists() {
        log::warn!("shell: the last run ended with the taskbar hidden, restoring it");
    }
    taskbar::restore(&marker);
    let _ = MARKER.set(marker.clone());
    {
        let mut s = state().lock();
        s.marker = marker;
        s.follow = true;
    }

    unsafe {
        // Tool window: never appears in Alt+Tab. No-activate: clicking the bar
        // does not steal focus from the app the user is working in.
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            ex | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize,
        );
        let _ = SetWindowSubclass(hwnd, Some(subclass_proc), 0x0D0C, 0);
    }
    appbar::register(hwnd);

    // DWM blur-behind (SetWindowCompositionAttribute) is opt-in: it paints the
    // whole window rectangle and ignores the window region, which shows as a
    // dark strip across the screen. Surfaces are drawn by the UI instead.
    if std::env::var_os("GLINT_DWM_BLUR").is_some()
        && let Err(e) = window_vibrancy::apply_blur(window, Some((18, 18, 22, 0)))
    {
        log::warn!("blur unavailable: {e}");
    }

    crate::previews::init(app, hwnd);
    install_exit_guards();
    events::spawn();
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
    //
    // The window always spans the whole work area; the region alone decides
    // what shows and takes clicks. It used to be a strip that grew when a panel
    // opened, but growing moves the window's top edge, and WebView2 keeps
    // presenting its last frame anchored to the top-left until it repaints at
    // the new size: for a few frames the dock was drawn outside the new region
    // (it flashed away) on every panel open and close.
    let reserving = state().lock().reserve;
    let width = mon.rect.right - mon.rect.left;
    let (top, bottom) = appbar::window_span(shape.edge, reserving, mon.rect, mon.work);
    let height = bottom - top;

    let screen_rect = |r: &ShapeRect| {
        let x1 = mon.rect.left + (r.x * scale).round() as i32;
        let y2 = top + height - (r.bottom * scale).round() as i32;
        RECT {
            left: x1,
            top: y2 - (r.h * scale).round() as i32,
            right: x1 + (r.w * scale).round() as i32,
            bottom: y2,
        }
    };
    let geometry = shape.rects.first().map(|first| {
        let dock = screen_rect(first);
        let bounds = shape.rects.iter().map(screen_rect).fold(dock, |a, b| RECT {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        });
        DockGeometry {
            dock,
            bounds,
            edge: shape.edge,
            origin: (mon.rect.left, top),
            monitor: mon.rect,
            scale,
        }
    });
    state().lock().geometry = geometry;
    events::DODGE.notify();
    // Outside the lock: the shell answers with messages to this thread.
    let strip = geometry
        .filter(|_| reserving)
        .map(|g| appbar::reserve_rect(shape.edge, mon.rect, g.dock));
    appbar::reserve(hwnd, shape.edge, strip);

    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            mon.rect.left,
            top,
            width,
            height,
            SWP_NOACTIVATE,
        );
        set_region(hwnd, &shape.rects, scale, height);
        if !shown && !hidden {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            state().lock().shown = true;
            crate::stats::mark_visible();
            events::DODGE.notify();
        }
    }
    // The window moved or resized: send the page a backdrop for it right away.
    crate::glass::poke();
}

/// Extra room (CSS px) around each shape in the window region. A region is a
/// 1-bit mask: if it followed the rounded corners exactly, they would be cut
/// pixel by pixel (jagged). With this margin the region only bounds clicks,
/// and the visible edge is the CSS border-radius, anti-aliased against the
/// transparent window.
const REGION_MARGIN: f64 = 3.0;

unsafe fn set_region(hwnd: HWND, rects: &[ShapeRect], scale: f64, win_h: i32) {
    unsafe {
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
        // The system owns the region once the call succeeds; on failure it is still ours.
        if SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
        }
    }
}

/// Slides the dock away (the UI animates, then the window is hidden so it
/// neither catches clicks nor shows in the capture) or brings it back.
fn set_hidden(on: bool) {
    let generation = {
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
            if state().lock().hide_gen == generation {
                on_ui(|| unsafe {
                    let _ = ShowWindow(dock(), SW_HIDE);
                });
            }
        });
    } else {
        on_ui(|| unsafe {
            let hwnd = dock();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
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
        let mut timeout = Duration::from_millis(40);
        let mut last_watch = std::time::Instant::now();
        loop {
            // Woken when the cursor reaches or leaves a screen edge; otherwise
            // only for the dwell timer and a slow safety tick.
            events::EDGE_FOLLOW.wait(timeout);
            let hooked = events::running();
            timeout = if hooked {
                Duration::from_millis(1000)
            } else {
                Duration::from_millis(40)
            };
            // Explorer re-shows hidden taskbars when app bars move or the cursor
            // reaches an edge. With the hooks this is caught at once
            // (`taskbar_reshown`); this is the fallback and safety net.
            let every = if hooked {
                Duration::from_millis(1000)
            } else {
                Duration::from_millis(120)
            };
            if last_watch.elapsed() >= every {
                last_watch = std::time::Instant::now();
                taskbar_reshown();
            }
            let (follow, busy, current, top) = {
                let s = state().lock();
                let expanded = s.shape.as_ref().is_some_and(|x| x.expanded);
                let top = s.shape.as_ref().is_some_and(|x| x.edge == Edge::Top);
                (
                    s.follow,
                    expanded || s.interactive || s.moving || !s.shown,
                    s.monitor,
                    top,
                )
            };
            if !follow || busy {
                dwell = None;
                continue;
            }
            let mut pt = POINT::default();
            if unsafe { GetCursorPos(&mut pt) }.is_err() {
                continue;
            }
            let Some(m) = win::monitor_at(pt.x, pt.y) else {
                continue;
            };
            let current = if current == 0 {
                win::primary_monitor().map(|p| p.handle).unwrap_or(0)
            } else {
                current
            };
            let pushing = pushing_edge(top, pt.y, m.rect.top, m.rect.bottom);
            let now = std::time::Instant::now();
            let (next, go) = summon_step(dwell, m.handle, current, pushing, now);
            dwell = next;
            if let Some((_, since)) = dwell {
                // Wake when the dwell is due, even if the cursor stays still.
                timeout = timeout.min(
                    SUMMON_DWELL
                        .saturating_sub(now.duration_since(since))
                        .max(Duration::from_millis(5)),
                );
            }
            if let Some(handle) = go {
                log::info!("shell: moving the dock to monitor {handle:#x}");
                move_to(handle);
            }
        }
    });
}

/// Whether the cursor (screen y) presses the dock's edge of a monitor
/// spanning `top..bottom` (bottom exclusive).
pub(crate) fn pushing_edge(top_edge: bool, y: i32, top: i32, bottom: i32) -> bool {
    if top_edge {
        y <= top + SUMMON_EDGE
    } else {
        y >= bottom - 1 - SUMMON_EDGE
    }
}

/// One tick of screen following: the dwell being timed, and the monitor to
/// move to when the cursor has pressed another screen's edge long enough.
pub(crate) fn summon_step(
    dwell: Option<(isize, std::time::Instant)>,
    under_cursor: isize,
    current: isize,
    pushing: bool,
    now: std::time::Instant,
) -> (Option<(isize, std::time::Instant)>, Option<isize>) {
    if under_cursor == current || !pushing {
        return (None, None);
    }
    match dwell {
        Some((h, since)) if h == under_cursor => {
            if now.duration_since(since) >= SUMMON_DWELL {
                (None, Some(h))
            } else {
                (dwell, None)
            }
        }
        _ => (Some((under_cursor, now)), None),
    }
}

/// Explorer showed a taskbar again: hide it now (from the events thread, or
/// the follow loop's safety tick).
pub(crate) fn taskbar_reshown() {
    if !CLEANED.load(Ordering::SeqCst) && state().lock().hide_taskbar {
        taskbar::keep_hidden();
    }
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
    events::DODGE.notify();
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
    unsafe {
        crate::previews::on_message(msg, wparam, lparam);
        if appbar::is_taskbar_created(msg) {
            // Explorer restarted: it forgot our app bar and shows its taskbar again.
            log::warn!("shell: Explorer restarted, registering again");
            appbar::register(hwnd);
            let (hide, marker) = state()
                .try_lock()
                .map(|s| (s.hide_taskbar, s.marker.clone()))
                .unwrap_or_default();
            if hide && !CLEANED.load(Ordering::SeqCst) {
                taskbar::hide(&marker);
            }
            reapply_later();
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
        match msg {
            appbar::CALLBACK => {
                match appbar::notice(wparam.0, lparam.0) {
                    appbar::Notice::Reapply => reapply_later(),
                    appbar::Notice::FullScreen(on) => {
                        log::debug!(
                            "appbar: full-screen app {}",
                            if on { "opened" } else { "closed" }
                        );
                        events::DODGE.notify();
                    }
                    appbar::Notice::Ignore => {}
                }
                return LRESULT(0);
            }
            WM_ACTIVATE => appbar::on_activate(hwnd),
            WM_WINDOWPOSCHANGED => appbar::on_window_pos_changed(hwnd),
            WM_MOUSEACTIVATE => {
                let interactive = state().try_lock().map(|s| s.interactive).unwrap_or(false);
                if !interactive {
                    return LRESULT(MA_NOACTIVATE as isize);
                }
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
                events::invalidate_monitors();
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
}

/// Restores the native taskbar. Idempotent.
pub fn cleanup() {
    if CLEANED.swap(true, Ordering::SeqCst) {
        return;
    }
    // Stop the watchdog from re-hiding the taskbar right after we restore it
    // (it also checks CLEANED). `try_lock_for`: a panic while this thread
    // held the state must not deadlock here and leave the taskbar hidden.
    if let Some(mut s) = STATE
        .get()
        .and_then(|s| s.try_lock_for(Duration::from_millis(250)))
    {
        s.hide_taskbar = false;
    }
    // Give the reserved space back and leave the shell's list of app bars.
    appbar::remove(dock());
    if let Some(m) = MARKER.get() {
        taskbar::restore(m);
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
    events::DODGE.notify();
}

/// Interactive = the dock may take keyboard focus (edit mode, gallery search).
#[tauri::command]
pub fn shell_set_interactive(interactive: bool) {
    state().lock().interactive = interactive;
    events::DODGE.notify();
    let hwnd = dock();
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = if interactive {
            ex & !(WS_EX_NOACTIVATE.0 as isize)
        } else {
            ex | WS_EX_NOACTIVATE.0 as isize
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        // Windows refuses foreground to a window that was clicked while
        // WS_EX_NOACTIVATE; without it, a later click elsewhere never blurs
        // the dock and edit mode stays on. A synthetic Alt tap grants the right.
        if interactive && !SetForegroundWindow(hwnd).as_bool() {
            crate::apps::key_tap(&[windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU]);
            let _ = SetForegroundWindow(hwnd);
        }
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

#[tauri::command]
pub fn shell_set_hide_taskbar(hide: bool) {
    let marker = {
        let mut s = state().lock();
        s.hide_taskbar = hide;
        s.marker.clone()
    };
    if hide {
        taskbar::hide(&marker)
    } else {
        taskbar::restore(&marker)
    }
    reapply_later();
}

/// Reserve space along the edge (maximized windows stop above the dock) or not.
#[tauri::command]
pub fn shell_set_reserve(reserve: bool) {
    state().lock().reserve = reserve;
    on_ui(apply);
    events::DODGE.notify();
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
    let scale = mon
        .map(|m| win::scale_of_monitor(m.handle))
        .unwrap_or_else(|| win::scale_of(hwnd));
    let (w, h) = mon
        .map(|m| {
            (
                (m.rect.right - m.rect.left) as f64,
                (m.rect.bottom - m.rect.top) as f64,
            )
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const PRIMARY: isize = 1;
    const SECOND: isize = 2;
    const THIRD: isize = 3;

    #[test]
    fn edge_press_bottom_and_top() {
        // A 1080 px high screen: rows 0..1080.
        assert!(pushing_edge(false, 1079, 0, 1080));
        assert!(pushing_edge(false, 1077, 0, 1080));
        assert!(!pushing_edge(false, 1070, 0, 1080));
        assert!(pushing_edge(true, 0, 0, 1080));
        assert!(!pushing_edge(true, 40, 0, 1080));
        // A screen above the primary has negative coordinates.
        assert!(pushing_edge(false, -1, -1080, 0));
        assert!(pushing_edge(true, -1080, -1080, 0));
    }

    #[test]
    fn dwell_then_move_to_the_other_screen() {
        let t0 = Instant::now();
        let (d, go) = summon_step(None, SECOND, PRIMARY, true, t0);
        assert_eq!(go, None, "a brush against the edge does not move the dock");
        let (d, go) = summon_step(d, SECOND, PRIMARY, true, t0 + Duration::from_millis(100));
        assert_eq!(go, None);
        let (d, go) = summon_step(d, SECOND, PRIMARY, true, t0 + SUMMON_DWELL);
        assert_eq!(go, Some(SECOND));
        assert!(d.is_none(), "the dwell resets after a move");
    }

    #[test]
    fn leaving_the_edge_cancels_the_dwell() {
        let t0 = Instant::now();
        let (d, _) = summon_step(None, SECOND, PRIMARY, true, t0);
        let (d, _) = summon_step(d, SECOND, PRIMARY, false, t0 + Duration::from_millis(150));
        assert!(d.is_none());
        let (d, go) = summon_step(d, SECOND, PRIMARY, true, t0 + Duration::from_millis(300));
        assert_eq!(go, None, "the timer starts again from zero");
        assert!(d.is_some());
    }

    #[test]
    fn switching_screens_mid_dwell_restarts_the_timer() {
        let t0 = Instant::now();
        let (d, _) = summon_step(None, SECOND, PRIMARY, true, t0);
        let (d, go) = summon_step(d, THIRD, PRIMARY, true, t0 + SUMMON_DWELL);
        assert_eq!(go, None, "time on another screen does not count");
        assert_eq!(d.map(|x| x.0), Some(THIRD));
    }

    #[test]
    fn the_current_screen_never_summons() {
        let t0 = Instant::now();
        let (d, go) = summon_step(
            Some((PRIMARY, t0)),
            PRIMARY,
            PRIMARY,
            true,
            t0 + Duration::from_secs(5),
        );
        assert_eq!((d, go), (None, None));
    }
}
