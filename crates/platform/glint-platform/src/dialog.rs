// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows' own Save and Open dialogs (OLD/src-tauri/src/config_file.rs).
//! Blocking, on a thread of their own: they need one of the shell's.

use std::path::PathBuf;

use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST,
    FOS_STRICTFILETYPES, FileOpenDialog, FileSaveDialog, IFileDialog, IFileOpenDialog,
    IFileSaveDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, Interface, PCWSTR};

/// What a dialog is about.
#[derive(Clone, Debug)]
pub struct Files {
    pub title: String,
    /// "Glint configuration (*.glint)".
    pub kind: String,
    /// "glint".
    pub extension: String,
}

/// Where to save; none when the user cancels.
pub fn save(files: Files, name: &str) -> Result<Option<PathBuf>, String> {
    show(files, Some(name.to_string()))
}

/// Which file to open.
pub fn open(files: Files) -> Result<Option<PathBuf>, String> {
    show(files, None)
}

fn show(files: Files, name: Option<String>) -> Result<Option<PathBuf>, String> {
    std::thread::spawn(move || {
        crate::winrt::single_threaded();
        show_here(&files, name.as_deref()).or_else(|e| {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                Ok(None)
            } else {
                Err(e.message())
            }
        })
    })
    .join()
    .map_err(|_| "the dialog closed unexpectedly".to_string())?
}

fn show_here(files: &Files, name: Option<&str>) -> windows::core::Result<Option<PathBuf>> {
    let kind = HSTRING::from(&files.kind);
    let pattern = HSTRING::from(format!("*.{}", files.extension));
    let kinds = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(kind.as_ptr()),
        pszSpec: PCWSTR(pattern.as_ptr()),
    }];
    unsafe {
        let dialog: IFileDialog = if name.is_some() {
            CoCreateInstance::<_, IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?
                .cast()?
        } else {
            CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?
                .cast()?
        };
        let more = if name.is_some() {
            FOS_OVERWRITEPROMPT | FOS_STRICTFILETYPES
        } else {
            FOS_FILEMUSTEXIST
        };
        dialog.SetOptions(dialog.GetOptions()? | more | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)?;
        dialog.SetFileTypes(&kinds)?;
        dialog.SetTitle(&HSTRING::from(&files.title))?;
        if let Some(name) = name {
            dialog.SetDefaultExtension(&HSTRING::from(&files.extension))?;
            dialog.SetFileName(&HSTRING::from(name))?;
        }
        dialog.Show(None)?;
        let item = dialog.GetResult()?;
        let path = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let text = path.to_string().unwrap_or_default();
        CoTaskMemFree(Some(path.0 as _));
        Ok(Some(PathBuf::from(text)))
    }
}
