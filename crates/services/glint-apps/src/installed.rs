// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Start's apps.

use std::sync::OnceLock;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::PCWSTR;

use crate::pins::default_pins;
use crate::{App, file_key, wide};

pub(crate) static INSTALLED: OnceLock<Vec<App>> = OnceLock::new();

/// Everything in Start > All apps, by name (empty until `prepare_installed` did).
pub fn installed_apps() -> Vec<App> {
    let pins: Vec<String> = default_pins().into_iter().flat_map(|a| a.matches).collect();
    INSTALLED
        .get()
        .map(|v| {
            v.iter()
                .cloned()
                .map(|mut a| {
                    a.pinned = a.matches.iter().any(|m| pins.contains(m));
                    a
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The name Start gives to the app started by `path`, once listed.
pub(crate) fn installed_name(path: &str) -> Option<String> {
    let apps = INSTALLED.get()?;
    let exe = path.to_lowercase();
    apps.iter()
        .find(|a| a.path.eq_ignore_ascii_case(path))
        .or_else(|| {
            // An exe has the name of the only app it is the target of.
            let key = exe.ends_with(".exe").then(|| crate::file_key(&exe))?;
            let mut same = apps.iter().filter(|a| a.matches.contains(&key));
            same.next().filter(|_| same.next().is_none())
        })
        .map(|a| a.name.clone())
}

/// `System.Link.TargetParsingPath`: the target of a Start-menu shortcut.
const PKEY_LINK_TARGET: windows::Win32::Foundation::PROPERTYKEY =
    windows::Win32::Foundation::PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25),
        pid: 2,
    };

pub(crate) fn list_installed() -> Vec<App> {
    use windows::Win32::UI::Shell::IShellItem2;
    use windows::core::Interface;
    let mut out = Vec::new();
    unsafe {
        let folder = wide("shell:AppsFolder");
        let Ok(root) =
            SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(folder.as_ptr()), None)
        else {
            return out;
        };
        let Ok(items) = root.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else {
            return out;
        };
        loop {
            let mut batch: [Option<IShellItem>; 1] = [None];
            let mut fetched = 0u32;
            if items.Next(&mut batch, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = batch[0].take() else { break };
            let text = |sigdn| {
                item.GetDisplayName(sigdn).ok().map(|p| {
                    let s = p.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(p.0 as *const _));
                    s
                })
            };
            let (Some(name), Some(id)) =
                (text(SIGDN_NORMALDISPLAY), text(SIGDN_PARENTRELATIVEPARSING))
            else {
                continue;
            };
            let lname = name.to_lowercase();
            if name.is_empty()
                || id.is_empty()
                || lname.starts_with("uninstall")
                || lname.contains("désinstaller")
                || lname.ends_with(" help")
            {
                continue;
            }
            let mut matches = Vec::new();
            if let Ok(i2) = item.cast::<IShellItem2>()
                && let Ok(t) = i2.GetString(&PKEY_LINK_TARGET)
            {
                let target = t.to_string().unwrap_or_default();
                CoTaskMemFree(Some(t.0 as *const _));
                if target.to_lowercase().ends_with(".exe") {
                    matches.push(file_key(&target));
                }
            }
            if id.to_lowercase().ends_with(".exe") {
                matches.push(file_key(&id));
            }
            matches.dedup();
            let mut a = App::new(&name, format!(r"shell:AppsFolder\{id}"), matches);
            a.pinned = false;
            out.push(a);
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.path == b.path);
    out
}
