// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! `cargo xtask installer`: builds the app, the installer (`apps/glint-setup`)
//! and the packer, then appends the app to the installer:
//! `target/installer/Glint_<version>_x64-setup.exe`.
//!
//! The name is the one the updater looks for. Sign that file with minisign
//! and publish it with its signature in the release feed.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs a command, failing with its name when it does.
fn run(command: &mut Command, what: &str) -> Result<(), String> {
    let status = command.status().map_err(|e| format!("{what}: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{what} failed ({status})"))
}

pub fn build(root: &Path) -> Result<String, String> {
    let version = env!("CARGO_PKG_VERSION");
    run(
        Command::new("cargo").current_dir(root).args([
            "build",
            "--release",
            "--package",
            "glint",
            "--package",
            "glint-genie-hook",
            "--package",
            "glint-setup",
        ]),
        "cargo build --release",
    )?;
    let release = root.join("target").join("release");
    let exe = |name: &str| release.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let out: PathBuf = root
        .join("target")
        .join("installer")
        .join(format!("Glint_{version}_x64-setup.exe"));
    run(
        Command::new(exe("glint-pack"))
            .current_dir(root)
            .arg("build")
            .arg("--setup")
            .arg(exe("glint-setup"))
            .arg("--app")
            .arg(exe("glint"))
            .arg("--file")
            .arg(format!(
                "glint.ico={}",
                root.join("branding").join("glint.ico").display()
            ))
            .arg("--file")
            .arg(format!(
                "glint_genie_hook.dll={}",
                release.join("glint_genie_hook.dll").display()
            ))
            .arg("--out")
            .arg(&out),
        "glint-pack",
    )?;
    Ok(format!("installer: {}", out.display()))
}
