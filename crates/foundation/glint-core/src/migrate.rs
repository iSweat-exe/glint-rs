// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What an earlier Glint left on this PC, taken over once. The Tauri version
//! (`app.glint.dock`) and the first versions (`dev.opendock.app`, `OpenDock`)
//! kept the screen time, the pinned clips and the wallpapers in a folder of
//! their own: the same files are used here. Their settings lived in a web
//! view's storage, which cannot be read: a new layout starts, and the
//! configuration file (Settings › General) carries one over.
//!
//! Files are copied, never moved: the old copy stays, and a marker keeps the
//! copy from running twice.

use std::path::{Path, PathBuf};

use crate::paths;

/// The folders of the earlier versions, in `%LOCALAPPDATA%`, newest first.
const OLD_FOLDERS: [&str; 3] = ["app.glint.dock", "dev.opendock.app", "OpenDock"];
/// What is taken over.
const FILES: [&str; 2] = ["screen-time.json", "clipboard-pins.bin"];
const FOLDERS: [&str; 1] = ["wallpapers"];
const MARKER: &str = ".migrated";

/// Copies a folder's files that are not in `to` yet.
fn copy_missing(from: &Path, to: &Path) -> std::io::Result<u64> {
    let mut copied = 0;
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copied += copy_missing(&entry.path(), &target)?;
        } else if kind.is_file() && !target.exists() && std::fs::copy(entry.path(), &target).is_ok()
        {
            copied += 1;
        }
    }
    Ok(copied)
}

/// Takes over `from`'s files into `to`: how many were copied.
fn take_over(from: &Path, to: &Path) -> u64 {
    let mut copied = 0;
    for name in FILES {
        let (a, b) = (from.join(name), to.join(name));
        if a.is_file() && !b.exists() {
            let _ = std::fs::create_dir_all(to);
            if std::fs::copy(&a, &b).is_ok() {
                copied += 1;
            }
        }
    }
    for name in FOLDERS {
        let a = from.join(name);
        if a.is_dir() {
            copied += copy_missing(&a, &to.join(name)).unwrap_or(0);
        }
    }
    copied
}

/// Runs once: what was done, for the log (nothing when nothing was left).
pub fn run() -> Vec<String> {
    let Some(to) = paths::local_dir() else {
        return Vec::new();
    };
    if to.join(MARKER).exists() {
        return Vec::new();
    }
    let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return Vec::new();
    };
    let mut done = Vec::new();
    for name in OLD_FOLDERS {
        let from = local.join(name);
        if from.is_dir() {
            let n = take_over(&from, &to);
            if n > 0 {
                done.push(format!("took over {n} file(s) from %LOCALAPPDATA%\\{name}"));
            }
        }
    }
    let _ = std::fs::create_dir_all(&to);
    let _ = std::fs::write(to.join(MARKER), "");
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_taken_over_but_never_replaced() {
        let base = std::env::temp_dir().join(format!("glint-migrate-{}", std::process::id()));
        let (from, to) = (base.join("old"), base.join("new"));
        std::fs::create_dir_all(from.join("wallpapers")).unwrap();
        std::fs::write(from.join("screen-time.json"), "old").unwrap();
        std::fs::write(from.join("wallpapers").join("a.jpg"), "a").unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(to.join("screen-time.json"), "new").unwrap();
        assert_eq!(take_over(&from, &to), 1);
        assert_eq!(
            std::fs::read_to_string(to.join("screen-time.json")).unwrap(),
            "new"
        );
        assert!(to.join("wallpapers").join("a.jpg").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }
}
