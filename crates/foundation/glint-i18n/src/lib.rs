// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The interface's languages and texts, copied from the previous app's
//! dictionaries (OLD/src/i18n). The language follows Settings › General ›
//! Language (`set_language`), else the Windows display language (English,
//! French, German, Spanish or Italian, English for any other).
//!
//! `{}` marks where `fmt` puts a value.

#![forbid(unsafe_code)]

mod format;
mod language;
mod locales;
mod strings;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

pub use format::{ago, duration, fmt, percent};
pub use language::Language;
pub use strings::*;

use locales::{DE, EN, ES, FR, IT, TABLE};

/// 0 = not chosen (Windows' language), else the language's number.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

pub fn set_language(lang: Language) {
    CHOSEN.store(
        match lang {
            Language::System => 0,
            Language::En => 1,
            Language::Fr => 2,
            Language::De => 3,
            Language::Es => 4,
            Language::It => 5,
        },
        Ordering::Relaxed,
    );
}

/// The language of Windows, among those the interface has.
pub fn system() -> Language {
    static SYSTEM: OnceLock<Language> = OnceLock::new();
    *SYSTEM.get_or_init(|| Language::from_code(glint_platform::locale::system_language()))
}

/// The language in use: never `System`.
pub fn current() -> Language {
    match CHOSEN.load(Ordering::Relaxed) {
        1 => Language::En,
        2 => Language::Fr,
        3 => Language::De,
        4 => Language::Es,
        5 => Language::It,
        _ => system(),
    }
}

/// The interface is in French.
pub fn is_french() -> bool {
    current() == Language::Fr
}

/// Numbers are written with a decimal comma ("1,5"), dates day first and
/// hours on 24 hours: every language but English.
pub fn is_continental() -> bool {
    current() != Language::En
}

pub fn t() -> &'static Strings {
    match current() {
        Language::Fr => &FR,
        Language::De => &DE,
        Language::Es => &ES,
        Language::It => &IT,
        _ => &EN,
    }
}

/// A text written at the spot, in English and in French: its German,
/// Spanish or Italian one comes from the table (English if it has none).
pub fn pick(en: &'static str, fr: &'static str) -> &'static str {
    let column = match current() {
        Language::Fr => return fr,
        Language::De => 0,
        Language::Es => 1,
        Language::It => 2,
        _ => return en,
    };
    match TABLE.binary_search_by(|(k, _)| (*k).cmp(en)) {
        Ok(i) => TABLE[i].1[column],
        Err(_) => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_language_has_its_own_texts() {
        let all = [&EN, &FR, &DE, &ES, &IT];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.quit, b.quit);
            }
        }
    }

    #[test]
    fn a_text_written_at_the_spot_follows_the_language() {
        set_language(Language::De);
        assert_eq!(pick("Closed", "Fermé"), "Geschlossen");
        set_language(Language::Fr);
        assert_eq!(pick("Closed", "Fermé"), "Fermé");
        set_language(Language::It);
        assert_eq!(pick("No such text anywhere", "x"), "No such text anywhere");
        set_language(Language::System);
    }
}
