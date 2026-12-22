// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The genie's thread: window events in, animations out.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::{OnceLock, mpsc};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EVENT_OBJECT_DESTROY,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, GA_ROOT,
    GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetForegroundWindow, GetMessageW, GetWindowLongPtrW,
    IsIconic, IsWindowVisible, MSG, OBJID_WINDOW, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    RegisterClassW, RegisterWindowMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_USER, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_MINIMIZEBOX, WS_POPUP,
};

use glint_platform::process;
use windows::core::w;

use crate::capture::{Picture, Watch};
use crate::input::post_minimize;
use crate::mesh::Scene;
use crate::overlay::{Flight, Overlay};
use crate::{
    COMMAND, Command, FLYING, HOOKED, KEPT, LANDINGS, Landing, RETURNING, THREAD, WATCHED,
    commands, targets,
};

/// A frame of the watched window arrived.
pub(crate) const FRAME: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;
/// Pictures of minimized windows kept at most (a 4K one is 33 MB).
const KEEP: usize = 6;

thread_local! {
    /// The window events not handled yet: (event, window).
    static EVENTS: RefCell<Vec<(u32, isize)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    // The window itself, not one of its parts.
    if object == OBJID_WINDOW.0 && child == 0 && !window.0.is_null() {
        EVENTS.with_borrow_mut(|e| e.push((event, window.0 as isize)));
        // Windows calls this from inside `GetMessageW`, which does not return
        // for it: a message of our own makes the loop look.
        unsafe {
            let _ = PostThreadMessageW(GetCurrentThreadId(), COMMAND, WPARAM(0), LPARAM(0));
        }
    }
}

fn hwnd(window: isize) -> HWND {
    HWND(window as *mut _)
}

/// The window's own minimize and restore animations, on or off. False when
/// Windows does not let us (an elevated program's window).
fn set_transitions(window: isize, on: bool) -> bool {
    let disabled = windows::core::BOOL::from(!on);
    unsafe {
        DwmSetWindowAttribute(
            hwnd(window),
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const disabled).cast(),
            size_of_val(&disabled) as u32,
        )
    }
    .is_ok()
}

/// An app's main window: one that can be minimized.
fn eligible(window: isize) -> bool {
    let h = hwnd(window);
    unsafe {
        IsWindowVisible(h).as_bool()
            && !IsIconic(h).as_bool()
            && GetAncestor(h, GA_ROOT) == h
            && GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_MINIMIZEBOX.0 != 0
            && GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
            && process::of_window(h) != std::process::id()
    }
}

/// The exe of a window's process (lowercase file name), as the dock's apps.
fn app_of(window: isize) -> String {
    process::exe(process::of_window(hwnd(window)))
        .and_then(|p| {
            std::path::Path::new(&p)
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
        })
        .unwrap_or_default()
}

#[derive(Default)]
struct Engine {
    duration: Option<Duration>,
    watch: Option<Watch>,
    overlay: Option<Overlay>,
    /// Windows whose animations were turned off.
    calmed: HashSet<isize>,
    /// The minimized windows' pictures, the newest last.
    kept: Vec<(isize, Picture)>,
    apps: HashMap<isize, String>,
    /// On screen, waiting for the window to go.
    pending: Option<Departure>,
    /// The picture of the window just brought back, for when it leaves again
    /// before its capture has a frame.
    spare: Option<(isize, Picture)>,
}

/// A window on its way to the dock.
struct Departure {
    window: isize,
    picture: Picture,
    scene: Scene,
    duration: Duration,
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::default();
}

impl Engine {
    fn overlay(&mut self) -> Option<&mut Overlay> {
        if self.overlay.is_none() {
            self.overlay = Overlay::new().map_err(|e| log::warn!("genie: {e}")).ok();
        }
        self.overlay.as_mut()
    }

    fn publish(&self) {
        *KEPT.lock() = Some(self.kept.iter().map(|k| k.0).collect());
    }

    fn set_duration(&mut self, duration: Option<Duration>) {
        self.duration = duration;
        if duration.is_some() {
            let front = unsafe { GetForegroundWindow() };
            self.watch(front.0 as isize);
            return;
        }
        self.unwatch();
        self.spare = None;
        self.kept.clear();
        self.publish();
        for window in self.calmed.drain() {
            set_transitions(window, true);
        }
        self.apps.clear();
        self.overlay = None;
    }

    /// The window in front: the next that can be minimized.
    fn watch(&mut self, window: isize) {
        if self.duration.is_none()
            || self.watch.as_ref().is_some_and(|w| w.window == window)
            || !eligible(window)
        {
            return;
        }
        // The watched window may have minimized before we heard of it: the
        // next one comes to the front first.
        if let Some(old) = self.watch.as_ref().map(|w| w.window)
            && unsafe { IsIconic(hwnd(old)) }.as_bool()
        {
            self.minimized(old);
        }
        let Some(device) = self.overlay().map(|o| o.device().clone()) else {
            return;
        };
        self.unwatch();
        if !set_transitions(window, false) {
            return;
        }
        self.calmed.insert(window);
        self.apps.insert(window, app_of(window));
        match Watch::new(&device, window) {
            Ok(w) => {
                self.watch = Some(w);
                WATCHED.store(window, Ordering::SeqCst);
            }
            Err(e) => {
                log::debug!("genie: no capture: {e}");
                set_transitions(window, true);
                self.calmed.remove(&window);
            }
        }
    }

    fn unwatch(&mut self) -> Option<Watch> {
        WATCHED.store(0, Ordering::SeqCst);
        self.watch.take()
    }

    /// Asked to by the dock.
    fn minimize(&mut self, window: isize) {
        // The DLL tells of this one too, and its way is followed.
        if HOOKED.load(Ordering::SeqCst) {
            post_minimize(window);
            return;
        }
        self.cover(window);
        post_minimize(window);
        // Gone before the picture leaves its place.
        let asked = Instant::now();
        while self.pending.is_some()
            && !unsafe { IsIconic(hwnd(window)) }.as_bool()
            && asked.elapsed() < Duration::from_millis(100)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        self.depart();
    }

    /// Puts the window's picture over it.
    fn cover(&mut self, window: isize) {
        let Some(duration) = self.duration else {
            return;
        };
        let watched = self.watch.as_ref().is_some_and(|w| w.window == window);
        let taken = watched
            .then(|| self.unwatch())
            .flatten()
            .and_then(Watch::into_picture);
        let spare = self.spare.take().filter(|(w, _)| *w == window);
        let Some(picture) = taken.or_else(|| spare.map(|(_, p)| p)) else {
            return;
        };
        let Some(flight) = self.flight(window, picture.rect) else {
            return;
        };
        let Some(overlay) = self.overlay() else {
            return;
        };
        FLYING.store(window, Ordering::SeqCst);
        RETURNING.store(false, Ordering::SeqCst);
        match overlay.open(&picture, &flight, false) {
            Ok(scene) => {
                self.pending = Some(Departure {
                    window,
                    picture,
                    scene,
                    duration,
                });
            }
            Err(e) => {
                log::warn!("genie: {e}");
                FLYING.store(0, Ordering::SeqCst);
                self.overlay = None;
            }
        }
    }

    /// The covered window's way into the dock.
    fn depart(&mut self) {
        let Some(d) = self.pending.take() else {
            return;
        };
        if let Some(app) = self.apps.get(&d.window) {
            // Felt as the last of the window comes in.
            let at = Instant::now() + d.duration.mul_f32(0.8);
            LANDINGS.lock().push(Landing {
                app: app.clone(),
                at,
                out: false,
            });
        }
        let Some(overlay) = self.overlay.as_mut() else {
            return;
        };
        if let Err(e) = overlay.run(&d.picture, &d.scene, d.duration, false, || {}) {
            log::warn!("genie: {e}");
            FLYING.store(0, Ordering::SeqCst);
            self.overlay = None;
            return;
        }
        self.kept.retain(|k| k.0 != d.window);
        self.kept.push((d.window, d.picture));
        if self.kept.len() > KEEP {
            self.kept.remove(0);
        }
        self.publish();
        FLYING.store(0, Ordering::SeqCst);
    }

    fn flight(&self, window: isize, from: RECT) -> Option<Flight> {
        let t = targets();
        let slot = self
            .apps
            .get(&window)
            .and_then(|app| t.apps.get(app))
            .copied()
            .unwrap_or(t.fallback);
        // No dock drawn yet.
        (slot.right > slot.left).then_some(Flight {
            window: from,
            slot,
            top: t.top,
            under: t.under,
        })
    }

    /// The window went by itself (its own button, another program).
    fn minimized(&mut self, window: isize) {
        self.cover(window);
        self.depart();
    }

    fn restore(&mut self, window: isize) {
        let show = || unsafe {
            let h = hwnd(window);
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        };
        let at = self.kept.iter().position(|k| k.0 == window);
        let picture = at.map(|i| self.kept.remove(i).1);
        self.publish();
        let flight = picture.as_ref().and_then(|p| self.flight(window, p.rect));
        let minimized = unsafe { IsIconic(hwnd(window)) }.as_bool();
        match (picture, flight, self.duration) {
            (Some(picture), Some(flight), Some(duration)) if minimized => {
                let app = self.apps.get(&window).cloned();
                let Some(overlay) = self.overlay() else {
                    show();
                    return;
                };
                FLYING.store(window, Ordering::SeqCst);
                RETURNING.store(true, Ordering::SeqCst);
                // Its minimize button answers as soon as it shows.
                let arrive = || {
                    show();
                    WATCHED.store(window, Ordering::SeqCst);
                };
                let flown = overlay.open(&picture, &flight, true).and_then(|scene| {
                    if let Some(app) = app {
                        LANDINGS.lock().push(Landing {
                            app,
                            at: Instant::now(),
                            out: true,
                        });
                    }
                    overlay.run(&picture, &scene, duration, true, arrive)
                });
                match flown {
                    // Watched at once: it may be sent back before Windows
                    // says it is in front.
                    Ok(()) => {
                        self.spare = Some((window, picture));
                        self.watch(window);
                    }
                    Err(e) => {
                        log::warn!("genie: {e}");
                        self.overlay = None;
                        show();
                    }
                }
                FLYING.store(0, Ordering::SeqCst);
            }
            _ => show(),
        }
    }

    fn event(&mut self, event: u32, window: isize) {
        match event {
            EVENT_SYSTEM_FOREGROUND => self.watch(window),
            EVENT_SYSTEM_MINIMIZESTART => self.minimized(window),
            // Restored some other way: its picture is not needed any more.
            EVENT_SYSTEM_MINIMIZEEND => {
                self.kept.retain(|k| k.0 != window);
                self.publish();
                self.watch(window);
            }
            EVENT_OBJECT_DESTROY if self.calmed.remove(&window) => {
                self.apps.remove(&window);
                self.kept.retain(|k| k.0 != window);
                if self.watch.as_ref().is_some_and(|w| w.window == window) {
                    self.unwatch();
                }
                self.publish();
            }
            _ => {}
        }
    }
}

/// The registered message of the DLL (`glint-genie-hook`).
fn pre_minimize() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("Glint.PreMinimize")) })
}

/// The DLL's notice: the program waits while the picture goes up.
unsafe extern "system" fn link_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == pre_minimize() {
        ENGINE.with(|engine| {
            // Busy with another window: this one goes without.
            if let Ok(mut engine) = engine.try_borrow_mut() {
                let window = w.0 as isize;
                if !unsafe { IsIconic(hwnd(window)) }.as_bool() {
                    engine.cover(window);
                }
            }
        });
        // The loop takes it from here.
        unsafe {
            let _ = PostThreadMessageW(GetCurrentThreadId(), COMMAND, WPARAM(0), LPARAM(0));
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// The hidden window the DLL looks for.
fn make_link() -> Option<HWND> {
    let class = w!("GlintGenieLink");
    unsafe {
        RegisterClassW(&WNDCLASSW {
            lpszClassName: class,
            lpfnWndProc: Some(link_proc),
            ..Default::default()
        });
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
        .map_err(|e| log::warn!("genie: {e}"))
        .ok()
    }
}

pub(crate) fn run(ready: &mpsc::Sender<()>) {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        let mut msg = MSG::default();
        // Makes the thread's message queue before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        let hooks: Vec<_> = [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_DESTROY),
        ]
        .into_iter()
        .map(|(from, to)| {
            SetWinEventHook(
                from,
                to,
                None,
                Some(on_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        })
        .collect();
        let link = make_link();
        let _ = ready.send(());

        // Commands sent before the thread could be posted to.
        let mut first = true;
        while first || GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if !first {
                if msg.hwnd.0.is_null() && msg.message == FRAME {
                    ENGINE.with_borrow_mut(|engine| {
                        if let Some(watch) = engine.watch.as_mut() {
                            watch.take_frame();
                        }
                    });
                } else if !(msg.hwnd.0.is_null() && msg.message == COMMAND) {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            first = false;
            ENGINE.with_borrow_mut(|engine| {
                // Covered by the DLL's notice: the window is going now.
                engine.depart();
                for (event, window) in EVENTS.with_borrow_mut(std::mem::take) {
                    engine.event(event, window);
                }
                for command in commands() {
                    match command {
                        Command::Speed(duration) => engine.set_duration(duration),
                        Command::Restore(window) => engine.restore(window),
                        Command::Minimize(window) => engine.minimize(window),
                        Command::Stop(done) => {
                            engine.set_duration(None);
                            let _ = done.send(());
                        }
                    }
                }
            });
        }
        for hook in hooks {
            let _ = UnhookWinEvent(hook);
        }
        if let Some(link) = link {
            let _ = DestroyWindow(link);
        }
    }
}
