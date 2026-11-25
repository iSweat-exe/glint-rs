// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The clipboard history: Windows' own (the Win+V list), and Glint's pins
//! (OLD/src-tauri/src/providers/clipboard.rs).
//!
//! Clipboard text often holds passwords: nothing here goes online or to the
//! log, and no error says what the clipboard holds.

#![cfg(windows)]

mod history;
mod pins;
mod sta;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::{process, time};
use parking_lot::Mutex;
use windows::ApplicationModel::DataTransfer::{
    Clipboard, DataPackage, SetHistoryItemAsContentStatus as SetStatus, StandardDataFormats,
};
use windows::core::HSTRING;

use history::{Item, done, text_hash};
use pins::Pin;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Html,
    Image,
    Files,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    /// Its first words, its files' names.
    pub text: String,
    /// A picture's, as a PNG.
    pub thumb: Option<Arc<Vec<u8>>>,
    /// When it was copied, or pinned (ms since 1970).
    pub at: i64,
    pub pinned: bool,
}

impl Entry {
    /// Pins keep plain text only.
    pub fn can_pin(&self) -> bool {
        self.kind == Kind::Text
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    /// Turned off in Windows' settings.
    Disabled,
    /// Windows does not let Glint read it now.
    Unavailable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct History {
    pub status: Status,
    /// The pins, then the history, newest first.
    pub entries: Vec<Entry>,
}

/// A slow safety net: the changes come as Windows' events.
pub(crate) static FEED: Feed<History> = Feed::new("clipboard", Duration::from_secs(15), || {
    let (status, items) = sta::run(|| {
        if !Clipboard::IsHistoryEnabled().unwrap_or(false) {
            history::forget();
            return (Status::Disabled, Vec::new());
        }
        match history::read() {
            Ok(Some(items)) => (Status::Ok, items),
            _ => (Status::Unavailable, Vec::new()),
        }
    })
    .unwrap_or((Status::Unavailable, Vec::new()));
    let entries = pins::with(|p| merge(p, &items));
    Ok(History { status, entries })
});

pub fn history() -> Option<Arc<History>> {
    FEED.get()
}

/// Why the last action failed, until the next one.
static ERROR: Mutex<Option<String>> = Mutex::new(None);

pub fn error() -> Option<String> {
    ERROR.lock().clone()
}

/// Pins first; an item whose text is pinned is shown once, as the pin.
fn merge(pins: &[Pin], items: &[(String, Item)]) -> Vec<Entry> {
    let pinned: HashSet<u64> = pins.iter().map(|p| text_hash(&p.text)).collect();
    let pins = pins.iter().map(|p| Entry {
        id: p.id.clone(),
        kind: Kind::Text,
        text: history::preview(&p.text),
        thumb: None,
        at: p.at,
        pinned: true,
    });
    let items = items
        .iter()
        .filter(|(_, e)| !e.hash.is_some_and(|h| pinned.contains(&h)))
        .map(|(id, e)| Entry {
            id: id.clone(),
            kind: e.kind,
            text: e.preview.clone(),
            thumb: e.thumb.clone(),
            at: e.at,
            pinned: false,
        });
    pins.chain(items).collect()
}

/// Runs `f` on the clipboard's thread, in the background.
fn act(f: impl FnOnce() -> Result<(), String> + Send + 'static) {
    std::thread::spawn(move || {
        let result = sta::run(f).unwrap_or_else(|| Err("the clipboard didn't answer".into()));
        *ERROR.lock() = result.err();
        FEED.refresh();
        glint_core::feed::changed();
    });
}

const GONE: &str = "this item is no longer in the history";

/// Puts an entry back on the clipboard: a pin's text, or an item as it was
/// (with its formatting, its picture, its files).
pub fn use_entry(id: &str) {
    let id = id.to_string();
    act(move || {
        if id.starts_with("pin:") {
            let text = pins::with(|p| p.iter().find(|x| x.id == id).map(|x| x.text.clone()))
                .ok_or("this pin no longer exists")?;
            return set_text(&text).map_err(|_| "couldn't copy to the clipboard".into());
        }
        let item = history::find(&id)
            .map_err(|_| "couldn't read the clipboard history")?
            .ok_or(GONE)?;
        match Clipboard::SetHistoryItemAsContent(&item) {
            Ok(SetStatus::Success) => Ok(()),
            Ok(SetStatus::ItemDeleted) => Err(GONE.into()),
            _ => Err("Windows refused to copy this item".into()),
        }
    });
}

fn set_text(text: &str) -> history::R<()> {
    let package = DataPackage::new()?;
    package.SetText(&HSTRING::from(text))?;
    Clipboard::SetContent(&package)?;
    // It stays there after Glint quits.
    Clipboard::Flush()
}

/// Pins an item (its whole text), or removes a pin.
pub fn pin(id: &str, pinned: bool) {
    let id = id.to_string();
    act(move || {
        if !pinned {
            return pins::change(|p| {
                p.retain(|x| x.id != id);
                Ok(())
            });
        }
        let item = history::find(&id)
            .map_err(|_| "couldn't read the clipboard history")?
            .ok_or(GONE)?;
        let view = item.Content().map_err(|_| "couldn't read this item")?;
        let has_text = StandardDataFormats::Text()
            .and_then(|f| view.Contains(&f))
            .unwrap_or(false);
        if !has_text {
            return Err("only text can be pinned".into());
        }
        let text = done(view.GetTextAsync())
            .map_err(|_| "couldn't read this item")?
            .to_string();
        pins::change(|p| pins::add(p, text, time::unix_ms()))
    });
}

/// Removes an item from Windows' history, or a pin with the copies of its
/// text still in the history.
pub fn delete(id: &str) {
    // Hidden at once.
    FEED.update(|h| h.entries.retain(|e| e.id != id));
    let id = id.to_string();
    act(move || {
        let items = history::items().ok().flatten().unwrap_or_default();
        if id.starts_with("pin:") {
            let mut gone = None;
            pins::change(|p| {
                gone = p.iter().find(|x| x.id == id).map(|x| text_hash(&x.text));
                p.retain(|x| x.id != id);
                Ok(())
            })?;
            let known = history::known();
            for item in &items {
                let hash = item.Id().ok().and_then(|i| known.get(&i.to_string())?.hash);
                if hash.is_some() && hash == gone {
                    let _ = Clipboard::DeleteItemFromHistory(item);
                }
            }
            return Ok(());
        }
        let item = items
            .into_iter()
            .find(|i| history::has_id(i, &id))
            .ok_or(GONE)?;
        match Clipboard::DeleteItemFromHistory(&item) {
            Ok(true) => Ok(()),
            _ => Err("Windows refused to remove this item".into()),
        }
    });
}

/// Windows' page that turns the history on.
pub fn open_settings() {
    process::open("ms-settings:clipboard");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_text_is_shown_once_on_top() {
        let pins = [Pin {
            id: "pin:1".into(),
            text: "hello".into(),
            at: 5,
        }];
        let item = |text: &str| Item {
            kind: Kind::Text,
            preview: text.into(),
            hash: Some(text_hash(text)),
            thumb: None,
            at: 1,
        };
        let items = [
            ("a".to_string(), item("hello")),
            ("b".into(), item("other")),
        ];
        let ids: Vec<_> = merge(&pins, &items)
            .into_iter()
            .map(|e| (e.id, e.pinned))
            .collect();
        assert_eq!(ids, [("pin:1".into(), true), ("b".into(), false)]);
    }

    /// Counts this PC's history, without showing it:
    /// `cargo test -p glint-clipboard -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        let start = std::time::Instant::now();
        while FEED.get().is_none() && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let h = FEED.get().unwrap();
        println!("{:?}", h.status);
        for e in &h.entries {
            println!(
                "{:?} {} chars, thumb {:?}",
                e.kind,
                e.text.chars().count(),
                e.thumb.as_ref().map(|t| t.len())
            );
        }
    }
}
