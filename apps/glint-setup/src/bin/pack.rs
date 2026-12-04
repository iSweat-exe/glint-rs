// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The release tool: zips the app and appends it to the installer.
//!
//! ```text
//! glint-pack build --setup glint-setup.exe --app glint.exe [--file name=path]... --out Glint_x64-setup.exe
//! ```
//!
//! `--app` is stored as `glint.exe`; each `--file name=path` is stored under
//! `name` (the icon, for instance).

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use glint_setup::payload::write_payload;
use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

const HELP: &str = "\
usage: glint-pack build --setup <installer> --app <glint.exe> [--file <name>=<path>]... --out <file>

Appends the app (and the files named) to the installer, as the payload it installs.
";

struct Build {
    setup: PathBuf,
    app: PathBuf,
    files: Vec<(String, PathBuf)>,
    out: PathBuf,
}

fn parse(args: &[String]) -> Result<Build, String> {
    let mut it = args.iter();
    if it.next().map(String::as_str) != Some("build") {
        return Err(HELP.to_string());
    }
    let (mut setup, mut app, mut out) = (None, None, None);
    let mut files = Vec::new();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg.as_str() {
            "--setup" => setup = Some(PathBuf::from(value("--setup")?)),
            "--app" => app = Some(PathBuf::from(value("--app")?)),
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--file" => {
                let v = value("--file")?;
                let (name, path) = v.split_once('=').ok_or("--file takes <name>=<path>")?;
                files.push((name.to_string(), PathBuf::from(path)));
            }
            other => return Err(format!("unknown option: {other}\n{HELP}")),
        }
    }
    Ok(Build {
        setup: setup.ok_or("--setup is missing")?,
        app: app.ok_or("--app is missing")?,
        files,
        out: out.ok_or("--out is missing")?,
    })
}

/// The zip of what the installer installs.
fn zip_files(zip_path: &Path, build: &Build) -> io::Result<()> {
    let mut zip = zip::ZipWriter::new(File::create(zip_path)?);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut add = |name: &str, path: &Path| -> io::Result<()> {
        zip.start_file(name, options).map_err(io::Error::other)?;
        let mut file = File::open(path)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        io::copy(&mut file, &mut zip)?;
        Ok(())
    };
    add(glint_setup::paths::APP_EXE, &build.app)?;
    for (name, path) in &build.files {
        add(name, path)?;
    }
    zip.finish().map_err(io::Error::other)?;
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let build = parse(&args)?;
    if let Some(dir) = build.out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let zip_path = build.out.with_extension("payload.zip");
    zip_files(&zip_path, &build).map_err(|e| e.to_string())?;
    write_payload(&build.setup, &zip_path, &build.out).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&zip_path);
    let size = std::fs::metadata(&build.out).map_or(0, |m| m.len());
    let mut out = io::stdout();
    let _ = writeln!(
        out,
        "{} ({:.1} MB)",
        build.out.display(),
        size as f64 / 1_048_576.0
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn a_build_needs_its_three_files() {
        assert!(parse(&args(&["build", "--setup", "a", "--app", "b"])).is_err());
        let b = parse(&args(&[
            "build",
            "--setup",
            "a",
            "--app",
            "b",
            "--file",
            "glint.ico=c.ico",
            "--out",
            "d",
        ]))
        .unwrap();
        assert_eq!(
            b.files,
            vec![("glint.ico".to_string(), PathBuf::from("c.ico"))]
        );
    }

    #[test]
    fn nonsense_is_refused() {
        assert!(parse(&args(&[])).is_err());
        assert!(parse(&args(&["build", "--what"])).is_err());
        assert!(parse(&args(&["build", "--file", "noequals"])).is_err());
    }
}
