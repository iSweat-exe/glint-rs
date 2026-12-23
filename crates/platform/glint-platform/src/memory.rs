// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Gives idle memory back to Windows: once nothing has moved for a while, the
//! process's pages leave its working set. What is used again comes back from
//! Windows' standby list.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Threading::GetCurrentProcess;

/// Nothing moved for this long: idle.
const AFTER: Duration = Duration::from_secs(3);

/// When something last moved, and whether the memory was given back since.
struct Idle {
    since: Option<Instant>,
    given: bool,
}

impl Idle {
    fn busy(&mut self, now: Instant) {
        self.since = Some(now);
        self.given = false;
    }

    /// True once per rest, `AFTER` the last movement.
    fn due(&mut self, now: Instant) -> bool {
        let since = *self.since.get_or_insert(now);
        if self.given || now.duration_since(since) < AFTER {
            return false;
        }
        self.given = true;
        true
    }
}

static IDLE: Mutex<Idle> = Mutex::new(Idle {
    since: None,
    given: false,
});

/// Something is moving or under the pointer.
pub fn busy() {
    IDLE.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .busy(Instant::now());
}

/// To call on a timer: empties the working set once per rest.
pub fn trim_when_idle() {
    let due = IDLE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .due(Instant::now());
    if due {
        // SAFETY: this process's own working set; the handle is a pseudo one.
        let _ = unsafe { EmptyWorkingSet(GetCurrentProcess()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_given_back_once_per_rest() {
        let t = Instant::now();
        let mut idle = Idle {
            since: None,
            given: false,
        };
        assert!(!idle.due(t));
        assert!(!idle.due(t + AFTER / 2));
        assert!(idle.due(t + AFTER));
        assert!(!idle.due(t + AFTER * 2), "once");
        idle.busy(t + AFTER * 3);
        assert!(!idle.due(t + AFTER * 3 + AFTER / 2));
        assert!(idle.due(t + AFTER * 4));
    }
}
