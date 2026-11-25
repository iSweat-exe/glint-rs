// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The copyright notice at the top of every code file.

use std::path::{Path, PathBuf};
use std::{fs, io};

const NOTICE: [&str; 3] = [
    "Copyright (c) 2026 Glint. All rights reserved.",
    "Glint proprietary and confidential source code. Copying, modification,",
    "distribution or use without Glint's prior written permission is prohibited.",
];

/// What is not ours, generated, or the previous app's archive.
const SKIPPED: [&str; 4] = [".git", "OLD", "target", "node_modules"];

pub fn check(root: &Path) -> Result<String, String> {
    let (total, missing) = scan(root).map_err(|e| e.to_string())?;
    if missing.is_empty() {
        return Ok(format!("headers: {total} files, all with the notice"));
    }
    let list: Vec<String> = missing.iter().map(|p| p.display().to_string()).collect();
    Err(format!(
        "headers: missing in (run `cargo xtask headers --fix`):\n{}",
        list.join("\n")
    ))
}

pub fn fix(root: &Path) -> Result<String, String> {
    let (_, missing) = scan(root).map_err(|e| e.to_string())?;
    for path in &missing {
        add(path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(format!("headers: added to {} files", missing.len()))
}

/// The line comment of a code file; `None` for other files.
fn comment(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()? {
        "rs" | "hlsl" => Some("//"),
        "toml" | "yml" | "yaml" | "ps1" => Some("#"),
        _ => None,
    }
}

fn notice(comment: &str) -> String {
    NOTICE.map(|line| format!("{comment} {line}\n")).concat()
}

fn has_notice(text: &str, comment: &str) -> bool {
    text.replace("\r\n", "\n").starts_with(&notice(comment))
}

/// How many code files there are, and those without the notice.
fn scan(root: &Path) -> io::Result<(usize, Vec<PathBuf>)> {
    let mut missing = Vec::new();
    let mut total = 0;
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                let name = path.file_name().unwrap_or_default();
                if !SKIPPED.iter().any(|s| name == *s) {
                    folders.push(path);
                }
            } else if let Some(c) = comment(&path) {
                total += 1;
                if !has_notice(&fs::read_to_string(&path)?, c) {
                    missing.push(path);
                }
            }
        }
    }
    missing.sort();
    Ok((total, missing))
}

fn add(path: &Path) -> io::Result<()> {
    let Some(c) = comment(path) else {
        return Ok(());
    };
    let text = fs::read_to_string(path)?;
    fs::write(path, with_notice(&text, c))
}

/// `text` with the notice, in place of an older one.
fn with_notice(text: &str, comment: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let older = format!("{comment} Copyright (c) ");
    let body = if text.starts_with(&older) {
        text.split_once("\n\n").map_or("", |(_, body)| body)
    } else {
        &text
    };
    format!("{}\n{body}", notice(comment))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_is_recognised() {
        let text = format!("{}\n//! Docs.\n", notice("//"));
        assert!(has_notice(&text, "//"));
        assert!(has_notice(&text.replace('\n', "\r\n"), "//"));
        assert!(!has_notice("//! Docs.\n", "//"));
    }

    #[test]
    fn an_older_notice_is_replaced() {
        let text = "// Copyright (c) 2025 Glint.
// Older.

//! Docs.
";
        assert_eq!(
            with_notice(text, "//"),
            format!(
                "{}
//! Docs.
",
                notice("//")
            )
        );
    }

    #[test]
    fn only_code_files_carry_it() {
        assert_eq!(comment(Path::new("a.rs")), Some("//"));
        assert_eq!(comment(Path::new("a.toml")), Some("#"));
        assert_eq!(comment(Path::new("a.svg")), None);
    }
}
