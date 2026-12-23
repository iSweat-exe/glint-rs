// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The window the genie is drawn in: transparent, over everything, shown only
//! while an animation runs. Direct3D draws into a composition swap chain and
//! each frame waits for the screen's refresh, whatever its rate.

use std::time::{Duration, Instant};

use std::sync::Arc;

use glint_geometry::genie::Edges;
use glint_platform::gpu::{self, FrameQueue, Gpu};
use glint_platform::monitor_at;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_VERTEX_BUFFER, D3D11_BUFFER_DESC, D3D11_CPU_ACCESS_WRITE, D3D11_FILTER_ANISOTROPIC,
    D3D11_INPUT_ELEMENT_DESC, D3D11_INPUT_PER_VERTEX_DATA, D3D11_MAP_WRITE_DISCARD,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SAMPLER_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DYNAMIC,
    D3D11_VIEWPORT, ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext,
    ID3D11InputLayout, ID3D11PixelShader, ID3D11RasterizerState, ID3D11RenderTargetView,
    ID3D11SamplerState, ID3D11Texture2D, ID3D11VertexShader,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R32G32_FLOAT,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter, IDXGIDevice, IDXGIFactory2, IDXGISwapChain1,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOPMOST, LWA_ALPHA, RegisterClassW,
    SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, Interface, PCSTR, Result, s, w};

use crate::capture::Picture;
use crate::mesh::{self, Scene, VERTICES, Vertex};

const VS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/genie_vs.cso"));
const PS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/genie_ps.cso"));

/// The real window shows under the last frame of a restore for this long.
const SETTLE: Duration = Duration::from_millis(160);

/// An animation, in screen px.
pub(crate) struct Flight {
    pub window: RECT,
    pub slot: RECT,
    pub top: bool,
    /// The window to stay under (0: none).
    pub under: isize,
}

pub(crate) struct Overlay {
    /// Shared with the glass.
    gpu: Arc<Gpu>,
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    sampler: ID3D11SamplerState,
    vertices: ID3D11Buffer,
    hwnd: HWND,
    dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    visual: IDCompositionVisual,
    /// The chain, its target, its size and its queue: only while a flight runs.
    swap: Option<(
        IDXGISwapChain1,
        ID3D11RenderTargetView,
        (u32, u32),
        FrameQueue,
    )>,
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

fn edges(r: RECT) -> Edges {
    Edges {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}

/// The screens of the window and of the slot, without their top row: a window
/// over a whole screen reads to Windows as a full screen app.
fn area(flight: &Flight) -> RECT {
    let monitor =
        |r: RECT| monitor_at((r.left + r.right) / 2, (r.top + r.bottom) / 2).map_or(r, |m| m.rect);
    let (a, b) = (monitor(flight.window), monitor(flight.slot));
    RECT {
        left: a.left.min(b.left),
        top: a.top.min(b.top) + 1,
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

impl Overlay {
    pub(crate) fn new() -> Result<Self> {
        unsafe {
            let gpu = gpu::shared()?;
            let (device, ctx) = (gpu.device().clone(), gpu.context().clone());

            let mut vs = None;
            device.CreateVertexShader(VS, None, Some(&mut vs))?;
            let mut ps = None;
            device.CreatePixelShader(PS, None, Some(&mut ps))?;
            let element = |name: PCSTR, offset: u32| D3D11_INPUT_ELEMENT_DESC {
                SemanticName: name,
                SemanticIndex: 0,
                Format: DXGI_FORMAT_R32G32_FLOAT,
                InputSlot: 0,
                AlignedByteOffset: offset,
                InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                InstanceDataStepRate: 0,
            };
            let mut layout = None;
            device.CreateInputLayout(
                &[element(s!("POSITION"), 0), element(s!("TEXCOORD"), 8)],
                VS,
                Some(&mut layout),
            )?;
            let mut sampler = None;
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_ANISOTROPIC,
                    MaxAnisotropy: 8,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    MaxLOD: f32::MAX,
                    ..Default::default()
                },
                Some(&mut sampler),
            )?;
            let mut vertices = None;
            device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: (VERTICES * size_of::<Vertex>()) as u32,
                    Usage: D3D11_USAGE_DYNAMIC,
                    BindFlags: D3D11_BIND_VERTEX_BUFFER.0 as u32,
                    CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut vertices),
            )?;

            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSW {
                lpszClassName: w!("GlintGenie"),
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                ..Default::default()
            };
            // Registered already after a lost device: the window is made anyway.
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_NOREDIRECTIONBITMAP,
                w!("GlintGenie"),
                w!(""),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            // Layered and transparent: clicks go through.
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);

            let dxgi: IDXGIDevice = device.cast()?;
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let target = dcomp.CreateTargetForHwnd(hwnd, true)?;
            let visual = dcomp.CreateVisual()?;
            target.SetRoot(&visual)?;
            dcomp.Commit()?;
            Ok(Self {
                vs: vs.ok_or_else(Error::empty)?,
                ps: ps.ok_or_else(Error::empty)?,
                layout: layout.ok_or_else(Error::empty)?,
                sampler: sampler.ok_or_else(Error::empty)?,
                vertices: vertices.ok_or_else(Error::empty)?,
                gpu,
                device,
                ctx,
                hwnd,
                dcomp,
                _target: target,
                visual,
                swap: None,
            })
        }
    }

    pub(crate) fn device(&self) -> &ID3D11Device {
        &self.device
    }

    fn resize(&mut self, size: (u32, u32)) -> Result<()> {
        if self.swap.as_ref().is_some_and(|s| s.2 == size) {
            return Ok(());
        }
        self.swap = None;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
            ..Default::default()
        };
        unsafe {
            let dxgi: IDXGIDevice = self.device.cast()?;
            let adapter: IDXGIAdapter = dxgi.GetAdapter()?;
            let factory: IDXGIFactory2 = adapter.GetParent()?;
            let swap = factory.CreateSwapChainForComposition(&self.device, &desc, None)?;
            let back: ID3D11Texture2D = swap.GetBuffer(0)?;
            let mut rtv = None;
            self.device
                .CreateRenderTargetView(&back, None, Some(&mut rtv))?;
            self.visual.SetContent(&swap)?;
            self.dcomp.Commit()?;
            let queue = FrameQueue::new(&swap)?;
            self.swap = Some((swap, rtv.ok_or_else(Error::empty)?, size, queue));
        }
        Ok(())
    }

    /// Frees the screen-sized swap chain: the next flight makes its own.
    fn release(&mut self) {
        if self.swap.take().is_none() {
            return;
        }
        unsafe {
            let _ = self.visual.SetContent(None::<&windows::core::IUnknown>);
            let _ = self.dcomp.Commit();
        }
        self.gpu.trim();
    }

    /// Clears, draws `mesh` and shows it at the next refresh.
    fn draw(&self, mesh: &[Vertex], picture: &Picture) -> Result<()> {
        let Some((swap, rtv, size, queue)) = &self.swap else {
            return Ok(());
        };
        queue.wait();
        // The context's state is shared with the glass.
        let _held = self.gpu.lock();
        unsafe {
            let ctx = &self.ctx;
            ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            ctx.ClearRenderTargetView(rtv, &[0.0; 4]);
            if !mesh.is_empty() {
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(
                    &self.vertices,
                    0,
                    D3D11_MAP_WRITE_DISCARD,
                    0,
                    Some(&mut mapped),
                )?;
                std::ptr::copy_nonoverlapping(
                    mesh.as_ptr(),
                    mapped.pData.cast::<Vertex>(),
                    mesh.len().min(VERTICES),
                );
                ctx.Unmap(&self.vertices, 0);
                ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                    Width: size.0 as f32,
                    Height: size.1 as f32,
                    MaxDepth: 1.0,
                    ..Default::default()
                }]));
                // The glass draws on this context too: its clipping and its
                // blending are not the genie's.
                ctx.RSSetState(None::<&ID3D11RasterizerState>);
                ctx.OMSetBlendState(None::<&ID3D11BlendState>, None, 0xffff_ffff);
                let stride = size_of::<Vertex>() as u32;
                let offset = 0u32;
                ctx.IASetInputLayout(&self.layout);
                ctx.IASetVertexBuffers(
                    0,
                    1,
                    Some(&Some(self.vertices.clone())),
                    Some(&stride),
                    Some(&offset),
                );
                ctx.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                ctx.VSSetShader(&self.vs, None);
                ctx.PSSetShader(&self.ps, None);
                ctx.PSSetShaderResources(0, Some(&[Some(picture.srv.clone())]));
                ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
                ctx.Draw(mesh.len().min(VERTICES) as u32, 0);
                ctx.PSSetShaderResources(0, Some(&[None]));
            }
            ctx.OMSetRenderTargets(None, None);
            // Under the lock too: a present uses the context. It does not
            // block, the queue has room.
            swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }

    /// Puts the first frame of an animation on screen, to the dock or
    /// (`back`) from it.
    pub(crate) fn open(&mut self, picture: &Picture, flight: &Flight, back: bool) -> Result<Scene> {
        let area = area(flight);
        let size = (
            (area.right - area.left).max(1) as u32,
            (area.bottom - area.top).max(1) as u32,
        );
        self.resize(size)?;
        let scene = Scene {
            window: edges(flight.window),
            slot: edges(flight.slot),
            area: edges(area),
            top: flight.top,
            uv: picture.uv,
        };
        let mut mesh = Vec::with_capacity(VERTICES);
        mesh::build(&scene, if back { 1.0 } else { 0.0 }, &mut mesh);
        self.draw(&mesh, picture)?;
        // Right under the dock's window: over its glass, under its icons.
        let after = match flight.under {
            0 => HWND_TOPMOST,
            dock => HWND(dock as *mut _),
        };
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(after),
                area.left,
                area.top,
                size.0 as i32,
                size.1 as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
            // The frame is composed before anything under it goes.
            let _ = DwmFlush();
        }
        Ok(scene)
    }

    /// Runs what `open` began; `arrived` runs under the last frame of a way
    /// back.
    pub(crate) fn run(
        &mut self,
        picture: &Picture,
        scene: &Scene,
        duration: Duration,
        back: bool,
        arrived: impl FnOnce(),
    ) -> Result<()> {
        let at = |x: f32| if back { 1.0 - x } else { x };
        let mut mesh = Vec::with_capacity(VERTICES);
        let start = Instant::now();
        loop {
            let x = (start.elapsed().as_secs_f32() / duration.as_secs_f32().max(0.001)).min(1.0);
            mesh::build(scene, at(x), &mut mesh);
            self.draw(&mesh, picture)?;
            if x >= 1.0 {
                break;
            }
        }
        if back {
            arrived();
            std::thread::sleep(SETTLE);
        }
        // Left empty: the next flight must not start on this one's last frame.
        self.draw(&[], picture)?;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.release();
        Ok(())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
