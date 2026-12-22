// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The configuration as a `.glint` file: the
//! settings, without what belongs to this PC. Keys and private links are not
//! settings: they never go in.

use serde_json::{Value, json};

use crate::DockSettings;

const FORMAT: &str = "glint-config";
const VERSION: u64 = 1;
/// A real configuration is a few kilobytes.
pub const MAX_BYTES: u64 = 1024 * 1024;
/// Consent and such: never in the file, never from it.
const OF_THIS_PC: [&str; 3] = ["claudeLive", "claudeConsent", "onboarded"];
const MAX_PINS: usize = 300;
const MAX_SLOTS: usize = 100;

/// The file's text.
pub fn export(settings: &DockSettings) -> String {
    let mut s = serde_json::to_value(settings).unwrap_or(Value::Null);
    if let Some(o) = s.as_object_mut() {
        o.retain(|k, _| !OF_THIS_PC.contains(&k.as_str()));
    }
    let file = json!({ "format": FORMAT, "version": VERSION, "settings": s });
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

/// The settings of a file; what belongs to this PC stays as `now` has it.
pub fn import(text: &str, now: &DockSettings) -> Result<DockSettings, String> {
    const NOT_ONE: &str = "this file is not a Glint configuration";
    if text.len() as u64 > MAX_BYTES {
        return Err(NOT_ONE.into());
    }
    let file: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| NOT_ONE)?;
    if file["format"] != FORMAT {
        return Err(NOT_ONE.into());
    }
    if file["version"].as_u64().is_none_or(|v| v > VERSION) {
        return Err("this configuration comes from a newer Glint".into());
    }
    let mut new: DockSettings =
        serde_json::from_value(file["settings"].clone()).map_err(|_| NOT_ONE)?;
    new.claude_live = now.claude_live;
    new.claude_consent = now.claude_consent;
    new.claude_usage_command = now.claude_usage_command;
    new.claude_desktop_cache = now.claude_desktop_cache;
    new.onboarded = now.onboarded;
    new.sanitize();
    if let Some(p) = &mut new.pins {
        p.truncate(MAX_PINS);
    }
    if let Some(s) = &mut new.slots {
        s.truncate(MAX_SLOTS);
    }
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_exported_is_imported_but_consent_stays() {
        let there = DockSettings {
            wiggle: false,
            claude_consent: 1,
            claude_live: true,
            osu_user: "cat".into(),
            ..DockSettings::default()
        };
        let text = export(&there);
        assert!(!text.contains("claudeConsent"));
        let here = DockSettings::default();
        let got = import(&text, &here).unwrap();
        assert!(!got.wiggle && got.claude_consent == 0 && !got.claude_live);
        assert_eq!(got.osu_user, "cat");
    }

    #[test]
    fn a_file_cannot_give_consent() {
        let text = r#"{ "format": "glint-config", "version": 1,
            "settings": { "claudeLive": true, "claudeConsent": 9 } }"#;
        let got = import(text, &DockSettings::default()).unwrap();
        assert!(!got.claude_live && got.claude_consent == 0);
    }

    #[test]
    fn other_files_are_refused() {
        let now = DockSettings::default();
        for bad in ["", "{}", "[1]", r#"{"format":"glint-config","version":2}"#] {
            assert!(import(bad, &now).is_err(), "{bad}");
        }
    }
}
