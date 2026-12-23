// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Compiles the genie's shader.

use glint_hlsl::Shader;

fn main() {
    println!("cargo:rerun-if-changed=shaders");
    println!("cargo:rerun-if-changed=build.rs");
    let source = std::fs::read_to_string("shaders/genie.hlsl")
        .unwrap_or_else(|e| panic!("shaders/genie.hlsl: {e}"));
    let shader = |name, entry, target| Shader {
        name,
        source: &source,
        entry,
        target,
        defines: &[],
    };
    glint_hlsl::compile(&[
        shader("genie_vs", "vs", "vs_4_0"),
        shader("genie_ps", "ps", "ps_4_0"),
    ]);
}
