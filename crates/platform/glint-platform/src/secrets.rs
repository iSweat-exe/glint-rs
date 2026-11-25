// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! API keys and private links, in the Windows Credential Manager
//! (OLD/src-tauri/src/secrets.rs). The interface stores, tests and forgets a
//! secret; only services read one.

use windows::Win32::Security::Credentials::{
    CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree,
    CredReadW, CredWriteW,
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
