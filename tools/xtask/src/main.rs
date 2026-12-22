// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Development tasks: `cargo xtask <task>`.
//!
//! - `layers`: no crate depends on a layer above its own.
//! - `installer`: the release app and its installer, in `target/installer`.
//! - `version`: the version of the workspace.
//! - `bump <patch|minor|major>`: the next version, and its section in
//!   `CHANGELOG.md`.
//! - `version-check <ref>`: the version is above the one of `ref` (a branch or
//!   a commit) and has its release notes. The CI of pull requests runs it.
//! - `keygen`: a new signing key for the releases.
//! - `sign`: the installer's signature, with the key in `GLINT_SIGNING_KEY`.
//! - `feed <date>`: checks the installer's signature and writes the release
//!   feed (`latest.json`) and the notes next to it.

#![forbid(unsafe_code)]

mod feed;
mod installer;
mod keys;
mod layers;
mod version;

// The tests of the signature check, shared with the app, look for it here.
#[cfg(test)]
use feed::PUBLIC_KEY;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["layers"] => layers::check(&root()),
        ["installer"] => installer::build(&root()),
        ["version"] => version::current(&root()),
        ["bump", level] => version::bump(&root(), level),
        ["version-check", base] => version::check(&root(), base),
        ["keygen"] => keys::generate(&root()),
        ["sign"] => keys::sign(&root()),
        ["feed", date] => feed::write(&root(), date),
        _ => Err(
            "usage: cargo xtask layers | installer | version | bump <patch|minor|major> \
             | version-check <ref> | keygen | sign | feed <date>"
                .to_string(),
        ),
    };
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The repository (tools/xtask is two folders down).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}
