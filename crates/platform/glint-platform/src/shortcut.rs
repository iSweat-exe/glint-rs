// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Shortcuts (`.lnk`) and the shell's folders they go in: the installer's
//! desktop and Start menu entries.

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    ShellLink,
};
use windows::core::{GUID, HSTRING, Interface};

/// A folder of the shell the user may have moved (OneDrive does).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    Desktop,
    /// The Start menu's Programs.
    Programs,
}

impl Folder {
    fn id(self) -> GUID {
        match self {
            Self::Desktop => FOLDERID_Desktop,
            Self::Programs => FOLDERID_Programs,
        }
    }
}

/// Where the shell keeps `folder` for this user.
pub fn folder(folder: Folder) -> Option<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(&folder.id(), KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as _));
        text.map(PathBuf::from)
    }
}

/// Writes `link`: a shortcut to `target`, drawn with `icon`.
pub fn create(link: &Path, target: &Path, icon: &Path, description: &str) -> Result<(), String> {
    crate::winrt::single_threaded();
    if let Some(dir) = link.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let fail = |e: windows::core::Error| format!("{}: {}", link.display(), e.message());
    unsafe {
        let shell: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
        shell
            .SetPath(&HSTRING::from(target.as_os_str()))
            .map_err(fail)?;
        if let Some(dir) = target.parent() {
            shell
                .SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))
                .map_err(fail)?;
        }
        shell
            .SetIconLocation(&HSTRING::from(icon.as_os_str()), 0)
            .map_err(fail)?;
        shell
            .SetDescription(&HSTRING::from(description))
            .map_err(fail)?;
        let file: IPersistFile = shell.cast().map_err(fail)?;
        file.Save(&HSTRING::from(link.as_os_str()), true)
            .map_err(fail)?;
    }
    Ok(())
}
