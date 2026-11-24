//! `apps` provider: which executables currently have a top-level window, and
//! the open apps themselves (path + friendly name) so the dock can show the
//! ones that are not pinned, like the macOS Dock.

use std::time::Duration;

use serde_json::{Value, json};

use super::Provider;
use crate::apps::running_windows;

pub struct AppsProvider;

impl Provider for AppsProvider {
    fn id(&self) -> &'static str {
        "apps"
    }

    fn default_interval(&self) -> Duration {
        Duration::from_millis(1500)
    }

    fn snapshot(&self) -> Result<Value, String> {
        let wins = running_windows();
        let mut keys: Vec<String> = wins.iter().map(|w| w.key.clone()).collect();
        keys.sort_unstable();
        keys.dedup();
        let mut seen = std::collections::HashSet::new();
        let open: Vec<Value> = wins
            .into_iter()
            .filter(|w| seen.insert(w.key.clone()))
            .map(|w| json!({ "key": w.key, "path": w.exe, "name": crate::win::exe_display_name(&w.exe) }))
            .collect();
        Ok(json!({ "running": keys, "open": open }))
    }
}
