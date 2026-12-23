// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The one Direct3D 11 device the glass panes and the genie draw with: each
//! device costs the process its own driver heaps, so they share it. (GPUI
//! makes its own, out of reach.)

use std::sync::{Arc, Mutex, PoisonError, Weak};

use windows::Win32::Foundation::{CloseHandle, HANDLE, HMODULE};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
    ID3D11DeviceContext, ID3D11Multithread,
};
use windows::Win32::Graphics::Dxgi::{IDXGIDevice3, IDXGISwapChain1, IDXGISwapChain2};
use windows::Win32::System::Threading::WaitForSingleObjectEx;
use windows::core::{Error, Interface, Result};

/// The device and its immediate context. The context's state is one for every
/// thread: draw with it under `lock`.
pub struct Gpu {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    guard: ID3D11Multithread,
}

// SAFETY: a D3D11 device is free-threaded, and the immediate context is
// protected (`SetMultithreadProtected`); sequences of calls take `lock`.
unsafe impl Send for Gpu {}
// SAFETY: as above.
unsafe impl Sync for Gpu {}

/// The context is this thread's until dropped.
pub struct Held<'a>(&'a ID3D11Multithread);

impl Drop for Held<'_> {
    fn drop(&mut self) {
        // SAFETY: entered by the `lock` that made this.
        unsafe { self.0.Leave() };
    }
}

impl Gpu {
    pub fn device(&self) -> &ID3D11Device {
        &self.device
    }

    pub fn context(&self) -> &ID3D11DeviceContext {
        &self.ctx
    }

    /// Keeps the context to this thread, for calls that set its state and then
    /// draw, and for the present, which uses it too. Wait for the frame queue
    /// before taking it, not under it.
    pub fn lock(&self) -> Held<'_> {
        // SAFETY: the interface is alive as long as `self`.
        unsafe { self.guard.Enter() };
        Held(&self.guard)
    }

    /// Gives the driver's spare memory back. To call once what was drawn with
    /// is released: the next frame allocates it again.
    pub fn trim(&self) {
        let _held = self.lock();
        // SAFETY: under the lock: no other thread's state is cleared mid-draw.
        unsafe {
            self.ctx.ClearState();
            self.ctx.Flush();
            if let Ok(device) = self.device.cast::<IDXGIDevice3>() {
                device.Trim();
            }
        }
    }

    fn create() -> Result<Self> {
        // SAFETY: the out parameters live through the call.
        unsafe {
            let (mut device, mut ctx) = (None, None);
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
            let device: ID3D11Device = device.ok_or_else(Error::empty)?;
            let ctx: ID3D11DeviceContext = ctx.ok_or_else(Error::empty)?;
            // The captures use it from their own threads too.
            let guard: ID3D11Multithread = ctx.cast()?;
            let _ = guard.SetMultithreadProtected(true);
            Ok(Self { device, ctx, guard })
        }
    }

    fn lost(&self) -> bool {
        // SAFETY: a read-only query.
        unsafe { self.device.GetDeviceRemovedReason() }.is_err()
    }
}

/// A swap chain's own queue of one frame. A device shared by several swap
/// chains must not share its frame latency too, or one window's present would
/// wait for another's. The chain is made (and resized) with
/// `DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT`.
pub struct FrameQueue(HANDLE);

impl FrameQueue {
    pub fn new(chain: &IDXGISwapChain1) -> Result<Self> {
        // SAFETY: the chain is alive; the handle is ours to close.
        unsafe {
            let chain: IDXGISwapChain2 = chain.cast()?;
            chain.SetMaximumFrameLatency(1)?;
            Ok(Self(chain.GetFrameLatencyWaitableObject()))
        }
    }

    /// Waits for room for one more frame: once before each present.
    pub fn wait(&self) {
        // SAFETY: the handle lives as long as `self`. Bounded: a screen that
        // went to sleep must not stop the thread.
        let _ = unsafe { WaitForSingleObjectEx(self.0, 100, false) };
    }
}

impl Drop for FrameQueue {
    fn drop(&mut self) {
        // SAFETY: closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The shared device: made by the first to ask, freed when the last lets go,
/// made again after it was lost.
pub fn shared() -> Result<Arc<Gpu>> {
    static SHARED: Mutex<Weak<Gpu>> = Mutex::new(Weak::new());
    let mut shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(gpu) = shared.upgrade().filter(|g| !g.lost()) {
        return Ok(gpu);
    }
    let gpu = Arc::new(Gpu::create()?);
    *shared = Arc::downgrade(&gpu);
    Ok(gpu)
}
