// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! API keys and private links, in the Windows Credential Manager
//! (OLD/src-tauri/src/secrets.rs). The interface stores, tests and forgets a
//! secret; only services read one.

use windows::Win32::Security::Credentials::{
    CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW,
    CredEnumerateW, CredFree, CredReadW, CredWriteW,
};
use windows::core::PWSTR;

use crate::text::{pcwstr, wide};

const PREFIX: &str = "Glint/";

/// The name of a secret, if it is one (letters, digits, `-_.:`).
fn target(key: &str) -> Option<Vec<u16>> {
    let ok = !key.is_empty()
        && key.len() <= 128
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    ok.then(|| wide(&format!("{PREFIX}{key}")))
}

pub fn get(key: &str) -> Option<String> {
    let t = target(key)?;
    unsafe {
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        CredReadW(pcwstr(&t), CRED_TYPE_GENERIC, None, &mut p).ok()?;
        let c = &*p;
        let bytes = if c.CredentialBlob.is_null() {
            Vec::new()
        } else {
            std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec()
        };
        CredFree(p as _);
        String::from_utf8(bytes).ok()
    }
}

/// `get`, without spaces around; none when it is empty.
pub fn get_filled(key: &str) -> Option<String> {
    let v = get(key)?.trim().to_string();
    (!v.is_empty()).then_some(v)
}

pub fn has(key: &str) -> bool {
    get_filled(key).is_some()
}

pub fn set(key: &str, value: &str) -> Result<(), String> {
    let mut t = target(key).ok_or("invalid secret name")?;
    let mut blob = value.as_bytes().to_vec();
    let cred = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(t.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    let written = unsafe { CredWriteW(&cred, 0) }.map_err(|e| e.message());
    blob.fill(0);
    written
}

/// Forgets a secret (nothing to do when there is none).
pub fn delete(key: &str) {
    if let Some(t) = target(key) {
        let _ = unsafe { CredDeleteW(pcwstr(&t), CRED_TYPE_GENERIC, None) };
    }
}

/// Moves every secret saved as `<old><key>` (the names of the first
/// versions, "OpenDock/") to `Glint/<key>`. A key already saved under the
/// new name is kept and the old one dropped. Returns how many moved.
pub fn migrate_prefix(old: &str) -> usize {
    let mut found: Vec<(String, Vec<u8>)> = Vec::new();
    let filter = wide(&format!("{old}*"));
    unsafe {
        let mut count = 0u32;
        let mut list: *mut *mut CREDENTIALW = std::ptr::null_mut();
        if CredEnumerateW(pcwstr(&filter), None, &mut count, &mut list).is_err() {
            return 0;
        }
        for i in 0..count as usize {
            let c = &**list.add(i);
            if c.Type != CRED_TYPE_GENERIC || c.CredentialBlob.is_null() {
                continue;
            }
            let name = c.TargetName.to_string().unwrap_or_default();
            if let Some(key) = name.strip_prefix(old) {
                let blob =
                    std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize)
                        .to_vec();
                found.push((key.to_string(), blob));
            }
        }
        CredFree(list as _);
    }
    let mut moved = 0;
    for (key, blob) in found {
        if target(&key).is_none() {
            continue;
        }
        let kept = get(&key).is_some()
            || String::from_utf8(blob).is_ok_and(|value| set(&key, &value).is_ok());
        if kept {
            let t = wide(&format!("{old}{key}"));
            let _ = unsafe { CredDeleteW(pcwstr(&t), CRED_TYPE_GENERIC, None) };
            moved += 1;
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_stored_is_read_and_forgotten() {
        let key = format!("test.{}", std::process::id());
        assert!(!has(&key));
        set(&key, " a secret ").unwrap();
        assert_eq!(get_filled(&key).as_deref(), Some("a secret"));
        delete(&key);
        assert!(!has(&key));
        assert!(set("not a name", "x").is_err());
    }
}
