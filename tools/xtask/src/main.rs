// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Development tasks: `cargo xtask <task>`.
//!
//! - `headers`: every code file starts with Glint's copyright notice;
//!   `headers --fix` adds the missing ones.
//! - `layers`: no crate depends on a layer above its own.
//! - `installer`: the release app and its installer, in `target/installer`.

#![forbid(unsafe_code)]

mod headers;
mod installer;
mod layers;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["headers"] => headers::check(&root()),
        ["headers", "--fix"] => headers::fix(&root()),
        ["layers"] => layers::check(&root()),
        ["installer"] => installer::build(&root()),
        _ => Err("usage: cargo xtask headers [--fix] | layers | installer".to_string()),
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
