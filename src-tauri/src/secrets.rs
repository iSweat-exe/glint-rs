//! Secrets for future network widgets (Stripe, GitHub, ...), kept in the
//! Windows Credential Manager. The UI can store, test and delete a secret but
//! never read it back: only Rust providers call `get`.

use windows::core::PWSTR;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

use crate::win;

fn target(key: &str) -> Vec<u16> {
    win::wide(&format!("OpenDock/{key}"))
}

fn valid(key: &str) -> Result<(), String> {
    let ok = !key.is_empty() && key.len() <= 128 && key.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    if ok { Ok(()) } else { Err("invalid secret key".into()) }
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
        let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec();
        CredFree(p as _);
        String::from_utf8(bytes).ok()
    }
}

#[tauri::command]
pub fn secret_set(key: String, value: String) -> Result<(), String> {
    valid(&key)?;
    let mut t = target(&key);
    let mut blob = value.into_bytes();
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
