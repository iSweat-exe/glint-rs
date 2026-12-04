// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! "What's new": the notes of the version that was just installed, shown
//! once, the first time it runs.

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

/// Lines starting with "-", "*" or "•" are a list; "#" lines are headings.
pub fn blocks(text: &str) -> Vec<Block> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            if let Some(item) = l.strip_prefix(['-', '*', '•']) {
                Block::Item(item.trim().to_string())
            } else if l.starts_with('#') {
                Block::Heading(l.trim_start_matches('#').trim().to_string())
            } else {
                Block::Paragraph(l.to_string())
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
