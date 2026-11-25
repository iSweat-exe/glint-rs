// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The layers of `crates/`: a crate depends on its own layer or lower ones.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// The folders each layer may depend on (see docs/ARCHITECTURE.md).
const ALLOWED: [(&str, &[&str]); 5] = [
    // glint-i18n reads Windows' language from the platform.
    ("foundation", &["foundation", "platform"]),
    // The shapes of glint-geometry.
    ("platform", &["foundation", "platform"]),
    ("services", &["foundation", "platform"]),
    ("ui", &["foundation", "platform", "services", "ui"]),
    (
        "features",
        &["foundation", "platform", "services", "ui", "features"],
    ),
];

pub fn check(root: &Path) -> Result<String, String> {
    let mut layer_of = HashMap::new();
    let mut manifests = Vec::new();
    for (layer, _) in ALLOWED {
        let folder = root.join("crates").join(layer);
        for entry in fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path().join("Cargo.toml");
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            manifests.push((name.clone(), layer, text));
            layer_of.insert(name, layer);
        }
    }
    let mut errors = Vec::new();
    for (name, layer, text) in &manifests {
        for dep in dependencies(text) {
            let Some(target) = layer_of.get(dep) else {
                continue;
            };
            if !may_depend(layer, target) {
                errors.push(format!("{name} ({layer}) depends on {dep} ({target})"));
            }
        }
    }
    if errors.is_empty() {
        Ok(format!("layers: {} crates in order", manifests.len()))
    } else {
        Err(format!("layers:\n{}", errors.join("\n")))
    }
}

/// Glint's crates in a manifest (`glint-x.workspace = true`).
fn dependencies(manifest: &str) -> impl Iterator<Item = &str> {
    manifest
        .lines()
        .filter_map(|line| line.split_once(".workspace"))
        .map(|(name, _)| name.trim())
        .filter(|name| name.starts_with("glint-"))
}

fn may_depend(layer: &str, on: &str) -> bool {
    ALLOWED
        .iter()
        .any(|(name, allowed)| *name == layer && allowed.contains(&on))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_layers_only() {
        assert!(may_depend("features", "services"));
        assert!(!may_depend("services", "ui"));
        assert!(!may_depend("services", "services"));
    }

    #[test]
    fn manifests_are_read() {
        let found: Vec<&str> =
            dependencies("version.workspace = true\nglint-ui.workspace = true\n").collect();
        assert_eq!(found, ["glint-ui"]);
    }
}
