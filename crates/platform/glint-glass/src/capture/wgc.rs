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
//!
//! Memory: a frame pool holds one buffer the size of its source, emptied as
//! soon as a frame arrives (`take`). What is kept of it is a copy, of the rows
//! under the glass alone for a source that stays put (the desktop, a monitor,
//! a maximized window): a new need outside them starts a new session, which
//! sends a whole frame at once.

use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureAccess, GraphicsCaptureAccessKind,
    GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
    ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11ShaderResourceView,
    ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect, IsZoomed};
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
    /// On the device the glass and the genie share.
    pub fn new() -> Result<Self, String> {
        let shared = win::gpu::shared().map_err(|e| format!("no D3D11 device: {e}"))?;
        Self::from_device(shared.device())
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

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

/// Rows kept past those needed, so that a small move needs no new frame.
const SLACK: i32 = 96;
/// Rows kept for nothing: past this many, for `SHRINK_AFTER`, the copy is cut.
const SPARE: i32 = 256;
const SHRINK_AFTER: Duration = Duration::from_secs(5);
/// Between two restarts of a session for rows it does not keep.
const RESTART_EVERY: Duration = Duration::from_millis(300);

/// Rows of a frame, `from..to`.
type Rows = (i32, i32);

/// The rows to keep of a `height` px frame for a capture that needs `need`.
fn rows_for(need: Rows, height: i32) -> Rows {
    let height = height.max(1);
    let from = (need.0 - SLACK).clamp(0, height - 1);
    (from, (need.1 + SLACK).clamp(from + 1, height))
}

/// `kept` holds every row of `need` that the frame has.
fn covers(kept: Rows, need: Rows, height: i32) -> bool {
    let (from, to) = (need.0.clamp(0, height), need.1.clamp(0, height));
    from >= to || (kept.0 <= from && to <= kept.1)
}

/// What the frames leave behind, filled from the capture's own thread.
struct Frames {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    winrt_device: IDirect3DDevice,
    /// The pool's size.
    size: SizeInt32,
    /// Copy of the newest frame's `kept` rows, so the crop can move without a
    /// new frame.
    latest: Option<ID3D11Texture2D>,
    /// View of `latest` (native glass).
    view: Option<ID3D11ShaderResourceView>,
    kept: Rows,
    /// The rows to keep of the next frames; none: all of them.
    wanted: Option<Rows>,
    /// The frame's content size.
    content: (u32, u32),
    /// A frame arrived since the last `layer`.
    fresh_layer: bool,
    /// A frame arrived since the last crop.
    fresh: bool,
}

// SAFETY: the D3D11 device is free-threaded and its context protected
// (`SetMultithreadProtected`); the frame pool is free-threaded.
unsafe impl Send for Frames {}

impl Frames {
    /// An empty texture like `desc`, `width` x `height`, to sample.
    fn texture(
        &self,
        mut desc: D3D11_TEXTURE2D_DESC,
        width: u32,
        height: u32,
    ) -> R<Option<ID3D11Texture2D>> {
        desc.Width = width;
        desc.Height = height;
        desc.Usage = D3D11_USAGE_DEFAULT;
        // Drawable too: the native glass composes straight from it.
        desc.BindFlags = D3D11_BIND_SHADER_RESOURCE.0 as u32;
        desc.CPUAccessFlags = 0;
        desc.MiscFlags = 0;
        let mut t = None;
        unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut t))? };
        Ok(t)
    }

    /// Copies the newest pending frame (if any) into `latest` and gives its
    /// buffer back to the pool.
    fn take(&mut self, pool: &Direct3D11CaptureFramePool) -> R<()> {
        let mut newest = None;
        while let Ok(frame) = pool.TryGetNextFrame() {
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
        let content = (
            (size.Width.max(0) as u32).min(desc.Width),
            (size.Height.max(0) as u32).min(desc.Height),
        );
        let height = (content.1 as i32).max(1);
        let rows = match self.wanted {
            Some(wanted) => {
                let from = wanted.0.clamp(0, height - 1);
                (from, wanted.1.clamp(from + 1, height))
            }
            None => (0, desc.Height as i32),
        };
        let like = (desc.Width, (rows.1 - rows.0) as u32);
        let same = self.latest.as_ref().is_some_and(|l| {
            let mut d = D3D11_TEXTURE2D_DESC::default();
            unsafe { l.GetDesc(&mut d) };
            (d.Width, d.Height) == like
        });
        if !same {
            self.latest = self.texture(desc, like.0, like.1)?;
            self.view = None;
        }
        if let Some(latest) = &self.latest {
            let part = D3D11_BOX {
                left: 0,
                top: rows.0 as u32,
                front: 0,
                right: desc.Width,
                bottom: rows.1 as u32,
                back: 1,
            };
            unsafe {
                self.ctx
                    .CopySubresourceRegion(latest, 0, 0, 0, 0, &tex, 0, Some(&part));
            }
            self.kept = rows;
            self.content = content;
            self.fresh = true;
            self.fresh_layer = true;
        }
        let _ = frame.Close();

        if size.Width != self.size.Width || size.Height != self.size.Height {
            // Resolution / monitor layout changed.
            self.size = size;
            pool.Recreate(&self.winrt_device, FORMAT, 1, size)?;
        }
        Ok(())
    }
}

/// A session on `item`, its frames going to `frames`. The first is whole, or
/// `frames.wanted`, and comes at once.
fn start(
    item: &GraphicsCaptureItem,
    frames: &Arc<Mutex<Frames>>,
) -> R<(Direct3D11CaptureFramePool, GraphicsCaptureSession)> {
    let size = item.Size()?;
    let pool = {
        let mut f = frames.lock();
        f.size = size;
        Direct3D11CaptureFramePool::CreateFreeThreaded(&f.winrt_device, FORMAT, 1, size)?
    };
    // Each new frame is copied at once (the pool has room for one) and wakes
    // the capture worker: it sleeps while nothing changes instead of checking
    // on a timer (less latency, no idle cost).
    let shared = frames.clone();
    let _ = pool.FrameArrived(&TypedEventHandler::new(
        move |pool: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
            if let Some(pool) = pool.as_ref()
                && let Err(e) = shared.lock().take(pool)
            {
                log::debug!("glass: frame error: {e}");
            }
            crate::pacing::poke();
            Ok(())
        },
    ));
    let session = pool.CreateCaptureSession(item)?;
    let _ = session.SetIsBorderRequired(false);
    let _ = session.SetIsCursorCaptureEnabled(false);
    // Else Windows 11 delivers 60 frames a second, whatever the screen.
    let _ = session.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10_000 });
    session.StartCapture()?;
    Ok((pool, session))
}

pub struct DesktopCapture {
    source: Source,
    desktop: HWND,
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    item: GraphicsCaptureItem,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    frames: Arc<Mutex<Frames>>,
    /// Since when many kept rows serve nothing.
    spare_since: Option<Instant>,
    restarted: Option<Instant>,
    staging: Option<(ID3D11Texture2D, i32, i32)>,
    /// Last crop: (requested rect, source origin, pixels). A static desktop or
    /// window sends no new frames, so the same crop is served from here
    /// instead of a GPU copy + blocking readback on every tick.
    cached: Option<(RECT, RECT, Vec<u8>)>,
}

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
            request_borderless();

            let frames = Arc::new(Mutex::new(Frames {
                device: device.clone(),
                ctx: ctx.clone(),
                winrt_device,
                size: SizeInt32::default(),
                latest: None,
                view: None,
                kept: (0, 0),
                wanted: None,
                content: (0, 0),
                fresh_layer: false,
                fresh: false,
            }));
            let (pool, session) = start(&item, &frames)?;

            Ok(Self {
                source,
                desktop,
                device,
                ctx,
                item,
                pool,
                session,
                frames,
                spare_since: None,
                restarted: None,
                staging: None,
                cached: None,
            })
        }
    }

    /// The source stays where it is on screen: its rows under the glass are
    /// enough.
    fn still(&self) -> bool {
        match self.source {
            Source::Monitor(_) | Source::Desktop => true,
            Source::Window(h) => unsafe { IsZoomed(win::hwnd(h)) }.as_bool(),
        }
    }

    /// Takes a pending frame, then makes sure the rows of screen rectangle
    /// `r`, the source's top-left at `origin`, are or will be kept.
    fn follow(&mut self, r: RECT, origin: RECT) {
        let need = (r.top - origin.top, r.bottom - origin.top);
        let still = self.still();
        let (restart, shrink) = {
            let mut f = self.frames.lock();
            // Only if the capture's thread missed one.
            if let Err(e) = f.take(&self.pool) {
                log::debug!("glass: frame error: {e}");
            }
            let height = if f.content.1 > 0 {
                f.content.1 as i32
            } else {
                f.size.Height
            };
            let want = still.then(|| rows_for(need, height));
            f.wanted = want;
            if f.latest.is_none() {
                (false, None)
            } else if !covers(f.kept, need, height) {
                (true, None)
            } else {
                let spare = want.filter(|w| (f.kept.1 - f.kept.0) - (w.1 - w.0) > SPARE);
                if spare.is_none() {
                    self.spare_since = None;
                }
                let due = spare.is_some()
                    && self.spare_since.get_or_insert_with(Instant::now).elapsed() >= SHRINK_AFTER;
                (false, spare.filter(|_| due))
            }
        };
        if let Some(rows) = shrink {
            self.spare_since = None;
            if let Err(e) = self.cut(rows) {
                log::debug!("glass: cut: {e}");
            }
        }
        if restart
            && self
                .restarted
                .is_none_or(|at| at.elapsed() >= RESTART_EVERY)
        {
            self.restarted = Some(Instant::now());
            if let Err(e) = self.restart() {
                log::warn!("glass: capture restart: {e}");
            }
        }
    }

    /// Cuts the kept copy down to `rows`, which it holds: no new frame needed.
    fn cut(&mut self, rows: Rows) -> R<()> {
        // The context is not called under the frames' lock here: the capture's
        // thread may hold the device while it waits for them.
        let (old, kept) = {
            let f = self.frames.lock();
            (f.latest.clone(), f.kept)
        };
        let Some(old) = old else { return Ok(()) };
        if rows.0 < kept.0 || rows.1 > kept.1 {
            return Ok(());
        }
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { old.GetDesc(&mut desc) };
        let height = (rows.1 - rows.0) as u32;
        let Some(new) = self.frames.lock().texture(desc, desc.Width, height)? else {
            return Ok(());
        };
        let part = D3D11_BOX {
            left: 0,
            top: (rows.0 - kept.0) as u32,
            front: 0,
            right: desc.Width,
            bottom: (rows.1 - kept.0) as u32,
            back: 1,
        };
        unsafe {
            self.ctx
                .CopySubresourceRegion(&new, 0, 0, 0, 0, &old, 0, Some(&part));
        }
        let mut f = self.frames.lock();
        // A frame that arrived meanwhile is newer.
        if f.latest.as_ref() == Some(&old) && f.kept == kept {
            f.latest = Some(new);
            f.view = None;
            f.kept = rows;
            f.fresh = true;
            f.fresh_layer = true;
        }
        Ok(())
    }

    /// A new session: what is kept stays until its first frame.
    fn restart(&mut self) -> R<()> {
        let _ = self.session.Close();
        let _ = self.pool.Close();
        (self.pool, self.session) = start(&self.item, &self.frames)?;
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
        let origin = self.origin()?;
        self.follow(r, origin);
        let mut f = self.frames.lock();
        let latest = f.latest.clone()?;
        if f.view.is_none() {
            let mut v = None;
            unsafe {
                self.device
                    .CreateShaderResourceView(&latest, None, Some(&mut v))
            }
            .ok()?;
            f.view = v;
        }
        let mut d = D3D11_TEXTURE2D_DESC::default();
        unsafe { latest.GetDesc(&mut d) };
        let cw = f.content.0;
        let ch = (f.content.1 as i32).min(f.kept.1) - f.kept.0;
        if cw == 0 || ch <= 0 {
            return None;
        }
        let ch = ch as u32;
        let layer = Layer {
            srv: f.view.clone()?,
            at: (origin.left - r.left, origin.top + f.kept.0 - r.top),
            size: (cw, ch),
            uv: (cw as f32 / d.Width as f32, ch as f32 / d.Height as f32),
            blend,
        };
        Some((layer, std::mem::take(&mut f.fresh_layer)))
    }

    fn crop(&mut self, r: RECT, out: &mut Vec<u8>) -> R<bool> {
        let Some(mut origin) = self.origin() else {
            return Ok(false);
        };
        self.follow(r, origin);
        let (latest, fresh) = {
            let mut f = self.frames.lock();
            let Some(latest) = f.latest.clone() else {
                return Ok(false);
            };
            // What is read is the kept rows' copy.
            origin.top += f.kept.0;
            (latest, std::mem::take(&mut f.fresh))
        };
        if !fresh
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_rows_are_those_needed_and_some_within_the_frame() {
        assert_eq!(rows_for((900, 1000), 1080), (804, 1080));
        assert_eq!(rows_for((0, 40), 1080), (0, 136));
        // Past the frame: one row at least.
        assert_eq!(rows_for((2000, 2100), 1080), (1079, 1080));
        assert_eq!(rows_for((-500, -400), 1080), (0, 1));
    }

    #[test]
    fn a_need_is_covered_as_far_as_the_frame_goes() {
        assert!(covers((804, 1080), (900, 1000), 1080));
        assert!(covers((804, 1080), (900, 1200), 1080));
        assert!(!covers((804, 1080), (700, 1000), 1080));
        assert!(covers((0, 1), (-50, 0), 1080));
    }
}
