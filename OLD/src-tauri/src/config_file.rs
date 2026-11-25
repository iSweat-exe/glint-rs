//! Export and import of the Glint configuration (Settings › General ›
//! Configuration). The UI builds and checks the file (src/store/configFile.ts);
//! this side only shows the native Save / Open dialogs and reads or writes the
//! one file the user picked. The webview gets no general file access: it can
//! write where the user chose to save, and read the file they chose to open,
//! capped at `MAX_BYTES`.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST,
    FOS_STRICTFILETYPES, FileOpenDialog, FileSaveDialog, IFileDialog, IFileOpenDialog,
    IFileSaveDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, Interface, PCWSTR, PWSTR};

use crate::win;

/// Same cap as `MAX_CONFIG_BYTES` in the UI: a real configuration is a few kilobytes.
const MAX_BYTES: u64 = 1024 * 1024;

/// Turns the bytes of a picked file into text, refusing what can't be a configuration.
fn decode(bytes: Vec<u8>) -> Result<String, String> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(crate::i18n::tr(crate::i18n::Msg::ConfigTooLarge));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| "This file isn't a Glint configuration (it isn't text).".to_string())?;
    Ok(text
        .strip_prefix('\u{feff}')
        .map(str::to_string)
        .unwrap_or(text))
}

fn read_capped(path: &Path) -> Result<String, String> {
    let len = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if len > MAX_BYTES {
        return Err(crate::i18n::tr(crate::i18n::Msg::ConfigTooLarge));
    }
    decode(std::fs::read(path).map_err(|e| e.to_string())?)
}

/// Which dialog to show.
enum Pick {
    Save { name: String },
    Open,
}

/// Shows the dialog owned by the dock window and returns the chosen path, or
/// `None` when the user cancels. Runs on its own STA thread: the shell dialogs
/// need one, and the Tauri runtime threads stay free meanwhile.
fn pick(owner: isize, what: Pick) -> Result<Option<PathBuf>, String> {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = show(win::hwnd(owner), &what);
        CoUninitialize();
        r
    })
    .join()
    .map_err(|_| "The file dialog closed unexpectedly.".to_string())?
}

unsafe fn show(owner: HWND, what: &Pick) -> Result<Option<PathBuf>, String> {
    unsafe {
        let glint = HSTRING::from("Glint configuration (*.glint)");
        let glint_spec = HSTRING::from("*.glint");
        let json = HSTRING::from("JSON (*.json)");
        let json_spec = HSTRING::from("*.json");
        let types = [
            COMDLG_FILTERSPEC {
                pszName: PCWSTR(glint.as_ptr()),
                pszSpec: PCWSTR(glint_spec.as_ptr()),
            },
            COMDLG_FILTERSPEC {
                pszName: PCWSTR(json.as_ptr()),
                pszSpec: PCWSTR(json_spec.as_ptr()),
            },
        ];
        let dialog: IFileDialog = match what {
            Pick::Save { .. } => {
                CoCreateInstance::<_, IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)
                    .and_then(|d| d.cast())
            }
            Pick::Open => {
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .and_then(|d| d.cast())
            }
        }
        .map_err(|e| e.to_string())?;
        let opts = dialog.GetOptions().map_err(|e| e.to_string())?;
        let extra = match what {
            Pick::Save { .. } => FOS_OVERWRITEPROMPT | FOS_STRICTFILETYPES,
            Pick::Open => FOS_FILEMUSTEXIST,
        };
        dialog
            .SetOptions(opts | extra | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .map_err(|e| e.to_string())?;
        dialog.SetFileTypes(&types).map_err(|e| e.to_string())?;
        match what {
            Pick::Save { name } => {
                dialog
                    .SetTitle(&HSTRING::from("Export Glint Configuration"))
                    .map_err(|e| e.to_string())?;
                dialog
                    .SetDefaultExtension(&HSTRING::from("glint"))
                    .map_err(|e| e.to_string())?;
                dialog
                    .SetFileName(&HSTRING::from(name.as_str()))
                    .map_err(|e| e.to_string())?;
            }
            Pick::Open => dialog
                .SetTitle(&HSTRING::from("Import Glint Configuration"))
                .map_err(|e| e.to_string())?,
        }
        if let Err(e) = dialog.Show(Some(owner)) {
            return if e.code() == ERROR_CANCELLED.to_hresult() {
                Ok(None)
            } else {
                Err(e.to_string())
            };
        }
        let item = dialog.GetResult().map_err(|e| e.to_string())?;
        let raw: PWSTR = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| e.to_string())?;
        let path = raw.to_string().map_err(|e| e.to_string());
        CoTaskMemFree(Some(raw.0 as _));
        Ok(Some(PathBuf::from(path?)))
    }
}

fn owner_of(window: &tauri::WebviewWindow) -> isize {
    window.hwnd().map(|h| h.0 as isize).unwrap_or(0)
}

/// Asks where to save and writes `contents` there. Returns the path, or `None` if cancelled.
#[tauri::command]
pub async fn config_export(
    window: tauri::WebviewWindow,
    contents: String,
    name: String,
) -> Result<Option<String>, String> {
    if contents.len() as u64 > MAX_BYTES {
        return Err(crate::i18n::tr(crate::i18n::Msg::ConfigExportTooLarge));
    }
    // Only a plain file name is suggested: the folder is the user's choice.
    let name: String = name
        .chars()
        .filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control())
        .take(120)
        .collect();
    let owner = owner_of(&window);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = pick(owner, Pick::Save { name })? else {
            return Ok(None);
        };
        std::fs::write(&path, contents).map_err(|e| e.to_string())?;
        log::info!("configuration exported");
        Ok(Some(path.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Asks which file to open and returns its text (at most `MAX_BYTES`), or `None` if cancelled.
#[tauri::command]
pub async fn config_import(window: tauri::WebviewWindow) -> Result<Option<String>, String> {
    let owner = owner_of(&window);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = pick(owner, Pick::Open)? else {
            return Ok(None);
        };
        read_capped(&path).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_strips_the_bom() {
        assert_eq!(decode("\u{feff}{}".as_bytes().to_vec()).unwrap(), "{}");
        assert_eq!(decode(b"{\"a\":1}".to_vec()).unwrap(), "{\"a\":1}");
    }

    #[test]
    fn decode_refuses_big_or_binary_files() {
        assert!(decode(vec![b' '; MAX_BYTES as usize + 1]).is_err());
        assert!(decode(vec![b' '; MAX_BYTES as usize]).is_ok());
        assert!(decode(vec![0xff, 0xfe, 0x00]).is_err());
    }

    #[test]
    fn read_capped_checks_the_size_before_reading() {
        let dir = std::env::temp_dir().join(format!("glint-config-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let small = dir.join("small.glint");
        let big = dir.join("big.glint");
        std::fs::write(&small, "{\"format\":\"glint-config\"}").unwrap();
        std::fs::write(&big, vec![b' '; MAX_BYTES as usize + 10]).unwrap();
        assert!(read_capped(&small).unwrap().contains("glint-config"));
        assert!(read_capped(&big).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
