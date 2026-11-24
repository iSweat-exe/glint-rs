//! Where Glint keeps its files, and the one-time move from the "Open Dock"
//! names (before the product was called Glint).
//!
//! Old → new:
//! - `%APPDATA%\dev.opendock.app`        → `%APPDATA%\app.glint.dock`     (layout, settings, taskbar marker)
//! - `%LOCALAPPDATA%\dev.opendock.app`   → `%LOCALAPPDATA%\app.glint.dock` (WebView2 profile, icon cache)
//! - `%LOCALAPPDATA%\OpenDock`           → `%LOCALAPPDATA%\app.glint.dock` (screen time, wallpapers)
//! - Credential Manager `OpenDock/<key>` → `Glint/<key>`
//!
//! Folders are copied, never moved: if anything goes wrong the old copy is
//! still there and the next start tries again. Runs before Tauri starts, so
//! the WebView2 profile (localStorage) is in place when the window opens.

use std::path::{Path, PathBuf};

/// Must match `identifier` in tauri.conf.json (a test checks it).
pub const IDENTIFIER: &str = "app.glint.dock";
const OLD_IDENTIFIER: &str = "dev.opendock.app";
const OLD_LOCAL_FOLDER: &str = "OpenDock";
pub const CREDENTIAL_PREFIX: &str = "Glint/";
const OLD_CREDENTIAL_PREFIX: &str = "OpenDock/";

/// Written in the new folders once a migration finished.
const DONE: &str = ".migrated-from-opendock";

/// WebView2 caches: rebuilt on their own, often hundreds of MB.
const SKIP: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "ShaderCache",
    "GrShaderCache",
    "Crashpad",
];

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
}

/// `%LOCALAPPDATA%\app.glint.dock` (falls back to the temp folder).
pub fn local_dir() -> PathBuf {
    env_dir("LOCALAPPDATA")
        .unwrap_or_else(std::env::temp_dir)
        .join(IDENTIFIER)
}

/// `%APPDATA%\app.glint.dock`.
pub fn roaming_dir() -> Option<PathBuf> {
    env_dir("APPDATA").map(|d| d.join(IDENTIFIER))
}

/// Copies `from` into `to`, keeping files already in `to` (newer data wins).
pub fn copy_tree(from: &Path, to: &Path) -> std::io::Result<u64> {
    let mut copied = 0;
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let target = to.join(&name);
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if SKIP.iter().any(|s| name.eq_ignore_ascii_case(s)) {
                continue;
            }
            copied += copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() && !target.exists() {
            // Locked files (another Open Dock still running) are skipped, not fatal.
            if std::fs::copy(entry.path(), &target).is_ok() {
                copied += 1;
            }
        }
    }
    Ok(copied)
}

/// One folder pair: copies once, then leaves a marker so it never runs again.
pub fn migrate_folder(old: &Path, new: &Path) -> Option<u64> {
    if !old.is_dir() || new.join(DONE).exists() {
        return None;
    }
    match copy_tree(old, new) {
        Ok(n) => {
            let _ = std::fs::write(new.join(DONE), old.display().to_string());
            Some(n)
        }
        Err(_) => None,
    }
}

/// Called first thing in `run`, before the log exists: returns what it did,
/// for `report` to log once logging is up.
pub fn run() -> Vec<String> {
    let mut done = Vec::new();
    if let (Some(appdata), Some(new)) = (env_dir("APPDATA"), roaming_dir())
        && let Some(n) = migrate_folder(&appdata.join(OLD_IDENTIFIER), &new)
    {
        done.push(format!(
            "copied {n} file(s) from %APPDATA%\\{OLD_IDENTIFIER}"
        ));
    }
    if let Some(local) = env_dir("LOCALAPPDATA") {
        let new = local_dir();
        if let Some(n) = migrate_folder(&local.join(OLD_IDENTIFIER), &new) {
            done.push(format!(
                "copied {n} file(s) from %LOCALAPPDATA%\\{OLD_IDENTIFIER}"
            ));
        }
        // Second source into the same folder: its own marker.
        let old = local.join(OLD_LOCAL_FOLDER);
        let marker = new.join(".migrated-from-opendock-local");
        if old.is_dir() && !marker.exists() && copy_tree(&old, &new).is_ok() {
            let _ = std::fs::write(&marker, old.display().to_string());
            done.push(format!("copied %LOCALAPPDATA%\\{OLD_LOCAL_FOLDER}"));
        }
    }
    let creds = crate::secrets::migrate_prefix(OLD_CREDENTIAL_PREFIX, CREDENTIAL_PREFIX);
    if creds > 0 {
        done.push(format!("moved {creds} saved key(s) to {CREDENTIAL_PREFIX}"));
    }
    done
}

pub fn report(done: &[String]) {
    for line in done {
        log::info!("migration: {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_matches_tauri_conf() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"], IDENTIFIER);
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("glint-migrate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn copies_once_keeps_newer_files_and_skips_caches() {
        let (old, new) = (temp("old"), temp("new"));
        std::fs::create_dir_all(old.join("EBWebView/Default/Cache")).unwrap();
        std::fs::create_dir_all(old.join("EBWebView/Default/Local Storage")).unwrap();
        std::fs::write(old.join("layout.json"), "old layout").unwrap();
        std::fs::write(
            old.join("EBWebView/Default/Local Storage/leveldb.log"),
            "ls",
        )
        .unwrap();
        std::fs::write(old.join("EBWebView/Default/Cache/blob"), "big").unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join("layout.json"), "new layout").unwrap();

        assert_eq!(migrate_folder(&old, &new), Some(1));
        assert_eq!(
            std::fs::read_to_string(new.join("layout.json")).unwrap(),
            "new layout",
            "never overwrites"
        );
        assert!(
            new.join("EBWebView/Default/Local Storage/leveldb.log")
                .exists(),
            "localStorage comes along"
        );
        assert!(
            !new.join("EBWebView/Default/Cache").exists(),
            "caches are not copied"
        );
        assert!(
            old.join("layout.json").exists(),
            "the old folder is left as it was"
        );

        std::fs::write(old.join("later.json"), "x").unwrap();
        assert_eq!(migrate_folder(&old, &new), None, "runs only once");
        assert!(!new.join("later.json").exists());
        let _ = std::fs::remove_dir_all(&old);
        let _ = std::fs::remove_dir_all(&new);
    }

    #[test]
    fn nothing_to_migrate_on_a_fresh_install() {
        let (old, new) = (temp("absent"), temp("fresh"));
        assert_eq!(migrate_folder(&old, &new), None);
        assert!(!new.exists());
    }
}
