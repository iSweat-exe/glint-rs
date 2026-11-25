// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The notification-area icons of running apps (OLD/src-tauri/src/tray.rs).
//!
//! Windows 11 records every icon under `NotifyIconSettings`: its exe, its
//! tooltip, a PNG of it. Those whose exe runs are kept. A left click brings
//! the app's window to the front, or starts its exe again, which makes
//! single-instance apps show their window; a right click opens the app's own
//! menu (`tray_spy`).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::{process, registry};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::GUID;

pub use crate::tray_spy::{menu, start};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Its tooltip, else its exe's name.
    pub name: String,
    pub path: String,
    /// A PNG of the icon, when Windows has one.
    pub icon: Option<Arc<Vec<u8>>>,
}

static FEED: Feed<Vec<Item>> = Feed::new("tray", Duration::from_secs(5), || Ok(read()));

pub fn items() -> Option<Arc<Vec<Item>>> {
    FEED.get()
}

const KEY: &str = r"Control Panel\NotifyIconSettings";

fn read() -> Vec<Item> {
    let running: HashSet<String> = process::all()
        .into_iter()
        .filter_map(|p| process::exe(p.pid))
        .map(|p| p.to_lowercase())
        .collect();
    let own = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let before = FEED.peek();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in registry::keys(KEY) {
        let key = format!("{KEY}\\{id}");
        let Some(path) = registry::string(&key, "ExecutablePath").map(|p| expand(&p)) else {
            continue;
        };
        let lower = path.to_lowercase();
        if !running.contains(&lower) || lower == own || !seen.insert(lower) {
            continue;
        }
        let tooltip = registry::string(&key, "InitialTooltip")
            .map(|t| t.lines().next().unwrap_or("").trim().to_string())
            .filter(|t| !t.is_empty());
        let icon = registry::binary(&key, "IconSnapshot")
            .filter(|b| b.starts_with(b"\x89PNG"))
            .map(Arc::new);
        // The same picture keeps its place in memory (and its decoded copy).
        let known = before.as_ref().and_then(|b| {
            let item = b.iter().find(|i| i.path == path)?;
            item.icon.clone().filter(|i| Some(i) == icon.as_ref())
        });
        out.push(Item {
            name: tooltip.unwrap_or_else(|| process::display_name(&path)),
            icon: known.or(icon),
            path,
        });
    }
    out.sort_by_key(|i| i.name.to_lowercase());
    out
}

/// `{6D809377-...}\App\app.exe` -> `C:\Program Files\App\app.exe`.
fn expand(path: &str) -> String {
    let known = || {
        let (id, rest) = path.strip_prefix('{')?.split_once('}')?;
        let guid = GUID::try_from(id).ok()?;
        unsafe {
            let folder = SHGetKnownFolderPath(&guid, KF_FLAG_DEFAULT, None).ok()?;
            let base = folder.to_string().ok();
            CoTaskMemFree(Some(folder.0 as *const _));
            Some(format!("{}{rest}", base?))
        }
    };
    known().unwrap_or_else(|| path.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_folders_are_expanded() {
        let program_files = std::env::var("ProgramFiles").unwrap();
        assert_eq!(
            expand(r"{6D809377-6AF0-444B-8957-A3773F02200E}\App\app.exe"),
            format!(r"{program_files}\App\app.exe")
        );
        assert_eq!(expand(r"C:\App\app.exe"), r"C:\App\app.exe");
        assert_eq!(expand("{nope}x"), "{nope}x");
    }

    /// Reads this PC: `cargo test -p glint-desktop -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        for i in read() {
            println!("{} {} {:?}", i.name, i.path, i.icon.map(|i| i.len()));
        }
    }
}
