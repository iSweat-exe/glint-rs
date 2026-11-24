//! The few words the R&D dock shows, in English and French (the user's
//! Windows display language picks), copied from src/i18n/en.ts and fr.ts.

use std::sync::OnceLock;

pub struct Strings {
    pub dock: &'static str,
    pub add_widgets: &'static str,
    pub edit_dock: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,
    pub launcher: &'static str,
    pub search: &'static str,
    pub system_tray: &'static str,
    pub clock: &'static str,
    pub coming: &'static str,
}

const EN: Strings = Strings {
    dock: "Dock",
    add_widgets: "Add Widgets…",
    edit_dock: "Edit Dock",
    settings: "Settings…",
    quit: "Quit Glint",
    launcher: "Launcher",
    search: "Search apps and commands",
    system_tray: "System tray",
    clock: "Clock",
    coming: "Content coming in a later step of the R&D dock.",
};

const FR: Strings = Strings {
    dock: "Dock",
    add_widgets: "Ajouter des widgets…",
    edit_dock: "Modifier le dock",
    settings: "Réglages…",
    quit: "Quitter Glint",
    launcher: "Lanceur",
    search: "Rechercher des apps et des commandes",
    system_tray: "Zone de notification",
    clock: "Horloge",
    coming: "Contenu à venir dans une prochaine étape du dock R&D.",
};

pub fn t() -> &'static Strings {
    static PICK: OnceLock<&'static Strings> = OnceLock::new();
    PICK.get_or_init(|| {
        // Primary language of the Windows display language (LANG_FRENCH = 0x0C).
        let lang = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        if lang & 0x3ff == 0x0c { &FR } else { &EN }
    })
}
