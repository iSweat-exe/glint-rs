// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Start's apps. They are listed again now and then: apps come and go, and the
//! shell may not know them all yet after a login.

use std::sync::{Arc, Mutex, PoisonError};

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::PCWSTR;

use crate::{App, file_key, wide};

static INSTALLED: Mutex<Option<Arc<Vec<App>>>> = Mutex::new(None);

/// Everything in Start > All apps, by name (empty until listed).
pub fn installed_apps() -> Arc<Vec<App>> {
    let all = INSTALLED.lock().unwrap_or_else(PoisonError::into_inner);
    all.clone().unwrap_or_default()
}

/// They were listed at least once.
pub fn installed_listed() -> bool {
    let all = INSTALLED.lock().unwrap_or_else(PoisonError::into_inner);
    all.is_some()
}

/// Lists them again (on the shell's thread). Whether they changed. A list that
/// comes back empty is a failure: the one before is kept.
pub(crate) fn refresh() -> Result<bool, ()> {
    let new = list_installed();
    if new.is_empty() {
        return Err(());
    }
    let mut all = INSTALLED.lock().unwrap_or_else(PoisonError::into_inner);
    if all.as_deref() == Some(&new) {
        return Ok(false);
    }
    log::debug!("apps: {} in Start", new.len());
    *all = Some(Arc::new(new));
    Ok(true)
}

/// Start's apps, and those of `others` (kept in the dock, running) it does not
/// know: portable ones, games, apps of another session.
pub fn with_others(others: impl IntoIterator<Item = App>) -> Vec<App> {
    merged(installed_apps().as_ref().clone(), others)
}

fn merged(mut all: Vec<App>, others: impl IntoIterator<Item = App>) -> Vec<App> {
    for a in others {
        let known = |b: &App| {
            b.path.eq_ignore_ascii_case(&a.path) || b.matches.iter().any(|m| a.matches.contains(m))
        };
        if a.path != crate::START && !a.name.is_empty() && !all.iter().any(known) {
            all.push(a);
        }
    }
    all
}

/// The name Start gives to the app started by `path`, once listed.
pub(crate) fn installed_name(path: &str) -> Option<String> {
    let apps = installed_apps();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, path: &str, exe: &str) -> App {
        App::new(name, path.into(), vec![exe.into()])
    }

    #[test]
    fn apps_start_does_not_know_are_added_once() {
        let start = vec![app("Brave", r"shell:AppsFolder\Brave", "brave.exe")];
        let others = [
            app("Brave", r"C:\x\brave.exe", "brave.exe"),
            app("Discord", r"C:\d\Discord.exe", "discord.exe"),
            app("Discord", r"C:\d\discord.exe", "discord.exe"),
            app("Start", crate::START, ""),
        ];
        let names: Vec<String> = merged(start, others).into_iter().map(|a| a.name).collect();
        assert_eq!(names, ["Brave", "Discord"]);
    }

    /// `cargo test -p glint-apps installed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        println!("{:?}, {}", refresh(), installed_apps().len());
        assert_eq!(refresh(), Ok(false), "the same again");
        assert!(installed_listed());
    }
}
