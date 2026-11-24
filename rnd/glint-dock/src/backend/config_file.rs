//! Exporting and importing the whole configuration (a .glint file).
//! TODO(port): src-tauri/src/config_file.rs (`config_export`,
//! `config_import`) and src/components/gallery/ConfigSection.tsx (checks).

use super::mock;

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
