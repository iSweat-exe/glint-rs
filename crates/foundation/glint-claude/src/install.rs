// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint's entries in Claude Code's `settings.json`: everything else in it
//! stays as it was, the first change keeps a copy, and the user's own status
//! line goes on being shown.

use std::path::Path;

use serde_json::{Map, Value, json};

use crate::run::git_bash;
use crate::{claude_dir, read_json, state_dir, write};

const HOOK: &str = "--claude-hook";
const LINE: &str = "--claude-statusline";
/// The events Glint follows.
const EVENTS: [&str; 11] = [
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "Notification",
    "PreCompact",
    "PostCompact",
    "Stop",
    "StopFailure",
    "SessionEnd",
];

fn our_hook(h: &Value) -> bool {
    h.get("args")
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|x| x == HOOK))
}

fn our_line(s: &Value) -> bool {
    s.get("command")
        .and_then(Value::as_str)
        .is_some_and(|c| c.contains(LINE))
}

/// Takes our hooks out, and the groups and events left empty by that.
fn without_hooks(settings: &mut Map<String, Value>) {
    let Some(events) = settings.get_mut("hooks").and_then(Value::as_object_mut) else {
        return;
    };
    let mut emptied = Vec::new();
    for (event, groups) in events.iter_mut() {
        let Some(groups) = groups.as_array_mut() else {
            continue;
        };
        let mut ours = false;
        groups.retain_mut(|g| {
            let Some(hooks) = g.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = hooks.len();
            hooks.retain(|h| !our_hook(h));
            let took = hooks.len() < before;
            ours |= took;
            !(took && hooks.is_empty())
        });
        if ours && groups.is_empty() {
            emptied.push(event.clone());
        }
    }
    for event in emptied {
        events.retain(|name, _| *name != event);
    }
    if events.is_empty() {
        settings.retain(|k, _| k != "hooks");
    }
}

/// `settings` with our hooks and status line, and the status line that was the
/// user's own, to be kept.
pub(crate) fn with_ours(
    mut settings: Map<String, Value>,
    exe: &str,
    line_command: &str,
) -> Result<(Map<String, Value>, Option<Value>), String> {
    without_hooks(&mut settings);
    let hooks = settings.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks
        .as_object_mut()
        .ok_or("\"hooks\" is not an object in settings.json")?;
    for event in EVENTS {
        let groups = hooks.entry(event).or_insert_with(|| json!([]));
        let groups = groups
            .as_array_mut()
            .ok_or_else(|| format!("hooks.{event} is not a list in settings.json"))?;
        // Without a shell, and in the background: Claude Code does not wait.
        groups.push(json!({ "hooks": [
            { "type": "command", "command": exe, "args": [HOOK], "async": true }
        ] }));
    }
    let before = settings.get("statusLine").filter(|s| !our_line(s)).cloned();
    let mut line = settings
        .get("statusLine")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    line.insert("type".into(), json!("command"));
    line.insert("command".into(), json!(line_command));
    settings.insert("statusLine".into(), Value::Object(line));
    Ok((settings, before))
}

/// `settings` as they were: ours out, the user's status line back.
pub(crate) fn without_ours(
    mut settings: Map<String, Value>,
    own_line: Option<Value>,
) -> Map<String, Value> {
    without_hooks(&mut settings);
    if settings.get("statusLine").is_some_and(our_line) {
        match own_line {
            Some(line) => {
                settings.insert("statusLine".into(), line);
            }
            None => settings.retain(|k, _| k != "statusLine"),
        }
    }
    settings
}

/// The settings on disk; an unreadable file is left alone.
fn load(path: &Path) -> Result<Map<String, Value>, String> {
    if !path.exists() {
        return Ok(Map::new());
    }
    match read_json(path) {
        Some(Value::Object(map)) => Ok(map),
        _ => Err("Claude Code's settings.json is not readable: nothing changed".into()),
    }
}

fn save(path: &Path, settings: Map<String, Value>) -> Result<(), String> {
    let backup = path.with_extension("json.glint-backup");
    if path.exists() && !backup.exists() {
        std::fs::copy(path, backup).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&Value::Object(settings)).map_err(|e| e.to_string())?;
    write(path, &(text + "\n")).map_err(|e| e.to_string())
}

/// The status line's command for the shell Claude Code will run it with.
fn line_command(exe: &str, bash: bool) -> String {
    if bash {
        format!("\"{exe}\" {LINE}")
    } else {
        // PowerShell waits for a windowless program only when piped.
        format!("$input | & \"{exe}\" {LINE} | Write-Output")
    }
}

/// Puts Glint in Claude Code's settings; `exe` is glint.exe. May be repeated.
pub fn install(exe: &Path) -> Result<(), String> {
    let claude = claude_dir().ok_or("no home folder")?;
    if !claude.is_dir() {
        return Err("Claude Code is not installed for this user".into());
    }
    let path = claude.join("settings.json");
    // Forward slashes: Git Bash reads backslashes as escapes.
    let exe = exe.display().to_string().replace('\\', "/");
    let command = line_command(&exe, git_bash().is_some());
    let (settings, own_line) = with_ours(load(&path)?, &exe, &command)?;
    if let (Some(dir), Some(line)) = (state_dir(), own_line) {
        write(&dir.join("statusline-original.json"), &line.to_string())
            .map_err(|e| e.to_string())?;
    }
    save(&path, settings)
}

/// Takes Glint out of Claude Code's settings.
pub fn uninstall() -> Result<(), String> {
    let path = claude_dir().ok_or("no home folder")?.join("settings.json");
    if !path.exists() {
        return Ok(());
    }
    let kept = state_dir().map(|d| d.join("statusline-original.json"));
    let own_line = kept.as_deref().and_then(read_json);
    save(&path, without_ours(load(&path)?, own_line))?;
    if let Some(kept) = kept {
        let _ = std::fs::remove_file(kept);
    }
    Ok(())
}

/// Glint's status line is the one Claude Code runs.
pub fn installed() -> bool {
    claude_dir()
        .and_then(|d| read_json(&d.join("settings.json")))
        .is_some_and(|s| s.get("statusLine").is_some_and(our_line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn installing_and_removing_gives_the_settings_back() {
        let before = object(json!({
            "model": "m",
            "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "theirs" }] }] },
            "statusLine": { "type": "command", "command": "my-line", "padding": 2 }
        }));
        let (with, own) = with_ours(
            before.clone(),
            "C:/g.exe",
            "\"C:/g.exe\" --claude-statusline",
        )
        .unwrap();
        assert_eq!(own, before.get("statusLine").cloned());
        assert_eq!(with["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert_eq!(with["statusLine"]["padding"], 2);
        // Twice is once, and the kept line is not ours.
        let (again, own_again) =
            with_ours(with.clone(), "C:/g.exe", "\"C:/g.exe\" --claude-statusline").unwrap();
        assert_eq!(again, with);
        assert!(own_again.is_none());
        assert_eq!(without_ours(again, own), before);
    }

    #[test]
    fn empty_settings_stay_empty() {
        let (with, own) = with_ours(Map::new(), "g", "g --claude-statusline").unwrap();
        assert!(without_ours(with, own).is_empty());
    }

    #[test]
    fn powershell_waits_for_the_line() {
        assert!(line_command("C:/a b/g.exe", false).ends_with("| Write-Output"));
        assert_eq!(line_command("g", true), "\"g\" --claude-statusline");
    }
}
