// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The genie: a minimized window is drawn into its app's icon in the dock,
//! and comes back out of it. No code goes into other programs: the window in
//! front is watched (its last frame is kept by Windows Graphics Capture) and
//! its own minimize animation is turned off; when it minimizes, that frame
//! is animated by `overlay.rs`.
//!
//! The frame must be on screen before the window goes, or the desktop shows
//! through. Two ways to hear in time (`input.rs`): the DLL of
//! `glint-genie-hook`, or, with nothing loaded elsewhere, catching a click on
//! the minimize button and Win+Down.
//!
//! All of it happens on one thread of its own, fed by Windows' window events.

#![cfg(windows)]

mod capture;
mod engine;
mod input;
mod mesh;
mod overlay;

use std::collections::{HashMap, HashSet};
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

/// A command is waiting.
const COMMAND: u32 = WM_APP + 1;

/// Where windows go, in screen px.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Targets {
    /// An app's icon, by its exe (lowercase file name).
    pub apps: HashMap<String, RECT>,
    /// For the apps without one.
    pub fallback: RECT,
    /// The dock is at the top of the screen.
    pub top: bool,
    /// The dock's window: windows fly under it, under its icons (0: the dock
    /// is away, over everything).
    pub under: isize,
}

enum Command {
    Speed(Option<Duration>),
    Restore(isize),
    Minimize(isize),
    /// Turns everything back as it was, then answers.
    Stop(mpsc::Sender<()>),
}

static COMMANDS: StdMutex<Vec<Command>> = StdMutex::new(Vec::new());
static TARGETS: Mutex<Option<Targets>> = Mutex::new(None);
/// The minimized windows whose picture is kept.
static KEPT: Mutex<Option<HashSet<isize>>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);
static ON: AtomicBool = AtomicBool::new(false);
/// The DLL method is chosen.
static DLL: AtomicBool = AtomicBool::new(true);
/// The DLL's hook is in place.
static HOOKED: AtomicBool = AtomicBool::new(false);

/// The window in the air (0: none), and whether it is on its way back.
static FLYING: AtomicIsize = AtomicIsize::new(0);
static RETURNING: AtomicBool = AtomicBool::new(false);

/// Which way to hear of a minimize: the DLL, or nothing outside Glint.
pub fn set_dll(dll: bool) {
    if DLL.swap(dll, Ordering::SeqCst) != dll && ON.load(Ordering::SeqCst) {
        input::listen(false);
        input::listen(true);
    }
}
/// The window whose picture is being taken (0: none).
static WATCHED: AtomicIsize = AtomicIsize::new(0);

/// How long the animation lasts; none turns the genie off.
pub fn set_duration(duration: Option<Duration>) {
    let on = duration.is_some();
    if !on && !ON.load(Ordering::SeqCst) {
        return;
    }
    ON.store(on, Ordering::SeqCst);
    if on {
        start();
    }
    input::listen(on);
    send(Command::Speed(duration));
}

/// An icon takes a window in, or lets one out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landing {
    /// The app's exe (lowercase file name).
    pub app: String,
    /// When the window reaches the icon, or springs from it.
    pub at: Instant,
    pub out: bool,
}

static LANDINGS: Mutex<Vec<Landing>> = Mutex::new(Vec::new());

/// The landings since the last call, for the icons to move with them.
pub fn take_landings() -> Vec<Landing> {
    std::mem::take(&mut *LANDINGS.lock())
}

/// Where the dock's icons are now.
pub fn set_targets(targets: Targets) {
    *TARGETS.lock() = Some(targets);
}

fn targets() -> Targets {
    TARGETS.lock().clone().unwrap_or_default()
}

/// Brings a minimized window back with the animation: false when there is
/// none for it, and the caller restores it itself.
///
/// Asked while the window is in the air, it waits its turn; on its way back
/// already, the same click means "go again".
pub fn restore(window: isize) -> bool {
    if !ON.load(Ordering::SeqCst) {
        return false;
    }
    if FLYING.load(Ordering::SeqCst) == window && window != 0 {
        send(if RETURNING.load(Ordering::SeqCst) {
            Command::Minimize(window)
        } else {
            Command::Restore(window)
        });
        return true;
    }
    let kept = KEPT.lock().as_ref().is_some_and(|k| k.contains(&window));
    if kept {
        send(Command::Restore(window));
    }
    kept
}

/// Minimizes a window with the animation: false when its picture is not
/// ready, and the caller minimizes it itself. It waits its turn too.
pub fn minimize(window: isize) -> bool {
    if window == 0 || !ON.load(Ordering::SeqCst) {
        return false;
    }
    if FLYING.load(Ordering::SeqCst) == window {
        // Already going away: nothing to add.
        if RETURNING.load(Ordering::SeqCst) {
            send(Command::Minimize(window));
        }
        return true;
    }
    if WATCHED.load(Ordering::SeqCst) != window {
        return false;
    }
    send(Command::Minimize(window));
    true
}

/// Glint is ending: windows get their own animations back.
pub fn shutdown() {
    if !ON.swap(false, Ordering::SeqCst) {
        return;
    }
    input::listen(false);
    let (done, wait) = mpsc::channel();
    send(Command::Stop(done));
    let _ = wait.recv_timeout(Duration::from_secs(2));
}

fn send(command: Command) {
    if let Ok(mut commands) = COMMANDS.lock() {
        commands.push(command);
    }
    let thread = THREAD.load(Ordering::SeqCst);
    if thread != 0 {
        unsafe {
            let _ = PostThreadMessageW(thread, COMMAND, WPARAM(0), LPARAM(0));
        }
    }
}

/// The window a command moves.
fn moved(command: &Command) -> Option<isize> {
    match command {
        Command::Minimize(w) | Command::Restore(w) => Some(*w),
        _ => None,
    }
}

/// What waits; of several moves of one window, only the last.
fn commands() -> Vec<Command> {
    let mut all = COMMANDS
        .lock()
        .map(|mut c| std::mem::take(&mut *c))
        .unwrap_or_default();
    let mut seen = HashSet::new();
    all.reverse();
    all.retain(|c| moved(c).is_none_or(|w| seen.insert(w)));
    all.reverse();
    all
}

/// Starts the thread, once, and waits until it can be written to.
fn start() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let (ready, started) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("genie".into())
            .spawn(move || engine::run(&ready));
        match thread {
            Ok(_) => {
                let _ = started.recv();
            }
            Err(e) => log::warn!("genie: {e}"),
        }
    });
}
