// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What `glint.exe` does when Claude Code runs it. Both answer at once and
//! never fail: Claude Code must not be held up.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Map, Value, json};

use crate::activity::after;
use crate::{glint_dir, now_ms, read_json, state_dir, write};

/// Set on the `claude` Glint runs itself (`/usage`): its hooks say nothing.
pub const PROBE: &str = "GLINT_USAGE_PROBE";
/// More than any event or status.
const MOST: u64 = 32 * 1024 * 1024;

fn input() -> Vec<u8> {
    let mut all = Vec::new();
    let _ = std::io::stdin().take(MOST).read_to_end(&mut all);
    all
}

/// A session's file name from its id: letters, digits and dashes only.
fn file_name(session: &str) -> String {
    let clean: String = session
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(64)
        .collect();
    if clean.is_empty() {
        "session".into()
    } else {
        clean
    }
}

/// `glint.exe --claude-hook`: one event, on stdin.
pub fn hook() {
    let raw = input();
    if std::env::var_os(PROBE).is_some() {
        return;
    }
    let Ok(event) = serde_json::from_slice::<Value>(&raw) else {
        return;
    };
    let Some(dir) = state_dir() else {
        return;
    };
    let session = event
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let path = dir
        .join("sessions")
        .join(format!("{}.json", file_name(session)));
    match after(read_json(&path), &event, now_ms()) {
        Some(state) => {
            let _ = write(&path, &state.to_string());
        }
        None => {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// The limits in a status line's input, as `claude-limits.json` holds them.
fn limits(status: &Value, now: u64) -> Option<Value> {
    let rate = status.get("rate_limits")?;
    let mut out = Map::new();
    for window in ["five_hour", "seven_day"] {
        if let Some(w) = rate.get(window) {
            out.insert(window.into(), w.clone());
        }
    }
    if out.is_empty() {
        return None;
    }
    out.insert("updated_at".into(), json!(now / 1000));
    Some(Value::Object(out))
}

/// The line shown when the user had none of their own.
fn line(status: &Value) -> String {
    let mut parts: Vec<String> = status
        .pointer("/model/display_name")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .into_iter()
        .collect();
    for (window, name) in [("five_hour", "5 h"), ("seven_day", "7 d")] {
        if let Some(used) = status
            .pointer(&format!("/rate_limits/{window}/used_percentage"))
            .and_then(Value::as_f64)
        {
            parts.push(format!("{name} {used:.0}%"));
        }
    }
    parts.join(" · ")
}

/// Git Bash, where Claude Code finds it: it runs the status line with it, and
/// with PowerShell when there is none.
pub(crate) fn git_bash() -> Option<PathBuf> {
    let set = std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH").map(PathBuf::from);
    let usual = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .iter()
        .filter_map(std::env::var_os)
        .flat_map(|d| {
            let d = PathBuf::from(d);
            [
                d.join("Git").join("bin").join("bash.exe"),
                d.join("Programs").join("Git").join("bin").join("bash.exe"),
            ]
        });
    set.into_iter().chain(usual).find(|p| p.is_file())
}

/// The user's own status line, run the way Claude Code would have.
fn theirs(command: &str, input: &[u8]) -> Option<Vec<u8>> {
    let mut run = match git_bash() {
        Some(bash) => {
            let mut c = Command::new(bash);
            c.args(["-c", command]);
            c
        }
        None => {
            let mut c = Command::new("powershell");
            c.args(["-NoProfile", "-Command", command]);
            c
        }
    };
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut run, 0x0800_0000);
    let mut child = run
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // Dropped after writing: the command sees the end of its input.
    let _ = child.stdin.take()?.write_all(input);
    Some(child.wait_with_output().ok()?.stdout)
}

/// `glint.exe --claude-statusline`: keeps the limits, then shows the user's
/// own status line, or a short one.
pub fn status_line() {
    let raw = input();
    let status: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    if let (Some(dir), Some(limits)) = (glint_dir(), limits(&status, now_ms())) {
        let _ = write(&dir.join("claude-limits.json"), &limits.to_string());
    }
    let own = state_dir()
        .and_then(|d| read_json(&d.join("statusline-original.json")))
        .and_then(|v| v.get("command")?.as_str().map(str::to_owned));
    let shown = own
        .and_then(|c| theirs(&c, &raw))
        .unwrap_or_else(|| line(&status).into_bytes());
    let mut out = std::io::stdout();
    let _ = out.write_all(&shown);
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_line_keeps_the_limits() {
        let status = json!({
            "model": { "display_name": "M" },
            "rate_limits": { "five_hour": { "used_percentage": 12.4, "resets_at": 9 } }
        });
        let kept = limits(&status, 5_000).unwrap();
        assert_eq!(kept["updated_at"], 5);
        assert_eq!(kept["five_hour"]["resets_at"], 9);
        assert_eq!(line(&status), "M · 5 h 12%");
        assert!(limits(&json!({}), 1).is_none());
    }

    #[test]
    fn a_session_id_is_never_a_path() {
        assert_eq!(file_name("../../a b-1"), "ab-1");
        assert_eq!(file_name("//"), "session");
    }
}
