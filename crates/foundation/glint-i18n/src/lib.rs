// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The interface's languages and texts, copied from the previous app's
//! dictionaries (OLD/src/i18n). The language follows Settings › General ›
//! Language (`set_language`), else the Windows display language. German,
//! Spanish and Italian fall back to English until their dictionaries are
//! ported.
//!
//! `{}` marks where `fmt` puts a value.

#![forbid(unsafe_code)]

mod format;
mod language;
mod locales;
mod strings;

use std::sync::atomic::{AtomicU8, Ordering};

pub use format::{ago, duration, fmt, percent};
pub use glint_platform::locale::system_is_french;
pub use language::Language;
pub use strings::*;

use locales::{EN, FR};

/// 0 = not chosen (Windows' language), 1 = English, 2 = French.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

pub fn set_language(lang: Language) {
    CHOSEN.store(
        match lang {
            Language::System => 0,
            Language::Fr => 2,
            _ => 1,
        },
        Ordering::Relaxed,
    );
}

/// The interface is in French (else in English).
pub fn is_french() -> bool {
    match CHOSEN.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => system_is_french(),
    }
}

pub fn t() -> &'static Strings {
    if is_french() { &FR } else { &EN }
}
