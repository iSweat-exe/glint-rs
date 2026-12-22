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
use std::time::Duration;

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

/// Where the dock's icons are now.
pub fn set_targets(targets: Targets) {
    *TARGETS.lock() = Some(targets);
}

fn targets() -> Targets {
    TARGETS.lock().clone().unwrap_or_default()
}

/// Brings a minimized window back with the animation: false when there is
/// none for it, and the caller restores it itself.
pub fn restore(window: isize) -> bool {
    let kept = KEPT.lock().as_ref().is_some_and(|k| k.contains(&window));
    if !kept || !ON.load(Ordering::SeqCst) {
        return false;
    }
    send(Command::Restore(window));
    true
}

/// Minimizes a window with the animation: false when its picture is not
/// ready, and the caller minimizes it itself.
pub fn minimize(window: isize) -> bool {
    if window == 0 || !ON.load(Ordering::SeqCst) || WATCHED.load(Ordering::SeqCst) != window {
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

fn commands() -> Vec<Command> {
    COMMANDS
        .lock()
        .map(|mut c| std::mem::take(&mut *c))
        .unwrap_or_default()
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
