// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Loading icons on demand: what is on screen asks for its icon, and a thread
//! of its own extracts them, the latest asked first. Nothing is kept here: an
//! icon is handed over, then forgotten once it left the screen. One thread:
//! the shell hands out generic icons under concurrent use, and wants an
//! apartment.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

use crate::START;
use crate::icons::{AppIcon, extract};
use crate::installed;

/// A failed icon is asked again after this long, then twice as long, up to
/// the maximum: the shell may have none yet after a login or an install.
const RETRY: Duration = Duration::from_secs(2);
const RETRY_MAX: Duration = Duration::from_secs(60);
/// Start's apps are not listed again before this.
const LISTED: Duration = Duration::from_secs(15);
/// Their list failed (the shell is not ready): listed again after this.
const LIST_RETRY: Duration = Duration::from_secs(3);

enum State {
    /// Asked for.
    Queued,
    Ready(AppIcon),
    /// Handed over.
    Taken,
    Failed {
        again: Instant,
        wait: Duration,
    },
}

#[derive(Default)]
struct Queue {
    icons: HashMap<String, State>,
    /// Asked for, and the size it is drawn at (device px).
    asked: Vec<(String, u32)>,
    /// When Start's apps are to be listed.
    list: Option<Instant>,
    /// When they last were.
    listed: Option<Instant>,
}

impl Queue {
    /// Asks for an icon unless it is there, coming, or failed a moment ago.
    fn ask(&mut self, path: &str, px: u32, now: Instant) -> bool {
        match self.icons.get_mut(path) {
            // Not asked again until it fails or comes.
            Some(State::Failed { again, .. }) if now >= *again => *again = now + RETRY_MAX,
            Some(_) => return false,
            None => {
                self.icons.insert(path.to_string(), State::Queued);
            }
        }
        self.asked.push((path.to_string(), px));
        true
    }

    fn fail(&mut self, path: String, now: Instant) {
        let wait = match self.icons.get(&path) {
            Some(State::Failed { wait, .. }) => (*wait * 2).min(RETRY_MAX),
            _ => RETRY,
        };
        let again = now + wait;
        self.icons.insert(path, State::Failed { again, wait });
    }

    fn take(&mut self, path: &str) -> Option<AppIcon> {
        let state = self.icons.get_mut(path)?;
        if !matches!(state, State::Ready(_)) {
            return None;
        }
        match std::mem::replace(state, State::Taken) {
            State::Ready(icon) => Some(icon),
            _ => None,
        }
    }

    /// Drops the icons that came for apps no longer on screen.
    fn drop_ready(&mut self) {
        self.icons.retain(|_, s| !matches!(s, State::Ready(_)));
    }
}

struct Loader {
    queue: Mutex<Queue>,
    work: Condvar,
    /// Counts the icons that became ready.
    version: AtomicU64,
}

impl Loader {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn loader() -> &'static Loader {
    static LOADER: OnceLock<Loader> = OnceLock::new();
    let mut first = false;
    let loader = LOADER.get_or_init(|| {
        first = true;
        Loader {
            queue: Mutex::default(),
            work: Condvar::new(),
            version: AtomicU64::new(0),
        }
    });
    if first {
        let spawned = std::thread::Builder::new()
            .name("icons".into())
            .spawn(move || run(loader));
        if let Err(e) = spawned {
            log::error!("icons: no thread: {e}");
        }
    }
    loader
}

/// Asks for the icon of an app on screen, drawn at `px` (device px);
/// `icons_version` changes once it came.
pub fn ask_icon(path: &str, px: u32) {
    if path == START {
        return;
    }
    let loader = loader();
    if loader.queue().ask(path, px, Instant::now()) {
        loader.work.notify_one();
    }
}

/// The icon, if it came. Its pixels are handed over, not copied.
pub fn take_icon(path: &str) -> Option<AppIcon> {
    loader().queue().take(path)
}

/// The app left the screen: its icon will be asked for again.
pub fn forget_icon(path: &str) {
    let mut queue = loader().queue();
    if matches!(queue.icons.get(path), Some(State::Taken)) {
        queue.icons.remove(path);
    }
}

/// Nothing on screen waits for the icons that came and were not taken.
pub fn drop_untaken_icons() {
    loader().queue().drop_ready();
}

/// Lists Start's apps in the background (not their icons), unless it was just
/// done.
pub fn prepare_installed() {
    let loader = loader();
    let mut queue = loader.queue();
    if queue.listed.is_some_and(|at| at.elapsed() < LISTED) {
        return;
    }
    queue.list.get_or_insert_with(Instant::now);
    drop(queue);
    loader.work.notify_one();
}

/// Changes whenever an icon came: what shows icons draws again.
pub fn icons_version() -> u64 {
    loader().version.load(Ordering::Relaxed)
}

fn run(loader: &'static Loader) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    loop {
        let asked = {
            let mut queue = loader.queue();
            loop {
                // Before the icons: a search waits for it.
                let now = Instant::now();
                if queue.list.is_some_and(|at| at <= now) {
                    queue.list = None;
                    break None;
                }
                if let Some(asked) = queue.asked.pop() {
                    break Some(asked);
                }
                let wait = queue.list.map_or(RETRY_MAX, |at| at - now);
                queue = loader
                    .work
                    .wait_timeout(queue, wait)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
        };
        match asked {
            Some((path, px)) => load(loader, path, px),
            None => list(loader),
        }
    }
}

fn list(loader: &Loader) {
    let done = installed::refresh();
    let mut queue = loader.queue();
    match done {
        Ok(changed) => {
            queue.listed = Some(Instant::now());
            drop(queue);
            if changed {
                loader.version.fetch_add(1, Ordering::Relaxed);
            }
        }
        Err(()) => {
            log::warn!("apps: Start's list is empty, asked again");
            queue.list = Some(Instant::now() + LIST_RETRY);
        }
    }
}

fn load(loader: &Loader, path: String, px: u32) {
    let icon = extract(&path, px);
    let mut queue = loader.queue();
    match icon {
        Some(icon) => {
            queue.icons.insert(path, State::Ready(icon));
            drop(queue);
            loader.version.fetch_add(1, Ordering::Relaxed);
        }
        None => {
            log::debug!("icons: none for {path}");
            queue.fail(path, Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_is_asked_once() {
        let (mut q, t) = (Queue::default(), Instant::now());
        assert!(q.ask("a", 46, t));
        assert!(!q.ask("a", 46, t));
        assert_eq!(q.asked.len(), 1);
    }

    #[test]
    fn a_failure_is_asked_again_later_and_later() {
        let (mut q, t) = (Queue::default(), Instant::now());
        assert!(q.ask("a", 34, t));
        q.asked.clear();
        q.fail("a".into(), t);
        assert!(!q.ask("a", 34, t + RETRY / 2));
        assert!(q.ask("a", 34, t + RETRY));
        q.fail("a".into(), t + RETRY);
        assert!(!q.ask("a", 34, t + RETRY * 2));
        assert!(q.ask("a", 34, t + RETRY * 3));
    }
}
