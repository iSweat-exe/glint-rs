// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! `glint-pack`, the release tool: zips the app and appends it to the
//! installer (the format is in `payload.rs`). `cargo xtask installer` runs it:
//!
//! ```text
//! glint-pack build --setup <installer> --app <app> [--file <name>=<path>]... --out <file>
//! ```

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use glint_setup::paths::APP_EXE;
use glint_setup::payload::write_payload;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const USAGE: &str = "usage: glint-pack build --setup <installer> --app <app> \
                     [--file <name>=<path>]... --out <file>";

struct Build {
    setup: PathBuf,
    out: PathBuf,
    /// Name in the install folder, and the file it comes from.
    files: Vec<(String, PathBuf)>,
}

fn parse(args: &[String]) -> Result<Build, String> {
    let mut args = args.iter();
    if args.next().map(String::as_str) != Some("build") {
        return Err(USAGE.to_string());
    }
    let (mut setup, mut app, mut out, mut extra) = (None, None, None, Vec::new());
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--setup" => setup = Some(PathBuf::from(value)),
            "--app" => app = Some(PathBuf::from(value)),
            "--out" => out = Some(PathBuf::from(value)),
            "--file" => {
                let (name, path) = value.split_once('=').ok_or(USAGE)?;
                extra.push((name.to_string(), PathBuf::from(path)));
            }
            _ => return Err(USAGE.to_string()),
        }
    }
    let mut files = vec![(APP_EXE.to_string(), app.ok_or(USAGE)?)];
    files.append(&mut extra);
    Ok(Build {
        setup: setup.ok_or(USAGE)?,
        out: out.ok_or(USAGE)?,
        files,
    })
}

fn zip_to(path: &Path, files: &[(String, PathBuf)]) -> Result<(), String> {
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(File::create(path).map_err(|e| e.to_string())?);
    for (name, source) in files {
        let mut file = File::open(source).map_err(|e| format!("{}: {e}", source.display()))?;
        zip.start_file(name.as_str(), options)
            .map_err(|e| e.to_string())?;
        io::copy(&mut file, &mut zip).map_err(|e| format!("{name}: {e}"))?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn build(b: &Build) -> Result<(), String> {
    if let Some(dir) = b.out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let zip = b.out.with_extension("zip");
    zip_to(&zip, &b.files)?;
    let written =
        write_payload(&b.setup, &zip, &b.out).map_err(|e| format!("{}: {e}", b.out.display()));
    let _ = fs::remove_file(&zip);
    written
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args).and_then(|b| build(&b)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
