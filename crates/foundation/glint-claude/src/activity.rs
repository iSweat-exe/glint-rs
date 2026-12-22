// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What each Claude Code session is doing, from its hooks' events. Only the
//! event's name is kept: never a prompt, a tool's input or a path.

use std::path::Path;

use serde_json::{Value, json};

use crate::{now_ms, read_json, state_dir};

/// A session silent this long is not at work any more (a crash says nothing).
const WORKING_FOR: u64 = 10 * 60_000;
const WAITING_FOR: u64 = 30 * 60_000;
/// Its file goes after a day.
const KEPT_FOR: u64 = 24 * 60 * 60_000;

/// All the sessions together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    pub working: bool,
    /// One waits for the user (a permission, a question).
    pub waiting: bool,
    pub compacting: bool,
    /// When a turn last ended well, and badly (ms since 1970; 0: never).
    pub done: u64,
    pub failed: u64,
}

/// A session's state after `event`; `None`: it is over.
pub(crate) fn after(state: Option<Value>, event: &Value, now: u64) -> Option<Value> {
    let name = event.get("hook_event_name").and_then(Value::as_str)?;
    let mut s = state.unwrap_or_else(|| json!({ "state": "idle", "done": 0, "failed": 0 }));
    let now_is = match name {
        "SessionEnd" => return None,
        "UserPromptSubmit" | "PreToolUse" | "PostToolUse" | "PostToolUseFailure"
        | "PostCompact" => "working",
        "PermissionRequest" => "waiting",
        "Notification" => {
            let asks = matches!(
                event.get("notification_type").and_then(Value::as_str),
                Some("permission_prompt" | "elicitation_dialog" | "agent_needs_input")
            );
            if !asks {
                return Some(s);
            }
            "waiting"
        }
        "PreCompact" => "compacting",
        "Stop" => {
            s["done"] = json!(now);
            "idle"
        }
        "StopFailure" => {
            s["failed"] = json!(now);
            "idle"
        }
        "Interrupt" => "idle",
        _ => return Some(s),
    };
    s["state"] = json!(now_is);
    s["at"] = json!(now);
    Some(s)
}

/// Adds one session's state to the whole.
pub(crate) fn add(a: &mut Activity, state: &Value, now: u64) {
    let number = |k: &str| state.get(k).and_then(Value::as_u64).unwrap_or(0);
    let age = now.saturating_sub(number("at"));
    match state.get("state").and_then(Value::as_str) {
        Some("working") => a.working |= age < WORKING_FOR,
        Some("compacting") => a.compacting |= age < WORKING_FOR,
        Some("waiting") => a.waiting |= age < WAITING_FOR,
        _ => {}
    }
    a.done = a.done.max(number("done"));
    a.failed = a.failed.max(number("failed"));
}

fn read(dir: &Path, now: u64) -> Activity {
    let mut a = Activity::default();
    let Ok(files) = std::fs::read_dir(dir) else {
        return a;
    };
    for file in files.flatten() {
        let path = file.path();
        let Some(state) = read_json(&path) else {
            continue;
        };
        if now.saturating_sub(state.get("at").and_then(Value::as_u64).unwrap_or(0)) > KEPT_FOR {
            let _ = std::fs::remove_file(path);
            continue;
        }
        add(&mut a, &state, now);
    }
    a
}

/// What Claude Code is doing, as its hooks last said.
pub fn activity() -> Activity {
    state_dir().map_or_else(Activity::default, |d| read(&d.join("sessions"), now_ms()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(events: &[&str]) -> (Option<Value>, Activity) {
        let mut state = None;
        for (i, name) in events.iter().enumerate() {
            let event = json!({ "hook_event_name": name });
            state = after(state, &event, 1_000 + i as u64);
        }
        let mut a = Activity::default();
        if let Some(s) = &state {
            add(&mut a, s, 2_000);
        }
        (state, a)
    }

    #[test]
    fn a_turn_goes_from_work_to_done() {
        assert!(turn(&["UserPromptSubmit", "PreToolUse"]).1.working);
        assert!(turn(&["PreToolUse", "PermissionRequest"]).1.waiting);
        assert!(turn(&["PreCompact"]).1.compacting);
        let (_, a) = turn(&["UserPromptSubmit", "Stop"]);
        assert!(!a.working && a.done == 1_001 && a.failed == 0);
        assert!(turn(&["StopFailure"]).1.failed > 0);
        assert!(turn(&["UserPromptSubmit", "SessionEnd"]).0.is_none());
    }

    #[test]
    fn only_a_question_makes_a_notification_wait() {
        let idle = json!({ "hook_event_name": "Notification", "notification_type": "idle_prompt" });
        let asks =
            json!({ "hook_event_name": "Notification", "notification_type": "permission_prompt" });
        let state = |e| after(None, e, 1).unwrap()["state"].clone();
        assert_eq!(state(&idle), "idle");
        assert_eq!(state(&asks), "waiting");
    }

    #[test]
    fn a_session_silent_for_long_is_not_working() {
        let mut a = Activity::default();
        add(
            &mut a,
            &json!({ "state": "working", "at": 1 }),
            1 + WORKING_FOR,
        );
        assert!(!a.working);
    }
}
