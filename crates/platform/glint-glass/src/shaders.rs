// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The HLSL shaders (`shaders/`), compiled by `build.rs`.

macro_rules! cso {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".cso"))
    };
}

pub(crate) const GLASS_VS: &[u8] = cso!("glass_vs");
const GLASS_PS: &[u8] = cso!("glass_ps");
const GLASS_DEBUG_PS: &[u8] = cso!("glass_debug_ps");
/// The frost: a separable Gaussian blur of the desktop texture.
pub(crate) const BLUR_VS: &[u8] = cso!("blur_vs");
pub(crate) const BLUR_PS: &[u8] = cso!("blur_ps");
/// Stacks capture frames into the desktop texture: one quad per layer.
pub(crate) const BLIT_VS: &[u8] = cso!("blit_vs");
pub(crate) const BLIT_PS: &[u8] = cso!("blit_ps");

/// The glass's pixel shader: its debug view with `GLINT_GLASS_DEBUG=1`.
pub(crate) fn glass_ps() -> &'static [u8] {
    if std::env::var("GLINT_GLASS_DEBUG").is_ok_and(|v| v == "1") {
        GLASS_DEBUG_PS
    } else {
        GLASS_PS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shader_was_compiled() {
        for code in [
            GLASS_VS,
            GLASS_PS,
            GLASS_DEBUG_PS,
            BLUR_VS,
            BLUR_PS,
            BLIT_VS,
            BLIT_PS,
        ] {
            assert!(code.starts_with(b"DXBC"));
        }
    }
}
