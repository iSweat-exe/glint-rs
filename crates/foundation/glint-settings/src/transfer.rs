// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Exporting and importing the whole configuration (a .glint file).
//! TODO(port): OLD/src-tauri/src/config_file.rs (`config_export`,
//! `config_import`) and OLD/src/components/gallery/ConfigSection.tsx (checks).

use glint_core::mock;

/// Writes the file, returns where.
pub fn export() -> Result<String, String> {
    mock("export the configuration");
    Ok(r"C:\Users\you\Documents\Glint.glint".into())
}

/// Asks for a file and replaces the configuration (after a backup).
pub fn import() -> Result<(), String> {
    mock("import a configuration");
    Ok(())
}
