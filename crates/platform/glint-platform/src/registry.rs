// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The registry (the user's own part, unless said otherwise).

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_SZ, RRF_RT_REG_BINARY,
    RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey, RegDeleteKeyValueW, RegDeleteTreeW,
    RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, RegSetKeyValueW,
};
use windows::core::PWSTR;

use crate::text::{from_wide, pcwstr, wide};

pub fn string(key: &str, name: &str) -> Option<String> {
    read_string(HKEY_CURRENT_USER, key, name)
}

/// A text of the PC's part.
pub fn machine_string(key: &str, name: &str) -> Option<String> {
    read_string(HKEY_LOCAL_MACHINE, key, name)
}

fn read_string(root: HKEY, key: &str, name: &str) -> Option<String> {
    let bytes = read(root, key, name, RRF_RT_REG_SZ)?;
    let text: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    Some(from_wide(&text))
}

pub fn dword(key: &str, name: &str) -> Option<u32> {
    let b = read(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD)?;
    Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?))
}

pub fn binary(key: &str, name: &str) -> Option<Vec<u8>> {
    read(HKEY_CURRENT_USER, key, name, RRF_RT_REG_BINARY)
}

fn read(
    root: HKEY,
    key: &str,
    name: &str,
    kind: windows::Win32::System::Registry::REG_ROUTINE_FLAGS,
) -> Option<Vec<u8>> {
    let (k, n) = (wide(key), wide(name));
    let mut size = 0u32;
    unsafe {
        RegGetValueW(
            root,
            pcwstr(&k),
            pcwstr(&n),
            kind,
            None,
            None,
            Some(&mut size),
        )
        .ok()
        .ok()?;
        let mut buf = vec![0u8; size as usize];
        RegGetValueW(
            root,
            pcwstr(&k),
            pcwstr(&n),
            kind,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
        .ok()
        .ok()?;
        buf.truncate(size as usize);
        Some(buf)
    }
}

pub fn set_string(key: &str, name: &str, value: &str) -> Result<(), String> {
    let v = wide(value);
    let bytes = (v.len() * 2) as u32;
    write(key, name, REG_SZ.0, v.as_ptr() as *const _, bytes)
}

pub fn set_dword(key: &str, name: &str, value: u32) -> Result<(), String> {
    let v = &value as *const u32 as *const _;
    write(key, name, REG_DWORD.0, v, size_of::<u32>() as u32)
}

fn write(
    key: &str,
    name: &str,
    kind: u32,
    data: *const core::ffi::c_void,
    size: u32,
) -> Result<(), String> {
    let (k, n) = (wide(key), wide(name));
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            pcwstr(&k),
            pcwstr(&n),
            kind,
            Some(data),
            size,
        )
    }
    .ok()
    .map_err(|e| e.message())
}

pub fn delete(key: &str, name: &str) {
    let (k, n) = (wide(key), wide(name));
    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n)) };
}

/// A key and everything in it.
pub fn delete_key(key: &str) {
    let k = wide(key);
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k)) };
}

/// The names of the keys inside a key.
pub fn keys(key: &str) -> Vec<String> {
    let k = wide(key);
    let mut out = Vec::new();
    unsafe {
        let mut h = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, pcwstr(&k), None, KEY_READ, &mut h).is_err() {
            return out;
        }
        let mut name = [0u16; 256];
        loop {
            let mut len = name.len() as u32;
            let r = RegEnumKeyExW(
                h,
                out.len() as u32,
                Some(PWSTR(name.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            );
            if r != ERROR_SUCCESS {
                break;
            }
            out.push(from_wide(&name[..len as usize]));
        }
        let _ = RegCloseKey(h);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_back() {
        const KEY: &str = r"Software\Glint\Test";
        let name = format!("t{}", std::process::id());
        set_string(KEY, &name, "é").unwrap();
        assert_eq!(string(KEY, &name).as_deref(), Some("é"));
        set_dword(KEY, &name, 7).unwrap();
        assert_eq!(dword(KEY, &name), Some(7));
        assert_eq!(string(KEY, &name), None);
        delete(KEY, &name);
        assert_eq!(dword(KEY, &name), None);
        assert!(keys(r"Software").iter().any(|k| k == "Microsoft"));
    }
}
