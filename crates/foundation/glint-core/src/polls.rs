// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Live data of which there may be several: one per account, host, symbol...
//! Like `Feed`, each is read on a thread of its own while something asks for
//! it, and a change redraws the views.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};

use crate::feed::changed;

/// How long views have to ask again once nudged.
const GRACE: Duration = Duration::from_millis(1500);
/// After a failed read: the first wait, doubled each time, up to the last.
const RETRY: (Duration, Duration) = (Duration::from_secs(20), Duration::from_secs(1800));

pub struct Polls<T: 'static> {
    name: &'static str,
    every: Duration,
    read: fn(&str) -> Result<T, String>,
    all: Mutex<BTreeMap<String, Arc<Poll<T>>>>,
}

struct Poll<T> {
    state: Mutex<State<T>>,
    wake: Condvar,
}

struct State<T> {
    last: Reading<T>,
    failures: u32,
    wanted: bool,
    running: bool,
    /// Read again now.
    now: bool,
}

/// What is known of one of them.
pub struct Reading<T> {
    pub value: Option<Arc<T>>,
    /// Why the last read failed, if it did.
    pub error: Option<String>,
}

impl<T> Clone for Reading<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            error: self.error.clone(),
        }
    }
}

impl<T: PartialEq + Send + Sync + 'static> Polls<T> {
    pub const fn new(
        name: &'static str,
        every: Duration,
        read: fn(&str) -> Result<T, String>,
    ) -> Self {
        Self {
            name,
            every,
            read,
            all: Mutex::new(BTreeMap::new()),
        }
    }

    /// What was last read of `key`; asks for the next ones.
    pub fn get(&'static self, key: &str) -> Reading<T> {
        let poll = {
            let mut all = self.all.lock();
            match all.get(key) {
                Some(p) => p.clone(),
                None => {
                    let p = Arc::new(Poll {
                        state: Mutex::new(State {
                            last: Reading {
                                value: None,
                                error: None,
                            },
                            failures: 0,
                            wanted: true,
                            running: false,
                            now: false,
                        }),
                        wake: Condvar::new(),
                    });
                    all.insert(key.into(), p.clone());
                    p
                }
            }
        };
        let mut s = poll.state.lock();
        s.wanted = true;
        if !s.running {
            s.running = true;
            let (key, poll) = (key.to_string(), poll.clone());
            let started = std::thread::Builder::new()
                .name(self.name.into())
                .spawn(move || self.run(&key, &poll));
            if let Err(e) = started {
                s.running = false;
                log::error!("{}: {e}", self.name);
            }
        }
        s.last.clone()
    }

    /// Reads all of them again now (a key was saved), as they are asked for.
    pub fn refresh(&self) {
        for p in self.all.lock().values() {
            let mut s = p.state.lock();
            s.now = true;
            s.failures = 0;
            p.wake.notify_all();
        }
    }

    fn run(&self, key: &str, poll: &Poll<T>) {
        loop {
            {
                let mut s = poll.state.lock();
                s.wanted = false;
                s.now = false;
            }
            let read = self.read;
            let read = std::panic::catch_unwind(move || read(key))
                .unwrap_or_else(|_| Err("panicked".into()));
            let mut s = poll.state.lock();
            let wait = match read {
                Ok(v) => {
                    s.failures = 0;
                    let same = s.last.error.is_none() && s.last.value.as_deref() == Some(&v);
                    if !same {
                        s.last = Reading {
                            value: Some(Arc::new(v)),
                            error: None,
                        };
                        changed();
                    }
                    self.every
                }
                Err(e) => {
                    log::warn!("{}: {e}", self.name);
                    if s.last.error.as_ref() != Some(&e) {
                        s.last.error = Some(e);
                        changed();
                    }
                    let wait = RETRY.0 * 2u32.saturating_pow(s.failures.min(8));
                    s.failures += 1;
                    wait.min(RETRY.1)
                }
            };
            let until = Instant::now() + wait;
            while !s.now {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                poll.wake.wait_for(&mut s, left);
            }
            if s.wanted {
                continue;
            }
            drop(s);
            changed();
            let mut s = poll.state.lock();
            let until = Instant::now() + GRACE;
            while !s.wanted && Instant::now() < until {
                poll.wake.wait_for(&mut s, GRACE / 10);
            }
            if !s.wanted {
                s.running = false;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_is_read_by_itself() {
        static P: Polls<String> = Polls::new("test", Duration::from_secs(60), |k| {
            if k == "bad" {
                Err("no".into())
            } else {
                Ok(format!("{k}!"))
            }
        });
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let (a, b) = (P.get("a"), P.get("bad"));
            if let (Some(v), Some(e)) = (a.value, b.error) {
                assert_eq!((v.as_str(), e.as_str()), ("a!", "no"));
                break;
            }
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
