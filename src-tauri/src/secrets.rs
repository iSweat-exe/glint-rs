//! Secrets for future network widgets (Stripe, GitHub, ...), kept in the
//! Windows Credential Manager. The UI can store, test and delete a secret but
//! never read it back: only Rust providers call `get`.

use windows::Win32::Security::Credentials::{
    CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW,
    CredEnumerateW, CredFree, CredReadW, CredWriteW,
};
use windows::core::PWSTR;

use crate::win;

fn target(key: &str) -> Vec<u16> {
    win::wide(&format!("{}{key}", crate::migrate::CREDENTIAL_PREFIX))
}

fn valid(key: &str) -> Result<(), String> {
    let ok = !key.is_empty()
        && key.len() <= 128
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    if ok {
        Ok(())
    } else {
        Err("invalid secret key".into())
    }
}

/// Rust-only accessor for providers.
#[allow(dead_code)]
pub fn get(key: &str) -> Option<String> {
    valid(key).ok()?;
    let t = target(key);
    unsafe {
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        CredReadW(win::pcwstr(&t), CRED_TYPE_GENERIC, None, &mut p).ok()?;
        let c = &*p;
        let bytes =
            std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec();
        CredFree(p as _);
        String::from_utf8(bytes).ok()
    }
}

#[tauri::command]
pub fn secret_set(key: String, value: String) -> Result<(), String> {
    valid(&key)?;
    write(&key, value.into_bytes())
}

fn write(key: &str, mut blob: Vec<u8>) -> Result<(), String> {
    let mut t = target(key);
    let cred = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(t.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    let r = unsafe { CredWriteW(&cred, 0) }.map_err(|e| e.to_string());
    blob.fill(0);
    r
}

#[tauri::command]
pub fn secret_has(key: String) -> bool {
    get(&key).is_some()
}

#[tauri::command]
pub fn secret_delete(key: String) -> Result<(), String> {
    valid(&key)?;
    let t = target(&key);
    unsafe { CredDeleteW(win::pcwstr(&t), CRED_TYPE_GENERIC, None) }.map_err(|e| e.to_string())
}

/// Renames every generic credential `old<key>` to `new<key>` (the Open Dock →
/// Glint move). Returns how many moved; a key already saved under the new
/// name is kept and the old one dropped.
pub fn migrate_prefix(old: &str, new: &str) -> usize {
    debug_assert_eq!(new, crate::migrate::CREDENTIAL_PREFIX);
    let filter = win::wide(&format!("{old}*"));
    let mut found: Vec<(String, Vec<u8>)> = Vec::new();
    unsafe {
        let mut count = 0u32;
        let mut list: *mut *mut CREDENTIALW = std::ptr::null_mut();
        if CredEnumerateW(win::pcwstr(&filter), None, &mut count, &mut list).is_err() {
            return 0;
        }
        for i in 0..count as usize {
            let c = &**list.add(i);
            if c.Type != CRED_TYPE_GENERIC {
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
        if valid(&key).is_err() {
            continue;
        }
        if get(&key).is_some() || write(&key, blob).is_ok() {
            let t = win::wide(&format!("{old}{key}"));
            let _ = unsafe { CredDeleteW(win::pcwstr(&t), CRED_TYPE_GENERIC, None) };
            moved += 1;
        }
    }
    moved
}
