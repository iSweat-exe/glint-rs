// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The version of Glint (`[workspace.package]` in `Cargo.toml`, one for every
//! crate) and its release notes (`CHANGELOG.md`, one `## x.y.z` section per
//! version).

use std::fs;
use std::path::Path;
use std::process::Command;

type Version = (u64, u64, u64);

pub fn current(root: &Path) -> Result<String, String> {
    Ok(show(of_manifest(&read(root, "Cargo.toml")?)?))
}

/// Writes the next version in `Cargo.toml` and `Cargo.lock`, and opens its
/// section in `CHANGELOG.md`.
pub fn bump(root: &Path, level: &str) -> Result<String, String> {
    let manifest = read(root, "Cargo.toml")?;
    let old = of_manifest(&manifest)?;
    let new = next(old, level)?;
    let manifest = manifest.replacen(
        &format!("\nversion = \"{}\"", show(old)),
        &format!("\nversion = \"{}\"", show(new)),
        1,
    );
    let changelog = with_section(&read(root, "CHANGELOG.md")?, &show(new));
    write(root, "Cargo.toml", &manifest)?;
    write(root, "CHANGELOG.md", &changelog)?;
    let status = Command::new("cargo")
        .current_dir(root)
        .args(["update", "--workspace", "--quiet"])
        .status()
        .map_err(|e| format!("cargo update: {e}"))?;
    if !status.success() {
        return Err(format!("cargo update failed ({status})"));
    }
    Ok(format!(
        "version {} -> {}: now write its notes in CHANGELOG.md",
        show(old),
        show(new)
    ))
}

/// The version is above the one at `base`, and has notes.
pub fn check(root: &Path, base: &str) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["show", &format!("{base}:Cargo.toml")])
        .output()
        .map_err(|e| format!("git show: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let before = of_manifest(&String::from_utf8_lossy(&output.stdout))?;
    let now = of_manifest(&read(root, "Cargo.toml")?)?;
    if now <= before {
        return Err(format!(
            "version {} is not above {} ({base}): run `cargo xtask bump <patch|minor|major>`",
            show(now),
            show(before)
        ));
    }
    notes(&read(root, "CHANGELOG.md")?, &show(now))?;
    Ok(format!("version: {} -> {}", show(before), show(now)))
}

/// The notes of `version` in the changelog.
pub fn notes(changelog: &str, version: &str) -> Result<String, String> {
    let heading = format!("## {version}");
    let text = changelog
        .lines()
        .skip_while(|line| line.trim_end() != heading)
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .collect::<Vec<_>>()
        .join("\n");
    let written = text
        .lines()
        .any(|line| !line.starts_with('#') && !line.trim_matches(['-', '*', ' ']).is_empty());
    if written {
        Ok(text.trim().to_string())
    } else {
        Err(format!("CHANGELOG.md has no notes under `{heading}`"))
    }
}

/// `changelog` with an empty section for `version`, above the others.
fn with_section(changelog: &str, version: &str) -> String {
    let changelog = changelog.replace("\r\n", "\n");
    let section = format!("## {version}\n\n- \n\n");
    match changelog.find("\n## ") {
        Some(at) => format!("{}{section}{}", &changelog[..=at], &changelog[at + 1..]),
        None => format!("{}\n\n{section}", changelog.trim_end()),
    }
}

/// The first `version = "x.y.z"` line: the workspace's.
fn of_manifest(manifest: &str) -> Result<Version, String> {
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.split('"').next())
        .and_then(parse)
        .ok_or_else(|| "Cargo.toml has no `version = \"x.y.z\"`".to_string())
}

fn parse(version: &str) -> Option<Version> {
    let mut parts = version.split('.').map(|p| p.parse().ok());
    let v = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(v)
}

fn next((major, minor, patch): Version, level: &str) -> Result<Version, String> {
    match level {
        "major" => Ok((major + 1, 0, 0)),
        "minor" => Ok((major, minor + 1, 0)),
        "patch" => Ok((major, minor, patch + 1)),
        _ => Err(format!("{level}: expected patch, minor or major")),
    }
}

fn show((major, minor, patch): Version) -> String {
    format!("{major}.{minor}.{patch}")
}

fn read(root: &Path, file: &str) -> Result<String, String> {
    fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))
}

fn write(root: &Path, file: &str, text: &str) -> Result<(), String> {
    fs::write(root.join(file), text).map_err(|e| format!("{file}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!(next((1, 2, 3), "patch"), Ok((1, 2, 4)));
        assert_eq!(next((1, 2, 3), "minor"), Ok((1, 3, 0)));
        assert_eq!(next((1, 2, 3), "major"), Ok((2, 0, 0)));
        assert!(next((1, 2, 3), "big").is_err());
    }

    #[test]
    fn a_section_opens_above_the_others() {
        let log = with_section("# Changelog\n\n## 0.1.0\n\n- First\n", "0.2.0");
        assert_eq!(
            log,
            "# Changelog\n\n## 0.2.0\n\n- \n\n## 0.1.0\n\n- First\n"
        );
        assert!(notes(&log, "0.2.0").is_err());
        assert_eq!(notes(&log, "0.1.0").unwrap(), "- First");
        assert!(notes(&log, "0.3.0").is_err());
    }

    #[test]
    fn the_workspace_version_is_read() {
        let manifest = "[workspace.package]\nversion = \"0.10.2\"\n";
        assert_eq!(of_manifest(manifest), Ok((0, 10, 2)));
    }
}
