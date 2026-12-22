// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The last frame of the watched window, kept without copying it: the newest
//! frame of a Windows Graphics Capture is held until the window minimizes.

use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureAccess,
    GraphicsCaptureAccessKind, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_RESOURCE_MISC_GENERATE_MIPS,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, ID3D11Device, ID3D11ShaderResourceView,
    ID3D11Texture2D,
};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, PostThreadMessageW};
use windows::core::{Interface, Result};

use crate::engine::FRAME;

/// A window's picture, and where it was.
pub(crate) struct Picture {
    pub srv: ID3D11ShaderResourceView,
    /// The part of the texture holding the window.
    pub uv: (f32, f32),
    /// Its visible frame, screen px.
    pub rect: RECT,
}

pub(crate) struct Watch {
    pub window: isize,
    device: ID3D11Device,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    winrt: IDirect3DDevice,
    /// The size the pool's frames have.
    size: SizeInt32,
    latest: Option<(Direct3D11CaptureFrame, RECT)>,
}

/// Windows 11: ask once for captures without the yellow border.
fn request_borderless() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if let Ok(op) =
            GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless)
        {
            let _ = op.join();
        }
    });
}

fn frame_bounds(window: isize) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            HWND(window as *mut _),
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()?;
    Some(r)
}

impl Watch {
    pub(crate) fn new(device: &ID3D11Device, window: isize) -> Result<Self> {
        request_borderless();
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(HWND(window as *mut _))? };
        let dxgi: IDXGIDevice = device.cast()?;
        let winrt: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)? }.cast()?;
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            3,
            size,
        )?;
        let thread = unsafe { GetCurrentThreadId() };
        pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
            unsafe {
                let _ = PostThreadMessageW(thread, FRAME, WPARAM(0), LPARAM(0));
            }
            Ok(())
        }))?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsBorderRequired(false);
        let _ = session.SetIsCursorCaptureEnabled(false);
        // Only the last frame matters: no need for every one.
        let _ = session.SetMinUpdateInterval(TimeSpan { Duration: 330_000 });
        session.StartCapture()?;
        Ok(Self {
            window,
            device: device.clone(),
            pool,
            session,
            winrt,
            size,
            latest: None,
        })
    }

    /// Holds the newest frame, unless the window is already minimized.
    pub(crate) fn take_frame(&mut self) {
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            if unsafe { IsIconic(HWND(self.window as *mut _)) }.as_bool() {
                continue;
            }
            // Resized (maximized, snapped): the pool's frames keep their old
            // size and would cut the window, so it is made anew.
            if let Ok(size) = frame.ContentSize()
                && (size.Width, size.Height) != (self.size.Width, self.size.Height)
            {
                self.size = size;
                let remade = self.pool.Recreate(
                    &self.winrt,
                    DirectXPixelFormat::B8G8R8A8UIntNormalized,
                    3,
                    size,
                );
                if let Err(e) = remade {
                    log::debug!("genie: capture size: {e}");
                }
                continue;
            }
            if let Some(rect) = frame_bounds(self.window) {
                self.latest = Some((frame, rect));
            }
        }
    }

    /// The window's last picture, in a texture of its own; the capture ends.
    pub(crate) fn into_picture(mut self) -> Option<Picture> {
        self.take_frame();
        let (frame, rect) = self.latest.take()?;
        copy(&self.device, &frame, rect)
            .map_err(|e| log::debug!("genie: picture: {e}"))
            .ok()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn copy(device: &ID3D11Device, frame: &Direct3D11CaptureFrame, rect: RECT) -> Result<Picture> {
    let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
    let source: ID3D11Texture2D = unsafe { access.GetInterface()? };
    let content = frame.ContentSize()?;
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { source.GetDesc(&mut desc) };
    let size = (desc.Width.max(1), desc.Height.max(1));
    desc.Usage = D3D11_USAGE_DEFAULT;
    // With its smaller copies (mipmaps): shrunk from the full picture alone,
    // text comes out jagged.
    desc.MipLevels = 0;
    desc.BindFlags = (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32;
    desc.CPUAccessFlags = 0;
    desc.MiscFlags = D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32;
    let mut texture = None;
    let mut srv = None;
    unsafe {
        device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        let texture = texture.ok_or_else(windows::core::Error::empty)?;
        let context = device.GetImmediateContext()?;
        context.CopySubresourceRegion(&texture, 0, 0, 0, 0, &source, 0, None);
        device.CreateShaderResourceView(&texture, None, Some(&mut srv))?;
        if let Some(srv) = &srv {
            context.GenerateMips(srv);
        }
    }
    Ok(Picture {
        srv: srv.ok_or_else(windows::core::Error::empty)?,
        uv: (
            (content.Width as f32 / size.0 as f32).clamp(0.0, 1.0),
            (content.Height as f32 / size.1 as f32).clamp(0.0, 1.0),
        ),
        rect,
    })
}
