// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Pins: Windows cannot pin an item, and clears its history at restart. A
//! pin keeps the whole text, in a file encrypted for this Windows user
//! (DPAPI): another account, or a copied disk, cannot read it.

use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

/// How many, and how long each (bigger texts are not snippets).
const MAX_PINS: usize = 50;
const MAX_PIN_BYTES: usize = 256 * 1024;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub(crate) struct Pin {
    pub(crate) id: String,
    pub(crate) text: String,
    /// When it was pinned (ms since 1970).
    pub(crate) at: i64,
}

static PINS: Mutex<Option<Vec<Pin>>> = Mutex::new(None);

fn file() -> Option<PathBuf> {
    glint_core::paths::local_dir().map(|d| d.join("clipboard-pins.bin"))
}

/// Runs `f` on the pins, read from disk the first time.
pub(crate) fn with<T>(f: impl FnOnce(&mut Vec<Pin>) -> T) -> T {
    let mut pins = PINS.lock();
    f(pins.get_or_insert_with(|| file().map_or(Vec::new(), |p| load(&p))))
}

/// Changes the pins and saves them; what cannot be saved is not changed.
pub(crate) fn change(f: impl FnOnce(&mut Vec<Pin>) -> Result<(), String>) -> Result<(), String> {
    with(|p| {
        let before = p.clone();
        f(p).and_then(|()| save(&file().ok_or("no folder for the pins")?, p))
            .inspect_err(|_| *p = before)
    })
}

fn load(path: &Path) -> Vec<Pin> {
    std::fs::read(path)
        .ok()
        .and_then(|b| unprotect(&b))
        .and_then(|j| serde_json::from_slice(&j).ok())
        .unwrap_or_default()
}

fn save(path: &Path, list: &[Pin]) -> Result<(), String> {
    let json = serde_json::to_vec(list).map_err(|_| "couldn't save the pins".to_string())?;
    let sealed = protect(&json).ok_or("couldn't encrypt the pins")?;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Written then renamed: a crash must not lose every pin.
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, sealed)
        .and_then(|_| std::fs::rename(&tmp, path))
        .map_err(|_| "couldn't save the pins".to_string())
}

fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    }
}

/// Copies DPAPI's output and frees it.
unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    unsafe {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(out.pbData as _)));
        v
    }
}

/// Encrypts for the current Windows user (DPAPI).
fn protect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            windows::core::w!("Glint clipboard pins"),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .ok()?;
        Some(take(out))
    }
}

fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob(data);
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .ok()?;
        Some(take(out))
    }
}

/// Adds a pin for `text` (moved to the top if already pinned).
pub(crate) fn add(list: &mut Vec<Pin>, text: String, at: i64) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("only text can be pinned".into());
    }
    if text.len() > MAX_PIN_BYTES {
        return Err("this text is too long to pin".into());
    }
    list.retain(|p| p.text != text);
    if list.len() >= MAX_PINS {
        return Err(format!("you can pin up to {MAX_PINS} items"));
    }
    list.insert(
        0,
        Pin {
            id: format!("pin:{at:x}"),
            text,
            at,
        },
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_are_limited_and_never_doubled() {
        let mut list = Vec::new();
        for i in 0..MAX_PINS as i64 {
            add(&mut list, format!("text {i}"), i).unwrap();
        }
        assert!(add(&mut list, "one more".into(), 99).is_err());
        add(&mut list, "text 3".into(), 100).unwrap();
        assert_eq!((list.len(), list[0].text.as_str()), (MAX_PINS, "text 3"));
        assert!(add(&mut list, "  ".into(), 1).is_err());
        assert!(add(&mut Vec::new(), "x".repeat(MAX_PIN_BYTES + 1), 1).is_err());
    }

    #[test]
    fn pins_are_encrypted_on_disk() {
        let path = std::env::temp_dir().join(format!("glint-pins-{}.bin", std::process::id()));
        let mut list = Vec::new();
        add(&mut list, "un secret".into(), 5).unwrap();
        save(&path, &list).unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert!(!raw.windows(6).any(|w| w == b"secret"));
        assert_eq!(load(&path), list);
        std::fs::remove_file(&path).unwrap();
        assert!(load(&path).is_empty());
    }
}
