// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Compilation of the HLSL shaders (`shaders/`), done at start-up with FXC,
//! which is part of Windows.

use glint_geometry::corner;
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::core::{PCSTR, s};

const GLASS_HLSL: &str = include_str!("../shaders/glass.hlsl");
/// The frost: a separable Gaussian blur of the desktop texture.
pub(crate) const BLUR_HLSL: &str = include_str!("../shaders/blur.hlsl");
/// Stacks capture frames into the desktop texture: one quad per layer.
pub(crate) const BLIT_HLSL: &str = include_str!("../shaders/blit.hlsl");

pub(crate) fn compile(entry: PCSTR, target: PCSTR) -> Result<ID3DBlob, String> {
    compile_src(
        &format!("{}{GLASS_HLSL}", corner::hlsl_polyline()),
        entry,
        target,
    )
}

pub(crate) fn compile_src(src: &str, entry: PCSTR, target: PCSTR) -> Result<ID3DBlob, String> {
    use windows::Win32::Graphics::Direct3D::D3D_SHADER_MACRO;
    let mut code = None;
    let mut errors = None;
    let debug = std::env::var("GLINT_GLASS_DEBUG").is_ok_and(|v| v == "1");
    let defines = [
        D3D_SHADER_MACRO {
            Name: s!("GLASS_DEBUG"),
            Definition: s!("1"),
        },
        D3D_SHADER_MACRO::default(),
    ];
    let r = unsafe {
        D3DCompile(
            src.as_ptr() as *const _,
            src.len(),
            s!("glass.hlsl"),
            debug.then_some(defines.as_ptr()),
            None,
            entry,
            target,
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = r {
        let msg = errors
            .map(|b: ID3DBlob| unsafe {
                String::from_utf8_lossy(std::slice::from_raw_parts(
                    b.GetBufferPointer() as *const u8,
                    b.GetBufferSize(),
                ))
                .into_owned()
            })
            .unwrap_or_default();
        return Err(format!("shader: {e} {msg}"));
    }
    code.ok_or_else(|| "shader: no bytecode".into())
}

pub(crate) fn bytes(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FXC is part of Windows (d3dcompiler_47.dll): the shader must compile on every machine.
    #[test]
    fn blit_shader_compiles() {
        compile_src(BLIT_HLSL, s!("vs"), s!("vs_4_0")).unwrap();
        compile_src(BLIT_HLSL, s!("ps"), s!("ps_4_0")).unwrap();
    }

    #[test]
    fn blur_shader_compiles() {
        compile_src(BLUR_HLSL, s!("vs"), s!("vs_4_0")).unwrap();
        compile_src(BLUR_HLSL, s!("ps"), s!("ps_4_0")).unwrap();
    }

    #[test]
    fn shader_compiles() {
        compile(s!("vs"), s!("vs_4_0")).unwrap();
        compile(s!("ps"), s!("ps_4_0")).unwrap();
    }
}
