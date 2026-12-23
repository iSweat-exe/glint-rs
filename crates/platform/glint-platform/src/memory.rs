// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Gives idle memory back to Windows: once nothing has moved for a while, and
//! again as long as nothing does, the process's pages leave its working set.
//! What is used again comes back from Windows' standby list. Now and then,
//! what had come back is written to the log first (`memory_report`).

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Threading::GetCurrentProcess;

/// Nothing moved for this long: idle.
const AFTER: Duration = Duration::from_secs(3);
/// While idle, given back again this often: redrawing a clock or a reading
/// brings pages back.
const AGAIN: Duration = Duration::from_secs(10);

/// When something last moved, and when the memory was last given back since.
struct Idle {
    since: Option<Instant>,
    given: Option<Instant>,
}

impl Idle {
    fn busy(&mut self, now: Instant) {
        self.since = Some(now);
        self.given = None;
    }

    /// True `AFTER` the last movement, then every `AGAIN` of the same rest.
    fn due(&mut self, now: Instant) -> bool {
        let since = *self.since.get_or_insert(now);
        if now.duration_since(since) < AFTER
            || self.given.is_some_and(|at| now.duration_since(at) < AGAIN)
        {
            return false;
        }
        self.given = Some(now);
        true
    }
}

/// The first report after this long, then this often.
const REPORT_FIRST: Duration = Duration::from_secs(60);
const REPORT_EVERY: Duration = Duration::from_secs(600);

/// When to write the next report.
static REPORT_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// True when a report is due at a purge of memory that had come back at rest.
fn report_due(at: &mut Option<Instant>, now: Instant, again: bool) -> bool {
    let due = *at.get_or_insert(now + REPORT_FIRST);
    if !again || now < due {
        return false;
    }
    *at = Some(now + REPORT_EVERY);
    true
}

static IDLE: Mutex<Idle> = Mutex::new(Idle {
    since: None,
    given: None,
});

/// Something is moving or under the pointer.
pub fn busy() {
    IDLE.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .busy(Instant::now());
}

/// To call on a timer: empties the working set when it is due.
pub fn trim_when_idle() {
    let now = Instant::now();
    let (due, again) = {
        let mut idle = IDLE.lock().unwrap_or_else(PoisonError::into_inner);
        let again = idle.given.is_some();
        (idle.due(now), again)
    };
    let report = report_due(
        &mut REPORT_AT.lock().unwrap_or_else(PoisonError::into_inner),
        now,
        due && again,
    );
    if report {
        crate::memory_report::log();
    }
    if due {
        // SAFETY: this process's own working set; the handle is a pseudo one.
        let _ = unsafe { EmptyWorkingSet(GetCurrentProcess()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_waits_for_a_purge_at_rest() {
        let t = Instant::now();
        let mut at = None;
        assert!(!report_due(&mut at, t, true), "not at launch");
        assert!(!report_due(&mut at, t + REPORT_FIRST, false));
        assert!(report_due(&mut at, t + REPORT_FIRST, true));
        assert!(!report_due(&mut at, t + REPORT_FIRST * 2, true), "rare");
        assert!(report_due(&mut at, t + REPORT_FIRST + REPORT_EVERY, true));
    }

    #[test]
    fn memory_is_given_back_again_while_at_rest() {
        let t = Instant::now();
        let mut idle = Idle {
            since: None,
            given: None,
        };
        assert!(!idle.due(t));
        assert!(!idle.due(t + AFTER / 2));
        assert!(idle.due(t + AFTER));
        assert!(!idle.due(t + AFTER + AGAIN / 2), "not at every call");
        assert!(idle.due(t + AFTER + AGAIN));
        let moved = t + AFTER + AGAIN * 2;
        idle.busy(moved);
        assert!(!idle.due(moved + AFTER / 2));
        assert!(idle.due(moved + AFTER));
    }
}
