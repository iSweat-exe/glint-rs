// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The languages of the interface.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    En,
    Fr,
    De,
    Es,
    It,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::System,
        Language::En,
        Language::Fr,
        Language::De,
        Language::Es,
        Language::It,
    ];

    /// The two letters services ask for ("en"); English for `System`.
    pub fn code(self) -> &'static str {
        match self {
            Language::System | Language::En => "en",
            Language::Fr => "fr",
            Language::De => "de",
            Language::Es => "es",
            Language::It => "it",
        }
    }

    /// The language of a two-letter code (English if unknown).
    pub fn from_code(code: &str) -> Language {
        match code {
            "fr" => Language::Fr,
            "de" => Language::De,
            "es" => Language::Es,
            "it" => Language::It,
            _ => Language::En,
        }
    }

    /// The language's own name (never translated).
    pub fn native_name(self) -> &'static str {
        match self {
            Language::System => "",
            Language::En => "English",
            Language::Fr => "Français",
            Language::De => "Deutsch",
            Language::Es => "Español",
            Language::It => "Italiano",
        }
    }
}
