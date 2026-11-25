// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Capture of what is under the dock: the Windows.Graphics.Capture
//! composite (default), one window or monitor, or GDI.

mod composite;
mod gdi;
pub(crate) mod wgc;

use windows::Win32::Foundation::RECT;

pub(crate) trait Backend {
    fn name(&self) -> &'static str;
    /// Monitor this backend captures, if it is tied to one.
    fn monitor(&self) -> Option<isize> {
        None
    }
    /// Copies the BGRA pixels of screen rectangle `r` into `out`.
    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool;
    /// The picture of `r` as GPU layers (bottom first) for the native
    /// renderer, which must share the backend's device; whether a frame
    /// arrived since the last call. None: not available (GDI, no frame yet).
    fn layers(&mut self, _r: RECT, _out: &mut Vec<wgc::Layer>) -> Option<bool> {
        None
    }
}

/// `gpu`: the device to capture on (the renderer's), else a new one.
pub(crate) fn open_backend_on(
    monitor: isize,
    gpu: Option<&wgc::Gpu>,
) -> Result<Box<dyn Backend>, String> {
    let gpu = match gpu {
        Some(g) => g.clone(),
        None => wgc::Gpu::new()?,
    };
    match std::env::var("GLINT_GLASS").as_deref() {
        Ok("gdi") => return Ok(Box::new(gdi::ScreenCapture::new()?)),
        Ok("desktop") => {
            return Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Desktop,
                &gpu,
            )?));
        }
        Ok("monitor") => {
            return Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Monitor(monitor),
                &gpu,
            )?));
        }
        _ => {}
    }
    match composite::CompositeCapture::with_gpu(gpu.clone()) {
        Ok(b) => Ok(Box::new(b)),
        Err(e) => {
            log::warn!("glass: {e}; falling back to the desktop window");
            Ok(Box::new(wgc::DesktopCapture::with_gpu(
                wgc::Source::Desktop,
                &gpu,
            )?))
        }
    }
}
