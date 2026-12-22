// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Windows Graphics Capture of one source: a monitor, the desktop window, or
//! one application window (the composite backend stacks several of those).
//!
//! - `Source::Window`: one top-level window, by handle. WGC delivers its own
//!   pixels even where other windows (the dock) cover it, so nothing has to be
//!   excluded from capture. Positioned by its DWM extended frame bounds.
//! - `Source::Monitor`: everything on the dock's screen, live windows included.
//!   The dock window is excluded with `WDA_EXCLUDEFROMCAPTURE`, which DWM
//!   honours for this API, so the glass never refracts itself (no feedback
//!   loop). Side effect: the dock is absent from screenshots and recordings.
//! - `Source::Desktop`: the desktop window only, described below.
//!
//! Desktop source: Windows Graphics Capture of the *desktop window* only
//! (Progman: wallpaper, including animated Wallpaper Engine scenes, and the
//! desktop icons). Other windows and the dock itself are not part of that
//! window, so nothing needs to be excluded: the dock stays visible in
//! screenshots. Frames arrive only when the desktop changes; the crop under
//! the dock is copied on the GPU and read back.

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureAccess, GraphicsCaptureAccessKind,
    GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
    ID3D11Multithread, ID3D11ShaderResourceView, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect};
use windows::core::{Interface, w};

use glint_platform as win;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A monitor, by handle.
    Monitor(isize),
    Desktop,
    /// A top-level window, by handle.
    Window(isize),
}

/// One D3D11 device shared by every capture of a backend.
#[derive(Clone)]
pub struct Gpu {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    winrt: IDirect3DDevice,
}

impl Gpu {
    pub fn new() -> Result<Self, String> {
        Self::create().map_err(|e| format!("no D3D11 device: {e}"))
    }

    fn create() -> R<Self> {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            let mut device = None;
            let mut ctx = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
            let device = device.ok_or_else(windows::core::Error::empty)?;
            let ctx = ctx.ok_or_else(windows::core::Error::empty)?;
            let dxgi: IDXGIDevice = device.cast()?;
            let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
            Ok(Self { device, ctx, winrt })
        }
    }

    /// Captures on someone else's device (the native glass renderer's), so
    /// their frames can be drawn from directly, without a readback.
    pub fn from_device(device: &ID3D11Device) -> Result<Self, String> {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            let ctx = device
                .GetImmediateContext()
                .map_err(|e| format!("D3D11 context: {e}"))?;
            // The free-threaded frame pools touch the device from WGC's threads.
            if let Ok(mt) = ctx.cast::<ID3D11Multithread>() {
                let _ = mt.SetMultithreadProtected(true);
            }
            let dxgi: IDXGIDevice = device.cast().map_err(|e| format!("DXGI device: {e}"))?;
            let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)
                .and_then(|d| d.cast())
                .map_err(|e| format!("WinRT device: {e}"))?;
            Ok(Self {
                device: device.clone(),
                ctx,
                winrt,
            })
        }
    }
}

/// The last frame of a capture, for the native renderer to draw from: the
/// texture goes at `at` (pixels from the capture rectangle's top-left) and
/// covers `size` pixels there; `uv` is the part of the texture holding the
/// frame (a frame pool can be larger than its content while a window resizes).
pub struct Layer {
    pub srv: ID3D11ShaderResourceView,
    pub at: (i32, i32),
    pub size: (u32, u32),
    pub uv: (f32, f32),
    /// Blended over what is below (windows), or copied (the desktop).
    pub blend: bool,
}

/// A layer's texture, place, size and blending: see `Layer::key`.
pub type LayerKey = (usize, (i32, i32), (u32, u32), bool);

impl Layer {
    /// What, if it changed, needs a new composition even without a new frame.
    pub fn key(&self) -> LayerKey {
        (self.srv.as_raw() as usize, self.at, self.size, self.blend)
    }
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

/// Visible frame of a window, without the invisible resize borders.
pub fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
    let mut r = RECT::default();
    let size = std::mem::size_of::<RECT>() as u32;
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size,
        )
    }
    .ok()?;
    Some(r)
}

use super::Backend;

type R<T> = windows::core::Result<T>;

pub struct DesktopCapture {
    source: Source,
    desktop: HWND,
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    winrt_device: IDirect3DDevice,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    /// Copy of the most recent frame, so the crop can move without a new frame.
    latest: Option<ID3D11Texture2D>,
    /// View of `latest` and the frame's content size in it (native glass).
    view: Option<ID3D11ShaderResourceView>,
    content: (u32, u32),
    /// A frame arrived since the last `layer`.
    fresh_layer: bool,
    staging: Option<(ID3D11Texture2D, i32, i32)>,
    /// A frame arrived since the last crop.
    fresh: bool,
    /// Last crop: (requested rect, source origin, pixels). A static desktop or
    /// window sends no new frames, so the same crop is served from here
    /// instead of a GPU copy + blocking readback on every tick.
    cached: Option<(RECT, RECT, Vec<u8>)>,
}

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

impl DesktopCapture {
    pub fn with_gpu(source: Source, gpu: &Gpu) -> Result<Self, String> {
        if let Source::Monitor(_) = source {
            crate::windows_pair::exclude_ours_from_capture(true)
                .map_err(|e| format!("cannot exclude the dock from capture: {e}"))?;
        }
        Self::create(source, gpu).map_err(|e| format!("{source:?} capture unavailable: {e}"))
    }

    fn create(source: Source, gpu: &Gpu) -> R<Self> {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            let desktop = FindWindowW(w!("Progman"), None)?;
            let (device, ctx, winrt_device) =
                (gpu.device.clone(), gpu.ctx.clone(), gpu.winrt.clone());

            let interop =
                windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
            let item: GraphicsCaptureItem = match source {
                Source::Monitor(h) => interop
                    .CreateForMonitor(windows::Win32::Graphics::Gdi::HMONITOR(h as *mut _))?,
                Source::Desktop => interop.CreateForWindow(desktop)?,
                Source::Window(h) => interop.CreateForWindow(win::hwnd(h))?,
            };
            let size = item.Size()?;
            request_borderless();

            let pool =
                Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt_device, FORMAT, 2, size)?;
            // Each new frame wakes the capture worker at once: it sleeps while
            // nothing changes instead of checking on a timer (less latency, no idle cost).
            let _ = pool.FrameArrived(&TypedEventHandler::new(|_, _| {
                crate::pacing::poke();
                Ok(())
            }));
            let session = pool.CreateCaptureSession(&item)?;
            let _ = session.SetIsBorderRequired(false);
            let _ = session.SetIsCursorCaptureEnabled(false);
            // Else Windows 11 delivers 60 frames a second, whatever the screen.
            let _ =
                session.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10_000 });
            session.StartCapture()?;

            Ok(Self {
                source,
                desktop,
                device,
                ctx,
                winrt_device,
                pool,
                session,
                size,
                latest: None,
                view: None,
                content: (0, 0),
                fresh_layer: false,
                staging: None,
                fresh: false,
                cached: None,
            })
        }
    }

    /// Takes the newest pending frame (if any) into `latest`.
    fn pump(&mut self) -> R<()> {
        let mut newest = None;
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            if let Some(old) = newest.replace(frame) {
                let _ = old.Close();
            }
        }
        let Some(frame) = newest else { return Ok(()) };
        let size = frame.ContentSize()?;
        let surface = frame.Surface()?;
        let access: IDirect3DDxgiInterfaceAccess = surface.cast()?;
        let tex: ID3D11Texture2D = unsafe { access.GetInterface()? };

        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { tex.GetDesc(&mut desc) };
        let same = self.latest.as_ref().is_some_and(|l| {
            let mut d = D3D11_TEXTURE2D_DESC::default();
            unsafe { l.GetDesc(&mut d) };
            d.Width == desc.Width && d.Height == desc.Height
        });
        if !same {
            let mut own = desc;
            own.Usage = D3D11_USAGE_DEFAULT;
            // Drawable too: the native glass composes straight from it.
            own.BindFlags = D3D11_BIND_SHADER_RESOURCE.0 as u32;
            own.CPUAccessFlags = 0;
            own.MiscFlags = 0;
            let mut t = None;
            unsafe { self.device.CreateTexture2D(&own, None, Some(&mut t))? };
            self.latest = t;
            self.view = None;
        }
        if let Some(latest) = &self.latest {
            unsafe { self.ctx.CopyResource(latest, &tex) };
            self.fresh = true;
            self.fresh_layer = true;
            self.content = (
                (size.Width.max(0) as u32).min(desc.Width),
                (size.Height.max(0) as u32).min(desc.Height),
            );
        }
        let _ = frame.Close();

        if size.Width != self.size.Width || size.Height != self.size.Height {
            // Resolution / monitor layout changed.
            self.size = size;
            self.pool.Recreate(&self.winrt_device, FORMAT, 2, size)?;
        }
        Ok(())
    }

    /// Where the captured texture's top-left is on screen.
    fn origin(&self) -> Option<RECT> {
        match self.source {
            Source::Monitor(h) => win::monitor_by_handle(h).map(|m| m.rect),
            Source::Desktop => {
                let mut r = RECT::default();
                unsafe { GetWindowRect(self.desktop, &mut r) }.ok()?;
                Some(r)
            }
            Source::Window(h) => frame_bounds(win::hwnd(h)),
        }
    }

    /// The newest frame as a layer of capture rectangle `r`, and whether it
    /// is new since the last call. None until the first frame arrives.
    pub fn layer(&mut self, r: RECT, blend: bool) -> Option<(Layer, bool)> {
        if let Err(e) = self.pump() {
            eprintln!("[glass] frame error: {e}");
        }
        let origin = self.origin()?;
        let latest = self.latest.as_ref()?;
        if self.view.is_none() {
            let mut v = None;
            unsafe {
                self.device
                    .CreateShaderResourceView(latest, None, Some(&mut v))
            }
            .ok()?;
            self.view = v;
        }
        let mut d = D3D11_TEXTURE2D_DESC::default();
        unsafe { latest.GetDesc(&mut d) };
        let (cw, ch) = self.content;
        if cw == 0 || ch == 0 {
            return None;
        }
        let layer = Layer {
            srv: self.view.clone()?,
            at: (origin.left - r.left, origin.top - r.top),
            size: (cw, ch),
            uv: (cw as f32 / d.Width as f32, ch as f32 / d.Height as f32),
            blend,
        };
        Some((layer, std::mem::take(&mut self.fresh_layer)))
    }

    fn crop(&mut self, r: RECT, out: &mut Vec<u8>) -> R<bool> {
        let Some(latest) = self.latest.clone() else {
            return Ok(false);
        };
        let origin = match self.source {
            Source::Monitor(h) => match win::monitor_by_handle(h) {
                Some(m) => m.rect,
                None => return Ok(false),
            },
            Source::Desktop => {
                let mut r = RECT::default();
                unsafe { GetWindowRect(self.desktop, &mut r)? };
                r
            }
            Source::Window(h) => match frame_bounds(win::hwnd(h)) {
                Some(b) => b,
                None => return Ok(false),
            },
        };
        if !self.fresh
            && let Some((cr, co, px)) = &self.cached
            && *cr == r
            && *co == origin
        {
            out.clear();
            out.extend_from_slice(px);
            return Ok(true);
        }
        let mut d = D3D11_TEXTURE2D_DESC::default();
        unsafe { latest.GetDesc(&mut d) };

        let (fw, fh) = (r.right - r.left, r.bottom - r.top);
        let (fx, fy) = (r.left - origin.left, r.top - origin.top);
        // Windows: the frame can be a few px off the DWM bounds. Copy what
        // exists and leave the rest transparent instead of dropping the window.
        let (x, y) = (fx.max(0), fy.max(0));
        let (w, h) = (
            (fx + fw).min(d.Width as i32) - x,
            (fy + fh).min(d.Height as i32) - y,
        );
        let clipped = x != fx || y != fy || w != fw || h != fh;
        if w <= 0 || h <= 0 || (clipped && !matches!(self.source, Source::Window(_))) {
            return Ok(false);
        }

        if self
            .staging
            .as_ref()
            .is_none_or(|(_, sw, sh)| *sw != w || *sh != h)
        {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w as u32,
                Height: h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: d.Format,
                SampleDesc: d.SampleDesc,
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut t = None;
            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut t))? };
            self.staging = t.map(|t| (t, w, h));
        }
        let Some((staging, _, _)) = &self.staging else {
            return Ok(false);
        };

        let region = D3D11_BOX {
            left: x as u32,
            top: y as u32,
            front: 0,
            right: (x + w) as u32,
            bottom: (y + h) as u32,
            back: 1,
        };
        unsafe {
            self.ctx
                .CopySubresourceRegion(staging, 0, 0, 0, 0, &latest, 0, Some(&region));
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            out.clear();
            let base = mapped.pData as *const u8;
            if clipped {
                out.resize((fw * fh * 4) as usize, 0);
                let (ox, oy) = ((x - fx) as usize, (y - fy) as usize);
                for row in 0..h as usize {
                    let line = std::slice::from_raw_parts(
                        base.add(row * mapped.RowPitch as usize),
                        (w * 4) as usize,
                    );
                    let at = ((oy + row) * fw as usize + ox) * 4;
                    out[at..at + line.len()].copy_from_slice(line);
                }
            } else {
                out.reserve((w * h * 4) as usize);
                for row in 0..h as usize {
                    let line = std::slice::from_raw_parts(
                        base.add(row * mapped.RowPitch as usize),
                        (w * 4) as usize,
                    );
                    out.extend_from_slice(line);
                }
            }
            self.ctx.Unmap(staging, 0);
        }
        self.fresh = false;
        match &mut self.cached {
            Some((cr, co, px)) => {
                (*cr, *co) = (r, origin);
                px.clear();
                px.extend_from_slice(out);
            }
            None => self.cached = Some((r, origin, out.clone())),
        }
        Ok(true)
    }
}

impl Backend for DesktopCapture {
    fn name(&self) -> &'static str {
        match self.source {
            Source::Monitor(_) => "monitor",
            Source::Desktop => "desktop",
            Source::Window(_) => "window",
        }
    }

    fn monitor(&self) -> Option<isize> {
        match self.source {
            Source::Monitor(h) => Some(h),
            Source::Desktop | Source::Window(_) => None,
        }
    }

    fn grab(&mut self, r: RECT, out: &mut Vec<u8>) -> bool {
        if let Err(e) = self.pump() {
            eprintln!("[glass] frame error: {e}");
        }
        self.crop(r, out).unwrap_or(false)
    }

    fn layers(&mut self, r: RECT, out: &mut Vec<Layer>) -> Option<bool> {
        out.clear();
        let (layer, fresh) = self.layer(r, false)?;
        out.push(layer);
        Some(fresh)
    }
}

impl Drop for DesktopCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
        if let Source::Monitor(_) = self.source {
            let _ = crate::windows_pair::exclude_ours_from_capture(false);
        }
    }
}
