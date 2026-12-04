// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The settings on disk: `%APPDATA%\Glint\settings.json`.

use std::io;
use std::path::{Path, PathBuf};

use crate::DockSettings;

const FILE: &str = "settings.json";
/// The prototype's file, read once when there is no `settings.json` yet.
const PROTOTYPE_FILE: &str = "rnd-dock.json";

/// The saved settings; the defaults when there are none, or unreadable ones.
pub fn load() -> DockSettings {
    glint_core::paths::config_dir()
        .and_then(|dir| {
            [FILE, PROTOTYPE_FILE]
                .into_iter()
                .find_map(|name| std::fs::read_to_string(dir.join(name)).ok())
        })
        .map(|json| parse(&json))
        .unwrap_or_default()
}

fn parse(json: &str) -> DockSettings {
    let mut settings = serde_json::from_str(json).unwrap_or_else(|e| {
        log::warn!("settings: unreadable, defaults used: {e}");
        DockSettings::default()
    });
    settings.sanitize();
    settings
}

/// Saves the settings. A failure is logged: the dock keeps working.
pub fn save(settings: &DockSettings) {
    let Some(path) = path() else { return };
    if let Err(e) = write(&path, settings) {
        log::error!("settings: save to {}: {e}", path.display());
    }
}

/// Keeps a copy of the settings about to be replaced.
pub fn back_up(settings: &DockSettings) {
    let Some(path) = path().map(|p| p.with_extension("backup.json")) else {
        return;
    };
    if let Err(e) = write(&path, settings) {
        log::error!("settings: back up to {}: {e}", path.display());
    }
}

/// The settings kept by `back_up`, if there are some.
pub fn backup() -> Option<DockSettings> {
    let path = path().map(|p| p.with_extension("backup.json"))?;
    let mut settings: DockSettings =
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    settings.sanitize();
    Some(settings)
}

fn path() -> Option<PathBuf> {
    glint_core::paths::config_dir().map(|d| d.join(FILE))
}

/// Writes beside the file, then replaces it: a crash or a power cut in the
/// middle leaves the previous settings whole.
fn write(path: &Path, settings: &DockSettings) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, json)?;
    std::fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_settings_give_the_defaults() {
        assert_eq!(parse("{ not json"), DockSettings::default());
    }

    #[test]
    fn missing_keys_take_their_default() {
        let s = parse(r#"{ "wiggle": false }"#);
        assert_eq!(
            s,
            DockSettings {
                wiggle: false,
                ..DockSettings::default()
            }
        );
    }

    #[test]
    fn what_is_written_is_read_back() {
        let dir = std::env::temp_dir().join(format!("glint-settings-{}", std::process::id()));
        let path = dir.join(FILE);
        let settings = DockSettings {
            claude_consent: 1,
            ..DockSettings::default()
        };
        write(&path, &settings).unwrap();
        write(&path, &settings).unwrap(); // over an existing file
        assert_eq!(parse(&std::fs::read_to_string(&path).unwrap()), settings);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
