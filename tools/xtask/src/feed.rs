// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The release feed Glint reads to update itself. The installer is signed
//! before this runs; a signature the app would refuse stops the release here.

use std::fs;
use std::path::Path;

use serde_json::json;

use crate::version;

/// The app's own check of a signature, so that both read the same formats.
#[path = "../../../crates/services/glint-update/src/signature.rs"]
mod signature;

#[cfg(test)]
pub(crate) use signature::verify;

/// The key built into the app.
pub(crate) const PUBLIC_KEY: &str =
    include_str!("../../../crates/services/glint-update/release-key.pub");
const DOWNLOADS: &str = "https://github.com/iSweat-exe/glint-rs/releases/download";

pub fn write(root: &Path, date: &str) -> Result<String, String> {
    let version = version::current(root)?;
    let dir = root.join("target").join("installer");
    let name = format!("Glint_{version}_x64-setup.exe");
    let read = |file: &str| {
        let path = dir.join(file);
        fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let installer = read(&name)?;
    let signature = String::from_utf8(read(&format!("{name}.sig"))?)
        .map_err(|_| "the signature file is not text")?;
    let signature = signature.trim();
    signature::verify(PUBLIC_KEY, signature, &installer)
        .map_err(|e| format!("{e}\nDoes release-key.pub match the GLINT_SIGNING_KEY secret?"))?;
    let changelog = fs::read_to_string(root.join("CHANGELOG.md")).map_err(|e| e.to_string())?;
    let notes = version::notes(&changelog, &version)?;
    let feed = json!({
        "version": version,
        "notes": notes,
        "pub_date": date,
        "platforms": {
            "windows-x86_64": {
                "signature": signature,
                "url": format!("{DOWNLOADS}/v{version}/{name}"),
            }
        }
    });
    let save = |file: &str, text: &str| {
        fs::write(dir.join(file), text).map_err(|e| format!("{file}: {e}"))
    };
    save("latest.json", &format!("{feed:#}\n"))?;
    save("notes.md", &format!("{notes}\n"))?;
    Ok(format!(
        "feed: {version} signed and described in latest.json"
    ))
}
