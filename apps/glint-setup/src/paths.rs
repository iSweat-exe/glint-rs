// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Where things go: the install folder and what Windows keeps of the install.

use std::path::{Component, Path, PathBuf};

use glint_i18n::pick;

/// The exe of the app, in the install folder.
pub const APP_EXE: &str = "glint.exe";
/// The uninstaller: the installer without its payload, kept next to the app.
pub const UNINSTALLER: &str = "uninstall.exe";
/// The icon of the shortcuts and of Windows' list of apps.
pub const ICON: &str = "glint.ico";
/// The shortcuts' name.
pub const SHORTCUT: &str = "Glint.lnk";
/// What Windows' Settings › Apps lists (the earlier installer used it too).
pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Glint";
/// Launch at startup: the value Glint's own setting writes.
pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_NAME: &str = "Glint";

/// `%LOCALAPPDATA%\Programs\Glint`: for the user alone, no administrator.
pub fn default_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(|| PathBuf::from(r"C:\Glint"), PathBuf::from)
        .join("Programs")
        .join("Glint")
}

/// What is wrong with a folder the user typed or picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderIssue {
    Empty,
    NotAbsolute,
    Root,
    InvalidChars,
    Unnormalized,
    IsFile,
}

impl FolderIssue {
    pub fn text(self) -> &'static str {
        match self {
            Self::Empty => pick("Enter a folder.", "Saisis un dossier."),
            Self::NotAbsolute => pick(
                "The path must be complete, for example C:\\Users\\you\\Glint.",
                "Le chemin doit être complet, par exemple C:\\Users\\toi\\Glint.",
            ),
            Self::Root => pick(
                "Choose a folder, not the root of a disk.",
                "Choisis un dossier, pas la racine d'un disque.",
            ),
            Self::InvalidChars => pick(
                "This path has characters Windows does not allow.",
                "Ce chemin contient des caractères que Windows n'accepte pas.",
            ),
            Self::Unnormalized => pick(
                "The path must not have \".\" or \"..\" in it.",
                "Le chemin ne doit pas contenir « . » ni « .. ».",
            ),
            Self::IsFile => pick(
                "A file already has this name.",
                "Un fichier porte déjà ce nom.",
            ),
        }
    }
}

/// Whether `dir` can hold the install: the first thing wrong with it, if any.
pub fn check_folder(dir: &str) -> Option<FolderIssue> {
    let dir = dir.trim();
    if dir.is_empty() {
        return Some(FolderIssue::Empty);
    }
    // After the drive's colon, none of these.
    let body = dir.get(2..).unwrap_or("");
    if body
        .chars()
        .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*' | ':'))
        || dir.chars().any(|c| c.is_control())
    {
        return Some(FolderIssue::InvalidChars);
    }
    let path = Path::new(dir);
    if !path.is_absolute() {
        return Some(FolderIssue::NotAbsolute);
    }
    // `components` quietly drops a "." in the middle: the text is looked at.
    if dir
        .split(['\\', '/'])
        .any(|part| part == "." || part == "..")
    {
        return Some(FolderIssue::Unnormalized);
    }
    let normals = path
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    if normals == 0 {
        return Some(FolderIssue::Root);
    }
    if path.is_file() {
        return Some(FolderIssue::IsFile);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_folders_pass() {
        assert_eq!(check_folder(r"C:\Users\me\Glint"), None);
        assert_eq!(check_folder(r"  D:\Apps\Glint  "), None);
        assert_eq!(check_folder(r"D:\Mes Apps\Glint"), None);
    }

    #[test]
    fn bad_folders_say_why() {
        assert_eq!(check_folder(""), Some(FolderIssue::Empty));
        assert_eq!(check_folder("   "), Some(FolderIssue::Empty));
        assert_eq!(check_folder(r"Glint"), Some(FolderIssue::NotAbsolute));
        assert_eq!(check_folder(r"\Glint"), Some(FolderIssue::NotAbsolute));
        assert_eq!(check_folder(r"C:\"), Some(FolderIssue::Root));
        assert_eq!(check_folder(r"C:\a|b"), Some(FolderIssue::InvalidChars));
        assert_eq!(check_folder(r"C:\a?"), Some(FolderIssue::InvalidChars));
        assert_eq!(check_folder(r"C:\a\..\b"), Some(FolderIssue::Unnormalized));
        assert_eq!(check_folder(r"C:\a\.\b"), Some(FolderIssue::Unnormalized));
    }

    #[test]
    fn a_file_is_not_a_folder() {
        let file = std::env::temp_dir().join(format!("glint-setup-file-{}", std::process::id()));
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(
            check_folder(&file.display().to_string()),
            Some(FolderIssue::IsFile)
        );
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn the_default_is_in_the_users_programs() {
        let d = default_dir();
        assert!(d.ends_with(r"Programs\Glint"), "{}", d.display());
        assert_eq!(check_folder(&d.display().to_string()), None);
    }
}
