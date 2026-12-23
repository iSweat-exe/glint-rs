// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! For build scripts: compiles HLSL with FXC, part of Windows, into files the
//! crates embed. The app then never loads the compiler.
//!
//! On another system (the lint of a cross-compilation) there is no FXC: the
//! files are empty, and such a build would draw nothing.

use std::path::PathBuf;

/// One shader: `source`'s `entry` for `target`, into `$OUT_DIR/<name>.cso`.
pub struct Shader<'a> {
    pub name: &'a str,
    pub source: &'a str,
    pub entry: &'a str,
    pub target: &'a str,
    /// Macros set to 1.
    pub defines: &'a [&'a str],
}

/// Compiles the shaders. Panics, as a build script should, on a shader that
/// does not compile.
pub fn compile(shaders: &[Shader]) {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR: not a build script"));
    for shader in shaders {
        let code = bytecode(shader).unwrap_or_else(|e| panic!("shader {}: {e}", shader.name));
        std::fs::write(out.join(format!("{}.cso", shader.name)), code)
            .unwrap_or_else(|e| panic!("shader {}: {e}", shader.name));
    }
}

#[cfg(windows)]
fn bytecode(shader: &Shader) -> Result<Vec<u8>, String> {
    use std::ffi::CString;

    use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
    use windows::Win32::Graphics::Direct3D::{D3D_SHADER_MACRO, ID3DBlob};
    use windows::core::{PCSTR, s};

    let c = |s: &str| CString::new(s).map_err(|e| e.to_string());
    let (entry, target) = (c(shader.entry)?, c(shader.target)?);
    let names = shader
        .defines
        .iter()
        .map(|d| c(d))
        .collect::<Result<Vec<_>, _>>()?;
    let mut defines: Vec<D3D_SHADER_MACRO> = names
        .iter()
        .map(|n| D3D_SHADER_MACRO {
            Name: PCSTR(n.as_ptr().cast()),
            Definition: s!("1"),
        })
        .collect();
    // The list ends with an empty one.
    defines.push(D3D_SHADER_MACRO::default());
    let (mut code, mut errors) = (None, None);
    // SAFETY: the source, the strings and the macros outlive the call.
    let compiled = unsafe {
        D3DCompile(
            shader.source.as_ptr().cast(),
            shader.source.len(),
            None,
            Some(defines.as_ptr()),
            None,
            PCSTR(entry.as_ptr().cast()),
            PCSTR(target.as_ptr().cast()),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    let bytes = |b: &ID3DBlob| {
        // SAFETY: the blob owns these bytes while it lives.
        unsafe { std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()) }
            .to_vec()
    };
    if let Err(e) = compiled {
        let why = errors.map(|b| String::from_utf8_lossy(&bytes(&b)).into_owned());
        return Err(format!("{e} {}", why.unwrap_or_default()));
    }
    code.map(|b| bytes(&b)).ok_or_else(|| "no bytecode".into())
}

#[cfg(not(windows))]
fn bytecode(_: &Shader) -> Result<Vec<u8>, String> {
    println!("cargo:warning=no HLSL compiler on this system: the shaders are left empty");
    Ok(Vec::new())
}
