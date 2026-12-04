// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint's installer and uninstaller. One exe does both: the installer
//! carries the app as a payload (`payload.rs`); without it, the same exe is
//! the uninstaller kept in the install folder (`--uninstall`).

pub mod engine;
pub mod flow;
pub mod paths;
pub mod payload;
pub mod ui;

use std::path::PathBuf;

use flow::{Args, Display, Mode};
use payload::Payload;

/// This installer's version: the app's (the packer puts the two together).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What a silent run does, without a window: the exit code.
pub fn silent(args: &Args, payload: Option<&Payload>) -> i32 {
    let installed = engine::installed();
    let dir = args
        .dir
        .clone()
        .or_else(|| installed.as_ref().map(|i| i.dir.clone()))
        .unwrap_or_else(paths::default_dir);
    let result = match args.mode {
        Mode::Install => {
            let mut opts = engine::Options::new(dir.clone());
            opts.launch = args.launch;
            opts.startup = if args.update { None } else { Some(false) };
            engine::install(payload, VERSION, &opts, &mut |_| {})
        }
        Mode::Uninstall => {
            // Run from the install folder or from Windows' list: the folder is known.
            let dir = if args.dir.is_none() {
                running_from_install().unwrap_or_else(|| dir.clone())
            } else {
                dir.clone()
            };
            engine::uninstall(&dir, args.purge, &mut |_| {})
        }
    };
    match result {
        Ok(()) => {
            if args.mode == Mode::Install && args.launch {
                engine::launch(&dir);
            }
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// The folder of this exe, when it is the uninstaller kept there.
pub fn running_from_install() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    (exe.file_name()?.eq_ignore_ascii_case(paths::UNINSTALLER)
        && dir.join(paths::APP_EXE).is_file())
    .then_some(dir)
}

/// What to show for these arguments.
pub fn wants_window(args: &Args) -> bool {
    args.display != Display::Silent
}
