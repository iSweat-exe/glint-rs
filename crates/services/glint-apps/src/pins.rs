// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The apps pinned in the dock.

use crate::running::running;
use crate::{App, START};

/// First-run pins: Start and common apps that exist on this PC (`default_pins`).
pub(crate) fn default_pins() -> Vec<App> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let (local, pf, pf86, windir) = (
        env("LOCALAPPDATA"),
        env("ProgramFiles"),
        env("ProgramFiles(x86)"),
        env("WINDIR"),
    );
    let exists = |p: &str| std::path::Path::new(p).exists();
    let mut out = vec![
        App::new("Start", START.into(), vec![]),
        App::new("File Explorer", format!("{windir}\\explorer.exe"), vec![]),
    ];
    let browsers = [
        (
            "Brave",
            format!("{pf}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ),
        (
            "Brave",
            format!("{local}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ),
        (
            "Google Chrome",
            format!("{pf}\\Google\\Chrome\\Application\\chrome.exe"),
        ),
        (
            "Microsoft Edge",
            format!("{pf86}\\Microsoft\\Edge\\Application\\msedge.exe"),
        ),
    ];
    if let Some((name, p)) = browsers.into_iter().find(|(_, p)| exists(p)) {
        out.push(App::new(name, p, vec![]));
    }
    for p in [
        format!("{local}\\Programs\\Microsoft VS Code\\Code.exe"),
        format!("{pf}\\Microsoft VS Code\\Code.exe"),
    ] {
        if exists(&p) {
            out.push(App::new("Visual Studio Code", p, vec![]));
            break;
        }
    }
    if exists(&format!("{local}\\Microsoft\\WindowsApps\\wt.exe")) {
        out.push(App::new(
            "Terminal",
            "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(),
            vec!["windowsterminal.exe".into()],
        ));
    }
    out
}

/// The apps pinned in the dock, in order, with the running ones marked.
/// TODO(port): the pins the user arranged (layout model), not the first-run ones.
pub fn pinned() -> Vec<App> {
    let running = running();
    default_pins()
        .into_iter()
        .map(|mut a| {
            a.running = a.matches.iter().any(|m| running.contains_key(m));
            a
        })
        .collect()
}
