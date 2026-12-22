// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The genie's thread: window events in, animations out.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_OBJECT_DESTROY, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, GA_ROOT, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetForegroundWindow,
    GetMessageW, GetWindowLongPtrW, IsIconic, IsWindowVisible, MSG, OBJID_WINDOW, PM_NOREMOVE,
    PeekMessageW, PostThreadMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_USER, WS_EX_TOOLWINDOW,
    WS_MINIMIZEBOX,
};

use glint_platform::process;

use crate::capture::{Picture, Watch};
use crate::input::post_minimize;
use crate::overlay::{Flight, Overlay};
use crate::{COMMAND, Command, KEPT, THREAD, WATCHED, commands, targets};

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

    /// Asked to before the window goes: its picture covers it first.
    fn minimize(&mut self, window: isize) {
        if self.watch.as_ref().is_none_or(|w| w.window != window)
            || unsafe { IsIconic(hwnd(window)) }.as_bool()
        {
            post_minimize(window);
            return;
        }
        self.fly_away(window, || {
            post_minimize(window);
            // Gone before the picture leaves its place.
            let asked = Instant::now();
            while !unsafe { IsIconic(hwnd(window)) }.as_bool()
                && asked.elapsed() < Duration::from_millis(100)
            {
                std::thread::sleep(Duration::from_millis(1));
            }
        });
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
        })
    }

    /// The window went by itself (its own button, another program).
    fn minimized(&mut self, window: isize) {
        if self.watch.as_ref().is_some_and(|w| w.window == window) {
            self.fly_away(window, || {});
        }
    }

    /// The watched window into the dock; `leave` runs once its picture is on
    /// screen, and is run even without one.
    fn fly_away(&mut self, window: isize, leave: impl FnOnce()) {
        let flight = self.duration.and_then(|duration| {
            let picture = self.unwatch()?.into_picture()?;
            let flight = self.flight(window, picture.rect)?;
            Some((duration, picture, flight))
        });
        let Some((duration, picture, flight)) = flight else {
            leave();
            return;
        };
        let Some(overlay) = self.overlay() else {
            leave();
            return;
        };
        if let Err(e) = overlay.fly(&picture, &flight, duration, false, leave, || {}) {
            log::warn!("genie: {e}");
            self.overlay = None;
            return;
        }
        self.kept.retain(|k| k.0 != window);
        self.kept.push((window, picture));
        if self.kept.len() > KEEP {
            self.kept.remove(0);
        }
        self.publish();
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
                let Some(overlay) = self.overlay() else {
                    show();
                    return;
                };
                if let Err(e) = overlay.fly(&picture, &flight, duration, true, || {}, show) {
                    log::warn!("genie: {e}");
                    self.overlay = None;
                    show();
                }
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
        let _ = ready.send(());

        let mut engine = Engine::default();
        // Commands sent before the thread could be posted to.
        let mut first = true;
        while first || GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if !first {
                if msg.hwnd.0.is_null() && msg.message == FRAME {
                    if let Some(watch) = engine.watch.as_mut() {
                        watch.take_frame();
                    }
                } else if !(msg.hwnd.0.is_null() && msg.message == COMMAND) {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            first = false;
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
        }
        for hook in hooks {
            let _ = UnhookWinEvent(hook);
        }
    }
}
