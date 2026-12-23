// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Native Clear Glass: the glass drawn by Rust, on the GPU, into the
//! DirectComposition visual of the glass window (`window.rs`).
//!
//! The visual is the root of a window of its own, placed right under the
//! GPUI dock window (which owns its own DirectComposition target, the reason
//! the glass cannot share that window any more), and the scene comes from
//! GPUI's layout: surfaces (logical px of the dock
//! window) and a `Slide` evaluated at the next vblank, the same clock the UI
//! uses, so the glass and the pill move in the same frame.
//!
//! The shader is in `shaders/glass.hlsl`. The swap chain covers the window's client area and
//! never moves; the desktop texture (the capture rectangle: the glass bounds
//! plus the refraction margin) is placed in it by the shader (`tex_origin`),
//! so a new capture rectangle and the glass drawn for it show in one present.
//!
//! Capture on the GPU: the capture backends open their WGC sessions on this
//! renderer's device, and `compose` stacks their frames (desktop, then each
//! window under the dock, blended) into the desktop texture with a blit
//! shader. No readback, no CPU diff, no upload: the CPU only decides what to
//! draw. `upload` (frames from the CPU) stays for the GDI backend and for
//! `GLINT_GLASS_GPU=0`.

use std::mem::size_of;
use std::sync::Arc;

use crate::capture::wgc::Layer;
use crate::scene;
use crate::shaders::{self, BLIT_PS, BLIT_VS, BLUR_PS, BLUR_VS, GLASS_VS};
use crate::uniforms::*;
use glint_platform::gpu::{self, FrameQueue, Gpu};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT,
    DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter, IDXGIDevice, IDXGIFactory2, IDXGISwapChain1,
};
use windows::core::Interface;

/// The swap chain, its target, its size and its queue.
struct Swap {
    chain: IDXGISwapChain1,
    rtv: ID3D11RenderTargetView,
    size: (u32, u32),
    queue: FrameQueue,
}

const SWAP_FLAGS: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;

struct Desktop {
    tex: ID3D11Texture2D,
    srv: ID3D11ShaderResourceView,
    rtv: ID3D11RenderTargetView,
    size: (u32, u32),
}

/// The blit pipeline of `compose`.
struct Blit {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    /// Point sampling: frames land pixel for pixel.
    sampler: ID3D11SamplerState,
}

/// The frost: the desktop texture blurred, by two passes (horizontal into
/// `tmp`, vertical into `out`), in half floats: a blur of 8 bits shows bands.
struct Frost {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    /// Linear, clamped: bilinear filtering weights the pairs of taps.
    sampler: ID3D11SamplerState,
    tmp: Option<Layer2>,
    out: Option<Layer2>,
    /// What `out` was made from: the desktop's generation, the blur, the size.
    made: Option<(u64, u32, (u32, u32))>,
}

/// A texture drawn into and read from.
struct Layer2 {
    srv: ID3D11ShaderResourceView,
    rtv: ID3D11RenderTargetView,
    size: (u32, u32),
}

pub struct Renderer {
    /// Shared with the other pane and the genie.
    gpu: Arc<Gpu>,
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    factory: IDXGIFactory2,
    dcomp: IDCompositionDevice,
    target: IDCompositionTarget,
    visual: IDCompositionVisual,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cbuf: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    desktop: Option<Desktop>,
    /// Counts the desktop's changes: the frost is made again when it moves.
    generation: u64,
    blit: Blit,
    frost: Frost,
    swap: Option<Swap>,
    /// The visual's content was committed, and whether it shows (not hidden).
    committed: bool,
    shown: bool,
    hwnd: HWND,
}

fn err(what: &str) -> impl Fn(windows::core::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

impl Renderer {
    /// Everything for one window. Fails (and the page keeps its WebGPU glass)
    /// when there is no D3D11 device, no DirectComposition, or the shader
    /// does not compile.
    pub fn new(hwnd: HWND) -> Result<Self, String> {
        if hwnd.0.is_null() {
            return Err("no dock window yet".into());
        }
        unsafe {
            let gpu = gpu::shared().map_err(err("D3D11 device"))?;
            let (device, ctx) = (gpu.device().clone(), gpu.context().clone());
            let dxgi: IDXGIDevice = device.cast().map_err(err("DXGI device"))?;
            let adapter: IDXGIAdapter = dxgi.GetAdapter().map_err(err("DXGI adapter"))?;
            let factory: IDXGIFactory2 = adapter.GetParent().map_err(err("DXGI factory"))?;

            let dcomp: IDCompositionDevice =
                DCompositionCreateDevice(&dxgi).map_err(err("DirectComposition"))?;
            // The glass window is ours alone: one target, the whole client area.
            let target = dcomp
                .CreateTargetForHwnd(hwnd, false)
                .map_err(err("composition target"))?;
            let visual = dcomp.CreateVisual().map_err(err("composition visual"))?;
            target.SetRoot(&visual).map_err(err("composition root"))?;
            dcomp.Commit().map_err(err("composition commit"))?;

            let mut vs = None;
            device
                .CreateVertexShader(GLASS_VS, None, Some(&mut vs))
                .map_err(err("vertex shader"))?;
            let mut ps = None;
            device
                .CreatePixelShader(shaders::glass_ps(), None, Some(&mut ps))
                .map_err(err("pixel shader"))?;

            let mut cbuf = None;
            device
                .CreateBuffer(
                    &D3D11_BUFFER_DESC {
                        ByteWidth: size_of::<Uniforms>() as u32,
                        Usage: D3D11_USAGE_DEFAULT,
                        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                        ..Default::default()
                    },
                    None,
                    Some(&mut cbuf),
                )
                .map_err(err("constant buffer"))?;

            let mut sampler = None;
            device
                .CreateSamplerState(
                    &D3D11_SAMPLER_DESC {
                        Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                        AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                        AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                        AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                        MaxLOD: f32::MAX,
                        ..Default::default()
                    },
                    Some(&mut sampler),
                )
                .map_err(err("sampler"))?;

            // Premultiplied "over": surfaces that overlap blend like the page's canvases did.
            let mut bd = D3D11_BLEND_DESC::default();
            bd.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut blend = None;
            device
                .CreateBlendState(&bd, Some(&mut blend))
                .map_err(err("blend state"))?;

            let mut raster = None;
            device
                .CreateRasterizerState(
                    &D3D11_RASTERIZER_DESC {
                        FillMode: D3D11_FILL_SOLID,
                        CullMode: D3D11_CULL_NONE,
                        ScissorEnable: true.into(),
                        DepthClipEnable: true.into(),
                        ..Default::default()
                    },
                    Some(&mut raster),
                )
                .map_err(err("rasterizer state"))?;

            let blit = {
                let (mut vs, mut ps, mut cbuf, mut sampler) = (None, None, None, None);
                device
                    .CreateVertexShader(BLIT_VS, None, Some(&mut vs))
                    .map_err(err("blit vertex shader"))?;
                device
                    .CreatePixelShader(BLIT_PS, None, Some(&mut ps))
                    .map_err(err("blit pixel shader"))?;
                device
                    .CreateBuffer(
                        &D3D11_BUFFER_DESC {
                            ByteWidth: 32,
                            Usage: D3D11_USAGE_DEFAULT,
                            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                            ..Default::default()
                        },
                        None,
                        Some(&mut cbuf),
                    )
                    .map_err(err("blit constants"))?;
                device
                    .CreateSamplerState(
                        &D3D11_SAMPLER_DESC {
                            Filter: D3D11_FILTER_MIN_MAG_MIP_POINT,
                            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                            MaxLOD: f32::MAX,
                            ..Default::default()
                        },
                        Some(&mut sampler),
                    )
                    .map_err(err("blit sampler"))?;
                Blit {
                    vs: vs.ok_or("blit vertex shader: none")?,
                    ps: ps.ok_or("blit pixel shader: none")?,
                    cbuf: cbuf.ok_or("blit constants: none")?,
                    sampler: sampler.ok_or("blit sampler: none")?,
                }
            };

            let frost = {
                let (mut vs, mut ps, mut cbuf, mut sampler) = (None, None, None, None);
                device
                    .CreateVertexShader(BLUR_VS, None, Some(&mut vs))
                    .map_err(err("blur vertex shader"))?;
                device
                    .CreatePixelShader(BLUR_PS, None, Some(&mut ps))
                    .map_err(err("blur pixel shader"))?;
                device
                    .CreateBuffer(
                        &D3D11_BUFFER_DESC {
                            ByteWidth: 16,
                            Usage: D3D11_USAGE_DEFAULT,
                            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                            ..Default::default()
                        },
                        None,
                        Some(&mut cbuf),
                    )
                    .map_err(err("blur constants"))?;
                device
                    .CreateSamplerState(
                        &D3D11_SAMPLER_DESC {
                            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                            MaxLOD: f32::MAX,
                            ..Default::default()
                        },
                        Some(&mut sampler),
                    )
                    .map_err(err("blur sampler"))?;
                Frost {
                    vs: vs.ok_or("blur vertex shader: none")?,
                    ps: ps.ok_or("blur pixel shader: none")?,
                    cbuf: cbuf.ok_or("blur constants: none")?,
                    sampler: sampler.ok_or("blur sampler: none")?,
                    tmp: None,
                    out: None,
                    made: None,
                }
            };

            Ok(Self {
                gpu,
                device,
                ctx,
                factory,
                dcomp,
                target,
                visual,
                vs: vs.ok_or("vertex shader: none")?,
                ps: ps.ok_or("pixel shader: none")?,
                cbuf: cbuf.ok_or("constant buffer: none")?,
                sampler: sampler.ok_or("sampler: none")?,
                blend: blend.ok_or("blend state: none")?,
                raster: raster.ok_or("rasterizer state: none")?,
                desktop: None,
                generation: 0,
                blit,
                frost,
                swap: None,
                committed: false,
                shown: false,
                hwnd,
            })
        }
    }

    /// Puts the changed part (`px`, `py`, `pw`, `ph`) of a captured BGRA
    /// image (`w` x `h`, top-down) into the desktop texture, as captured: no
    /// conversion, no copy beyond the driver's. A new size makes a new texture
    /// and must come with the whole image.
    pub fn upload(
        &mut self,
        buf: &[u8],
        w: u32,
        h: u32,
        part: (usize, usize, usize, usize),
    ) -> Result<(), String> {
        self.ensure_desktop((w, h))?;
        self.generation += 1;
        let Some(d) = &self.desktop else {
            return Ok(());
        };
        let (px, py, pw, ph) = part;
        if pw == 0 || ph == 0 {
            return Ok(());
        }
        let row = w as usize * 4;
        let start = py * row + px * 4;
        if buf.len() < start + (ph - 1) * row + pw * 4 {
            return Err("capture shorter than its size".into());
        }
        let bx = D3D11_BOX {
            left: px as u32,
            top: py as u32,
            front: 0,
            right: (px + pw) as u32,
            bottom: (py + ph) as u32,
            back: 1,
        };
        unsafe {
            self.ctx.UpdateSubresource(
                &d.tex,
                0,
                Some(&bx),
                buf[start..].as_ptr() as *const _,
                row as u32,
                0,
            )
        };
        Ok(())
    }

    /// The device the capture sessions must use for `compose`.
    pub fn device(&self) -> &ID3D11Device {
        &self.device
    }

    fn ensure_desktop(&mut self, size: (u32, u32)) -> Result<(), String> {
        if self.desktop.as_ref().is_some_and(|d| d.size == size) {
            return Ok(());
        }
        self.desktop = None;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            ..Default::default()
        };
        unsafe {
            let mut tex = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut tex))
                .map_err(err("desktop texture"))?;
            let tex: ID3D11Texture2D = tex.ok_or("desktop texture: none")?;
            let (mut srv, mut rtv) = (None, None);
            self.device
                .CreateShaderResourceView(&tex, None, Some(&mut srv))
                .map_err(err("desktop view"))?;
            self.device
                .CreateRenderTargetView(&tex, None, Some(&mut rtv))
                .map_err(err("desktop target"))?;
            self.desktop = Some(Desktop {
                tex,
                srv: srv.ok_or("desktop view: none")?,
                rtv: rtv.ok_or("desktop target: none")?,
                size,
            });
        }
        Ok(())
    }

    /// Draws the capture `layers` (bottom first) into the desktop texture,
    /// `size` px: the same picture `upload` gets from the CPU, without the
    /// pixels ever leaving the GPU.
    pub fn compose(&mut self, size: (u32, u32), layers: &[Layer]) -> Result<(), String> {
        self.ensure_desktop(size)?;
        self.generation += 1;
        let Some(d) = &self.desktop else {
            return Ok(());
        };
        let b = &self.blit;
        // The context's state is shared: the other pane waits its turn.
        let _held = self.gpu.lock();
        unsafe {
            let ctx = &self.ctx;
            // The desktop view may still be bound from the last render.
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.ClearRenderTargetView(&d.rtv, &[0.0, 0.0, 0.0, 0.0]);
            ctx.OMSetRenderTargets(Some(&[Some(d.rtv.clone())]), None);
            ctx.RSSetState(&self.raster);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: size.0 as f32,
                Height: size.1 as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            ctx.RSSetScissorRects(Some(&[RECT {
                left: 0,
                top: 0,
                right: size.0 as i32,
                bottom: size.1 as i32,
            }]));
            ctx.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            );
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&b.vs, None);
            ctx.PSSetShader(&b.ps, None);
            ctx.VSSetConstantBuffers(0, Some(&[Some(b.cbuf.clone())]));
            ctx.PSSetSamplers(0, Some(&[Some(b.sampler.clone())]));
            for l in layers {
                let c: [f32; 8] = [
                    l.at.0 as f32,
                    l.at.1 as f32,
                    l.size.0 as f32,
                    l.size.1 as f32,
                    size.0 as f32,
                    size.1 as f32,
                    l.uv.0,
                    l.uv.1,
                ];
                ctx.UpdateSubresource(&b.cbuf, 0, None, c.as_ptr() as *const _, 0, 0);
                ctx.OMSetBlendState(
                    if l.blend { Some(&self.blend) } else { None },
                    None,
                    0xffff_ffff,
                );
                ctx.PSSetShaderResources(0, Some(&[Some(l.srv.clone())]));
                ctx.Draw(4, 0);
            }
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(None, None);
        }
        Ok(())
    }

    /// A half-float texture to draw the blur into and read it from.
    fn layer(&self, size: (u32, u32)) -> Result<Layer2, String> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R16G16B16A16_FLOAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            ..Default::default()
        };
        unsafe {
            let mut tex = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut tex))
                .map_err(err("frost texture"))?;
            let tex: ID3D11Texture2D = tex.ok_or("frost texture: none")?;
            let (mut srv, mut rtv) = (None, None);
            self.device
                .CreateShaderResourceView(&tex, None, Some(&mut srv))
                .map_err(err("frost view"))?;
            self.device
                .CreateRenderTargetView(&tex, None, Some(&mut rtv))
                .map_err(err("frost target"))?;
            Ok(Layer2 {
                srv: srv.ok_or("frost view: none")?,
                rtv: rtv.ok_or("frost target: none")?,
                size,
            })
        }
    }

    /// The desktop texture blurred by a Gaussian of `sigma` device px, into
    /// `frost.out`; nothing is done while it is already that.
    fn blur(&mut self, sigma: f32) -> Result<(), String> {
        let Some((size, srv)) = self.desktop.as_ref().map(|d| (d.size, d.srv.clone())) else {
            return Ok(());
        };
        let key = (self.generation, sigma.to_bits(), size);
        if self.frost.made == Some(key) {
            return Ok(());
        }
        for slot in 0..2 {
            let kept = if slot == 0 {
                &self.frost.tmp
            } else {
                &self.frost.out
            };
            if kept.as_ref().is_none_or(|l| l.size != size) {
                let made = self.layer(size)?;
                if slot == 0 {
                    self.frost.tmp = Some(made);
                } else {
                    self.frost.out = Some(made);
                }
            }
        }
        let (Some(tmp), Some(out)) = (&self.frost.tmp, &self.frost.out) else {
            return Ok(());
        };
        // Three sigmas hold all but a thousandth of the Gaussian.
        let taps = (sigma * 3.0).ceil().clamp(1.0, 96.0);
        let f = &self.frost;
        unsafe {
            let ctx = &self.ctx;
            // The last picture's views may still be bound as inputs.
            ctx.PSSetShaderResources(0, Some(&[None, None]));
            ctx.OMSetBlendState(None, None, 0xffff_ffff);
            ctx.RSSetState(&self.raster);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: size.0 as f32,
                Height: size.1 as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            ctx.RSSetScissorRects(Some(&[RECT {
                left: 0,
                top: 0,
                right: size.0 as i32,
                bottom: size.1 as i32,
            }]));
            ctx.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&f.vs, None);
            ctx.PSSetShader(&f.ps, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(f.cbuf.clone())]));
            ctx.PSSetSamplers(0, Some(&[Some(f.sampler.clone())]));
            let passes = [
                (&srv, &tmp.rtv, [1.0 / size.0 as f32, 0.0]),
                (&tmp.srv, &out.rtv, [0.0, 1.0 / size.1 as f32]),
            ];
            for (from, to, step) in passes {
                // The view read by the last pass may still be bound as an input.
                ctx.PSSetShaderResources(0, Some(&[None]));
                ctx.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
                let c = [step[0], step[1], sigma, taps];
                ctx.UpdateSubresource(&f.cbuf, 0, None, c.as_ptr() as *const _, 0, 0);
                ctx.PSSetShaderResources(0, Some(&[Some(from.clone())]));
                ctx.Draw(3, 0);
            }
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(None, None);
        }
        self.frost.made = Some(key);
        Ok(())
    }

    /// A swap chain the size of the window's client area. It never moves:
    /// moving the visual (a commit) and presenting new pixels are two steps
    /// DWM may show a frame apart, and while a panel opened the glass was drawn
    /// for the new capture rectangle at the old place (a flicker to the left).
    fn ensure_swap(&mut self, size: (u32, u32)) -> Result<(), String> {
        if self.swap.as_ref().is_some_and(|s| s.size == size) {
            return Ok(());
        }
        unsafe {
            if let Some(Swap {
                chain, rtv, queue, ..
            }) = self.swap.take()
            {
                drop(rtv);
                {
                    let _held = self.gpu.lock();
                    self.ctx.OMSetRenderTargets(None, None);
                    self.ctx.Flush();
                }
                chain
                    .ResizeBuffers(2, size.0, size.1, DXGI_FORMAT_UNKNOWN, SWAP_FLAGS)
                    .map_err(err("resize swap chain"))?;
                let rtv = self.rtv(&chain)?;
                self.swap = Some(Swap {
                    chain,
                    rtv,
                    size,
                    queue,
                });
                return Ok(());
            }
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
                Flags: SWAP_FLAGS.0 as u32,
                ..Default::default()
            };
            let chain = self
                .factory
                .CreateSwapChainForComposition(&self.device, &desc, None)
                .map_err(err("swap chain"))?;
            let rtv = self.rtv(&chain)?;
            let queue = FrameQueue::new(&chain).map_err(err("frame queue"))?;
            self.swap = Some(Swap {
                chain,
                rtv,
                size,
                queue,
            });
        }
        Ok(())
    }

    fn rtv(&self, swap: &IDXGISwapChain1) -> Result<ID3D11RenderTargetView, String> {
        unsafe {
            let back: ID3D11Texture2D = swap.GetBuffer(0).map_err(err("back buffer"))?;
            let mut rtv = None;
            self.device
                .CreateRenderTargetView(&back, None, Some(&mut rtv))
                .map_err(err("render target"))?;
            rtv.ok_or_else(|| "render target: none".into())
        }
    }

    /// Draws every surface over the desktop texture and presents. `origin`:
    /// where the capture (texture and swap chain) starts, client px.
    pub fn render(&mut self, origin: (i32, i32)) -> Result<(), String> {
        let Some(tex) = self.desktop.as_ref().map(|d| d.size) else {
            return Ok(());
        };
        let mut rc = RECT::default();
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetClientRect(self.hwnd, &mut rc) }
            .map_err(err("client area"))?;
        let size = (
            (rc.right - rc.left).max(1) as u32,
            (rc.bottom - rc.top).max(1) as u32,
        );
        self.ensure_swap(size)?;
        // Before the scene is read and the vblank chosen: what is drawn is
        // then what the next one shows.
        if let Some(swap) = &self.swap {
            swap.queue.wait();
        }
        let scene = scene::current().lock().clone();
        // The frost blurs the desktop once per picture, not once per surface.
        let frosted = scene
            .look
            .as_ref()
            .filter(|l| l.blur > 0.0)
            .map(|l| l.blur * scene.dpr);
        let gpu = self.gpu.clone();
        let held = gpu.lock();
        if let Some(sigma) = frosted {
            self.blur(sigma)?;
        }
        let (Some(Swap { chain, rtv, .. }), Some(desktop)) = (&self.swap, &self.desktop) else {
            return Ok(());
        };
        unsafe {
            let ctx = &self.ctx;
            ctx.ClearRenderTargetView(rtv, &[0.0, 0.0, 0.0, 0.0]);
            if let Some(look) = &scene.look {
                ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
                ctx.OMSetBlendState(&self.blend, None, 0xffff_ffff);
                ctx.RSSetState(&self.raster);
                ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                    TopLeftX: 0.0,
                    TopLeftY: 0.0,
                    Width: size.0 as f32,
                    Height: size.1 as f32,
                    MinDepth: 0.0,
                    MaxDepth: 1.0,
                }]));
                ctx.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                ctx.IASetInputLayout(None);
                ctx.VSSetShader(&self.vs, None);
                ctx.PSSetShader(&self.ps, None);
                ctx.PSSetConstantBuffers(0, Some(&[Some(self.cbuf.clone())]));
                let frost = frosted
                    .and(self.frost.out.as_ref())
                    .map_or_else(|| desktop.srv.clone(), |l| l.srv.clone());
                ctx.PSSetShaderResources(0, Some(&[Some(desktop.srv.clone()), Some(frost)]));
                ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
                // Where the pill will be when this frame is on screen: the UI
                // evaluates the same slide for the same vblank.
                let at = glint_platform::frame_clock::next_vblank();
                let dy = scene.slide.at(at);
                for f in &scene.surfaces {
                    let s = &f.at(at, dy);
                    let Some((u, clip)) = uniforms(
                        s,
                        f.shoulder,
                        &f.shadow,
                        &scene,
                        look,
                        size,
                        tex,
                        (origin.0 as f32, origin.1 as f32),
                    ) else {
                        continue;
                    };
                    ctx.UpdateSubresource(&self.cbuf, 0, None, u.as_ptr() as *const _, 0, 0);
                    ctx.RSSetScissorRects(Some(&[clip]));
                    ctx.Draw(3, 0);
                }
            }
            // A present uses the context too: under the lock. It does not
            // block, the queue has room (`wait`).
            chain
                .Present(1, DXGI_PRESENT(0))
                .ok()
                .map_err(err("present"))?;
            drop(held);
            if !self.committed || !self.shown {
                // Once (and after a hide): the visual stays at 0, 0 for good.
                self.visual
                    .SetContent(chain)
                    .map_err(err("visual content"))?;
                self.dcomp.Commit().map_err(err("composition commit"))?;
                self.shown = true;
                self.committed = true;
            }
        }
        Ok(())
    }

    /// Nothing to show (dock hidden): the visual goes empty.
    pub fn hide(&mut self) {
        if !self.shown {
            return;
        }
        unsafe {
            let _ = self.visual.SetContent(None::<&windows::core::IUnknown>);
            let _ = self.dcomp.Commit();
        }
        self.shown = false;
    }

    /// The dock stayed away: the textures and the swap chain go, and the
    /// driver's spare memory with them. The next frame makes them again.
    pub fn release(&mut self) {
        self.hide();
        self.desktop = None;
        self.frost.tmp = None;
        self.frost.out = None;
        self.frost.made = None;
        self.swap = None;
        self.committed = false;
        self.gpu.trim();
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // Leave the window as it was: no visual tree behind the page.
        unsafe {
            let _ = self.visual.SetContent(None::<&windows::core::IUnknown>);
            let _ = self.target.SetRoot(None::<&IDCompositionVisual>);
            let _ = self.dcomp.Commit();
        }
    }
}
