// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Compiles the shaders of `shaders/`.

use glint_geometry::corner;
use glint_hlsl::Shader;

fn main() {
    println!("cargo:rerun-if-changed=shaders");
    println!("cargo:rerun-if-changed=build.rs");
    let read = |name: &str| {
        std::fs::read_to_string(format!("shaders/{name}.hlsl"))
            .unwrap_or_else(|e| panic!("shaders/{name}.hlsl: {e}"))
    };
    let glass = format!("{}{}", corner::hlsl_polyline(), read("glass"));
    let (blur, blit) = (read("blur"), read("blit"));
    let shader = |name, source, entry, target| Shader {
        name,
        source,
        entry,
        target,
        defines: &[],
    };
    glint_hlsl::compile(&[
        shader("glass_vs", &glass, "vs", "vs_4_0"),
        shader("glass_ps", &glass, "ps", "ps_4_0"),
        // GLINT_GLASS_DEBUG=1.
        Shader {
            defines: &["GLASS_DEBUG"],
            ..shader("glass_debug_ps", &glass, "ps", "ps_4_0")
        },
        shader("blur_vs", &blur, "vs", "vs_4_0"),
        shader("blur_ps", &blur, "ps", "ps_4_0"),
        shader("blit_vs", &blit, "vs", "vs_4_0"),
        shader("blit_ps", &blit, "ps", "ps_4_0"),
    ]);
}
