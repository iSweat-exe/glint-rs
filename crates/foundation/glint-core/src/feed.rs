// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Live data: a value read again every so often, on a thread of its own,
//! while something asks for it.
//!
//! Views call `get` while they render, which keeps the feed going; when the
//! value changes, `version` does, and the dock draws again. A feed nothing
//! asked for since its last read nudges the views once (they may show a value
//! that did not change), then stops, and lets go of what it had opened.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};

static VERSION: AtomicU64 = AtomicU64::new(0);

/// Changes when any live value does.
pub fn version() -> u64 {
    VERSION.load(Ordering::Relaxed)
}

/// Something the views show changed.
pub fn changed() {
    VERSION.fetch_add(1, Ordering::Relaxed);
}

/// How long views have to ask again once nudged.
const GRACE: Duration = Duration::from_millis(1500);
/// A feed that holds something open waits this long before letting go: a view
/// that comes right back finds it open.
const LINGER: Duration = Duration::from_secs(5);
/// After a failed read: the first wait, doubled each time, up to the last.
const RETRY: (Duration, Duration) = (Duration::from_secs(20), Duration::from_secs(1800));

pub struct Feed<T: 'static> {
    name: &'static str,
    every: Duration,
    read: fn() -> Result<T, String>,
    /// Closes what `read` keeps open, when the feed stops.
    release: Option<fn()>,
    state: Mutex<State<T>>,
    wake: Condvar,
}

struct State<T> {
    value: Option<Arc<T>>,
    error: Option<String>,
    /// Failures in a row.
    failures: u32,
    read_at: Option<Instant>,
    /// Asked for since the last read.
    wanted: bool,
    running: bool,
    /// Read again now.
    now: bool,
    /// Counts the changes made meanwhile: a read started before one is stale.
    epoch: u64,
}

impl<T: PartialEq + Send + Sync + 'static> Feed<T> {
    pub const fn new(name: &'static str, every: Duration, read: fn() -> Result<T, String>) -> Self {
        Self {
            name,
            every,
            read,
            release: None,
            state: Mutex::new(State {
                value: None,
                error: None,
                failures: 0,
                read_at: None,
                wanted: false,
                running: false,
                now: false,
                epoch: 0,
            }),
            wake: Condvar::new(),
        }
    }

    /// Calls `release` when the feed stops.
    pub const fn releasing(mut self, release: fn()) -> Self {
        self.release = Some(release);
        self
    }

    /// The last value read (none yet, at first); asks for the next ones.
    pub fn get(&'static self) -> Option<Arc<T>> {
        let mut s = self.state.lock();
        s.wanted = true;
        if !s.running {
            s.running = true;
            let started = std::thread::Builder::new()
                .name(self.name.into())
                .spawn(move || self.run());
            if let Err(e) = started {
                s.running = false;
                log::error!("{}: {e}", self.name);
            }
        }
        s.value.clone()
    }

    /// The last value, without asking for more.
    pub fn peek(&self) -> Option<Arc<T>> {
        self.state.lock().value.clone()
    }

    /// Why the last read failed, if it did.
    pub fn error(&self) -> Option<String> {
        self.state.lock().error.clone()
    }

    /// Reads again now, if something asks for it.
    pub fn refresh(&self) {
        let mut s = self.state.lock();
        s.now = true;
        s.read_at = None;
        s.failures = 0;
        self.wake.notify_all();
    }

    /// Changes the value at once (the effect of an action, before it is read).
    pub fn update(&self, f: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        let mut s = self.state.lock();
        let Some(value) = &mut s.value else { return };
        f(Arc::make_mut(value));
        s.epoch += 1;
        drop(s);
        changed();
    }

    /// A value that came by itself (an event).
    pub fn set(&self, value: T) {
        let mut s = self.state.lock();
        s.epoch += 1;
        s.error = None;
        if s.value.as_deref() != Some(&value) {
            s.value = Some(Arc::new(value));
            drop(s);
            changed();
        }
    }

    /// Forgets the value (what it was read with changed), and reads again.
    pub fn clear(&self) {
        {
            let mut s = self.state.lock();
            s.value = None;
            s.error = None;
            s.epoch += 1;
        }
        self.refresh();
        changed();
    }

    fn run(&self) {
        loop {
            let mut s = self.state.lock();
            while !s.now && !self.wait(&s).is_zero() {
                let wait = self.wait(&s);
                self.wake.wait_for(&mut s, wait);
            }
            if !s.wanted {
                drop(s);
                changed();
                s = self.state.lock();
                let grace = if self.release.is_some() {
                    LINGER
                } else {
                    GRACE
                };
                let until = Instant::now() + grace;
                while !s.wanted && Instant::now() < until {
                    // `get` does not wake: checked a few times instead.
                    self.wake.wait_for(&mut s, GRACE / 10);
                }
                if !s.wanted {
                    if let Some(release) = self.release {
                        // Not under the lock: letting go may call back.
                        drop(s);
                        release();
                        s = self.state.lock();
                        if s.wanted {
                            continue;
                        }
                    }
                    s.running = false;
                    return;
                }
            }
            s.wanted = false;
            s.now = false;
            let epoch = s.epoch;
            drop(s);

            let read =
                std::panic::catch_unwind(self.read).unwrap_or_else(|_| Err("panicked".into()));
            self.take(read, epoch);
        }
    }

    fn take(&self, read: Result<T, String>, epoch: u64) {
        let mut s = self.state.lock();
        s.read_at = Some(Instant::now());
        match read {
            Ok(v) => {
                s.failures = 0;
                let recovered = s.error.take().is_some();
                let mut new = false;
                if s.epoch != epoch {
                    // Overtaken by a change: read again.
                    s.read_at = None;
                } else if s.value.as_deref() != Some(&v) {
                    s.value = Some(Arc::new(v));
                    new = true;
                }
                drop(s);
                if new || recovered {
                    changed();
                }
            }
            Err(e) => {
                s.failures += 1;
                let new = s.error.as_ref() != Some(&e);
                if new {
                    log::warn!("{}: {e}", self.name);
                }
                s.error = Some(e);
                drop(s);
                if new {
                    changed();
                }
            }
        }
    }

    /// How long until the next read.
    fn wait(&self, s: &State<T>) -> Duration {
        let Some(at) = s.read_at else {
            return Duration::ZERO;
        };
        let every = match s.failures {
            0 => self.every,
            n => RETRY
                .0
                .saturating_mul(1 << (n - 1).min(10))
                .min(RETRY.1)
                .max(self.every.min(RETRY.0)),
        };
        every.saturating_sub(at.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    static READS: AtomicU32 = AtomicU32::new(0);
    static COUNT: Feed<u32> = Feed::new("count", Duration::from_millis(10), || {
        Ok(READS.fetch_add(1, Ordering::SeqCst))
    });

    fn until(f: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    #[test]
    fn it_reads_while_asked_for_then_stops() {
        let before = version();
        assert!(until(|| COUNT.get().is_some_and(|v| *v > 3)));
        assert!(version() > before);
        assert!(until(|| !COUNT.state.lock().running));
        let reads = READS.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(READS.load(Ordering::SeqCst), reads);
    }

    static RELEASED: AtomicU32 = AtomicU32::new(0);
    static HELD: Feed<u32> =
        Feed::new("held", Duration::from_millis(10), || Ok(1)).releasing(|| {
            RELEASED.fetch_add(1, Ordering::SeqCst);
        });

    #[test]
    fn a_feed_nobody_asks_lets_go() {
        assert!(until(|| HELD.get().is_some()));
        assert!(until(|| !HELD.state.lock().running));
        assert_eq!(RELEASED.load(Ordering::SeqCst), 1);
    }

    static FAILS: Feed<u32> = Feed::new("fails", Duration::from_millis(10), || Err("no".into()));

    #[test]
    fn a_failure_is_told() {
        assert!(until(|| {
            FAILS.get();
            FAILS.error().as_deref() == Some("no")
        }));
        assert_eq!(FAILS.peek(), None);
    }
}
