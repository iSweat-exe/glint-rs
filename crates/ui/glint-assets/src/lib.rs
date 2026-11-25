// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The files of `assets/`, embedded by build.rs and served to GPUI: `svg()`
//! draws `icons/<name>.svg` tinted by the text colour (monochrome icons),
//! `img()` draws it in its own colours (gradient tiles, logos).

#![forbid(unsafe_code)]

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// Serves the embedded files to GPUI.
pub struct Assets;

/// The bundled fonts.
pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    FILES
        .iter()
        .filter(|(path, _)| path.starts_with("fonts/") && path.ends_with(".ttf"))
        .map(|(_, bytes)| Cow::Borrowed(*bytes))
        .collect()
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(FILES
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(FILES
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| SharedString::from(*p))
            .collect())
    }
}
