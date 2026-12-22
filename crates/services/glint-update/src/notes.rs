// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! "What's new": the notes of the version that was just installed, shown the
//! first time it runs until "Continue", and every version's notes, to be
//! read again in Settings.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{Info, VERSION};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WhatsNew {
    pub version: String,
    pub notes: Option<String>,
    pub shown: bool,
}

fn path() -> Option<PathBuf> {
    glint_core::paths::config_dir().map(|d| d.join("whats-new.json"))
}

/// Keeps the notes of the version about to be installed.
pub(crate) fn remember(info: &Info) {
    let Some(path) = path() else { return };
    let saved = WhatsNew {
        version: info.version.clone(),
        notes: info.notes.clone(),
        shown: false,
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(&saved) {
        let _ = std::fs::write(path, json);
    }
}

fn saved() -> Option<WhatsNew> {
    serde_json::from_str(&std::fs::read_to_string(path()?).ok()?).ok()
}

/// The notes of the version now running, if it was just installed and they
/// were not shown yet.
pub fn pending_whats_new() -> Option<WhatsNew> {
    saved().filter(|n| !n.shown && n.version == VERSION)
}

pub fn mark_whats_new_shown() {
    if let (Some(n), Some(path)) = (saved(), path())
        && let Ok(json) = serde_json::to_string(&WhatsNew { shown: true, ..n })
    {
        let _ = std::fs::write(path, json);
    }
}

/// The notes as blocks: `# ` headings, `- ` list items, paragraphs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(String),
    Item(String),
    Paragraph(String),
}

/// Lines starting with "-", "*" or "•" are a list; "#" lines are headings;
/// an indented line goes on with the one before.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if let Some(item) = l.strip_prefix(['-', '*', '•']) {
            out.push(Block::Item(item.trim().to_string()));
        } else if l.starts_with('#') {
            out.push(Block::Heading(l.trim_start_matches('#').trim().to_string()));
        } else if let Some(Block::Item(s) | Block::Paragraph(s)) = out.last_mut()
            && line.starts_with([' ', '\t'])
        {
            s.push(' ');
            s.push_str(l);
        } else {
            out.push(Block::Paragraph(l.to_string()));
        }
    }
    out
}

/// Every version's notes, the newest first: those of the changelog this Glint
/// was built with.
pub fn history() -> Vec<(&'static str, Vec<Block>)> {
    versions(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../CHANGELOG.md"
    )))
}

/// The "## <version>" sections of a changelog.
fn versions(changelog: &str) -> Vec<(&str, Vec<Block>)> {
    changelog
        .split("\n## ")
        .skip(1)
        .filter_map(|section| {
            let (version, notes) = section.split_once('\n')?;
            Some((version.trim(), blocks(notes)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrapped_line_goes_on_with_its_item() {
        assert_eq!(
            blocks("- One\n  two.\n- Three"),
            [Block::Item("One two.".into()), Block::Item("Three".into())]
        );
    }

    #[test]
    fn the_changelog_is_read_version_by_version() {
        let all = versions("# Changelog\n\nIntro.\n\n## 2.0.0\n\n- New\n\n## 1.0.0\n\n- Old\n");
        assert_eq!(
            all,
            [
                ("2.0.0", vec![Block::Item("New".into())]),
                ("1.0.0", vec![Block::Item("Old".into())]),
            ]
        );
        // This build's own version is in the one it was built with.
        assert!(history().iter().any(|(v, _)| *v == VERSION));
    }

    #[test]
    fn notes_become_blocks() {
        assert_eq!(
            blocks("## New\n- Faster\n* Smaller\n\nThanks"),
            [
                Block::Heading("New".into()),
                Block::Item("Faster".into()),
                Block::Item("Smaller".into()),
                Block::Paragraph("Thanks".into()),
            ]
        );
    }
}
