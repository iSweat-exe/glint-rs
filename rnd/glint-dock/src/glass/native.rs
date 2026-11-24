//! Native Clear Glass: the glass drawn by Rust, on the GPU, into the
//! DirectComposition visual of the glass window (`window.rs`).
//!
//! Copied from the Tauri app (src-tauri/src/glass/native.rs). What changed:
//! the visual is the root of a window of its own, placed right under the
//! GPUI dock window (which owns its own DirectComposition target, the reason
//! the glass cannot share that window any more), and the scene comes from
//! GPUI's layout instead of the page: surfaces (logical px of the dock
//! window) and a `Slide` evaluated at the next vblank, the same clock the UI
//! uses, so the glass and the pill move in the same frame.
//!
//! The shader is GLASS_WGSL (src/glass/shader.ts) ported to HLSL: same
//! uniforms, same optics. The swap chain covers the window's client area and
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

use parking_lot::Mutex;

use super::wgc::Layer;
use crate::slide::{Grow, Shape, Slide};
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
    DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter, IDXGIDevice,
    IDXGIFactory2, IDXGISwapChain1,
};
use windows::core::{Interface, PCSTR, s};

// ---------------------------------------------------------------- scene (what the page says)

/// One glass surface: a shape of the dock (logical px of the dock window)
/// at rest, and how it moves. The motion is evaluated here, at render time,
/// for the next vblank: the UI evaluates the same for the same vblank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub shape: Shape,
    /// Opening / closing (menus, panels).
    pub grow: Option<Grow>,
    /// Moves with the dock's slide (the pill does; nothing else is open then).
    pub slides: bool,
    /// Drawn around the surface, outside it only (never under the glass).
    pub shadow: Shadow,
}

/// A drop shadow, as CSS `box-shadow: 0 y blur rgba(0, 0, 0, alpha)`, logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub y: f32,
    pub blur: f32,
    pub alpha: f32,
}

impl Shadow {
    pub const NONE: Shadow = Shadow {
        y: 0.0,
        blur: 0.0,
        alpha: 0.0,
    };

    /// How far it reaches past the shape (logical px).
    pub fn reach(&self) -> f32 {
        if self.alpha <= 0.0 {
            0.0
        } else {
            1.5 * self.blur + self.y.abs()
        }
    }
}

impl Surface {
    /// Where the surface is at `t`, the dock sliding by `dy`.
    pub fn at(&self, t: std::time::Instant, dy: f32) -> Shape {
        let mut s = self.grow.map_or(self.shape, |g| g.apply(self.shape, t));
        if self.slides {
            s.y += dy;
        }
        s
    }
}

/// The glass look, the uniforms `gpu.ts` computes from `GlassLook` (see `look.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub bezel: f32,
    pub refraction: f32,
    pub dispersion: f32,
    pub blur: f32,
    pub specular_opacity: f32,
    pub specular_saturation: f32,
    pub light_angle: f32,
    /// 128 samples of the displacement across the bezel (CSS px), `displacementProfile`.
    pub profile: Vec<f32>,
}

#[derive(Clone)]
struct Scene {
    surfaces: Vec<Surface>,
    dpr: f32,
    look: Option<Look>,
    /// Vertical offset of every surface over time (the dock sliding away).
    slide: Slide,
    /// Bumped on every change: the renderer redraws when it moved.
    version: u64,
}

static SCENE: Mutex<Scene> = Mutex::new(Scene {
    surfaces: Vec::new(),
    dpr: 1.0,
    look: None,
    slide: Slide::still(0.0),
    version: 0,
});

pub fn set_surfaces(surfaces: Vec<Surface>, dpr: f32) {
    let mut s = SCENE.lock();
    if s.surfaces == surfaces && s.dpr == dpr {
        return;
    }
    if s.surfaces.len() != surfaces.len() {
        log::debug!(
            "glass: native surfaces {} -> {}",
            s.surfaces.len(),
            surfaces.len()
        );
    }
    s.surfaces = surfaces;
    s.dpr = if dpr.is_finite() && dpr > 0.0 {
        dpr
    } else {
        1.0
    };
    s.version += 1;
    drop(s);
    super::poke();
}

pub fn set_look(look: Look) {
    let mut s = SCENE.lock();
    if s.look.as_ref() == Some(&look) {
        return;
    }
    s.look = Some(look);
    s.version += 1;
    drop(s);
    super::poke();
}

/// The dock starts sliding (or stops): same `Slide` as the UI's.
pub fn set_slide(slide: Slide) {
    let mut s = SCENE.lock();
    if s.slide == slide {
        return;
    }
    s.slide = slide;
    s.version += 1;
    drop(s);
    super::poke();
}

/// A slide or a grow is under way: the worker renders every vblank until it ends.
pub fn animating(at: std::time::Instant) -> bool {
    let s = SCENE.lock();
    !s.slide.done(at)
        || s.surfaces
            .iter()
            .any(|f| f.grow.is_some_and(|g| !g.done(at)))
}

/// What the capture must cover: every surface at rest (and the room a grow
/// nudges it by), logical px of the dock window; `None` with no surface.
/// Surfaces that slide reach down to the window's bottom: the caller extends.
/// What `bounds` returns: the box (left, top, right, bottom), whether
/// anything in it slides, and the scale the box is in.
pub type Bounds = ((f32, f32, f32, f32), bool, f32);

pub fn bounds() -> Option<Bounds> {
    let s = SCENE.lock();
    let mut out: Option<(f32, f32, f32, f32)> = None;
    let mut slides = false;
    for f in &s.surfaces {
        let nudge = f.grow.map_or(0.0, |g| g.nudge.max(0.0));
        let (l, t, r, b) = (
            f.shape.x,
            f.shape.y,
            f.shape.x + f.shape.w,
            f.shape.y + f.shape.h + nudge,
        );
        out = Some(out.map_or((l, t, r, b), |o| {
            (o.0.min(l), o.1.min(t), o.2.max(r), o.3.max(b))
        }));
        slides |= f.slides;
    }
    out.map(|o| (o, slides, s.dpr))
}

pub fn surface_count() -> usize {
    SCENE.lock().surfaces.len()
}

pub fn scene_version() -> u64 {
    SCENE.lock().version
}

// ---------------------------------------------------------------- uniforms

/// 24 floats of fields (6 rows of float4), then 128 profile floats: 608 bytes.
const FIELDS: usize = 24;
const PROFILE: usize = 128;
type Uniforms = [f32; FIELDS + PROFILE];

/// The uniforms of one surface, laid out as the HLSL `cbuffer U`. The swap
/// chain covers the window's client area (`target` px, at 0, 0); the desktop
/// texture (`tex` px) starts at `tex_origin` in it.
fn uniforms(
    s: &Shape,
    shadow: &Shadow,
    scene: &Scene,
    look: &Look,
    target: (u32, u32),
    tex: (u32, u32),
    tex_origin: (f32, f32),
) -> Option<(Uniforms, RECT)> {
    let dpr = scene.dpr;
    let (x, y, w, h) = (s.x * dpr, s.y * dpr, s.w * dpr, s.h * dpr);
    if w < 1.0 || h < 1.0 || s.opacity <= 0.0 {
        return None;
    }
    // Pixels the surface and its shadow touch, clipped to the swap chain.
    let pad = shadow.reach() * dpr;
    let clip = RECT {
        left: ((x - pad).floor() as i32).max(0),
        top: ((y - pad).floor() as i32).max(0),
        right: ((x + w + pad).ceil() as i32).min(target.0 as i32),
        bottom: ((y + h + pad).ceil() as i32).min(target.1 as i32),
    };
    if clip.right <= clip.left || clip.bottom <= clip.top {
        return None;
    }
    let mut u: Uniforms = [0.0; FIELDS + PROFILE];
    u[0] = x;
    u[1] = y;
    u[2] = w;
    u[3] = h;
    u[4] = tex.0 as f32;
    u[5] = tex.1 as f32;
    u[6] = s.r * dpr;
    u[7] = look.bezel * dpr;
    // feDisplacementMap moves by scale x (channel - 0.5): half the profile (as gpu.ts).
    u[8] = look.refraction * 0.5 * dpr;
    u[9] = look.dispersion;
    u[10] = look.blur * 2.0 * dpr;
    u[11] = look.specular_opacity;
    u[12] = look.specular_saturation;
    u[13] = dpr;
    u[14] = look.light_angle.cos();
    u[15] = look.light_angle.sin();
    u[16] = s.opacity.min(1.0);
    u[17] = tex_origin.0;
    u[18] = tex_origin.1;
    u[19] = shadow.alpha;
    u[20] = shadow.blur * dpr;
    u[21] = shadow.y * dpr;
    for (dst, src) in u[FIELDS..].iter_mut().zip(look.profile.iter()) {
        *dst = *src;
    }
    Some((u, clip))
}

// ---------------------------------------------------------------- shader

/// GLASS_WGSL (src/glass/shader.ts) in HLSL. Keep the two in step.
const GLASS_HLSL: &str = r#"
cbuffer U : register(b0) {
  float2 surf_origin;   // surface top-left, swap chain (= client area) px
  float2 surf_size;     // surface size, device px
  float2 tex_size;      // desktop texture size
  float radius;         // corner radius, device px
  float bezel;          // curved rim width, device px
  float disp_scale;     // profile (CSS px) -> displacement (device px)
  float dispersion;     // relative spread of red / blue
  float blur;           // frost radius, device px (0 = clear)
  float spec_opacity;
  float spec_saturation;
  float dpr;
  float2 light;         // light direction (cos, sin)
  float opacity;        // the surface's effective CSS opacity
  float2 tex_origin;    // where the desktop texture starts, swap chain px
  float shadow_alpha;   // drop shadow outside the surface
  float shadow_blur;    // its blur, device px
  float shadow_y;       // its offset down, device px
  float2 pad_;
  float4 profile[32];   // 128 samples of the displacement across the bezel
};

Texture2D desktop : register(t0);
SamplerState samp : register(s0);

float4 vs(uint i : SV_VertexID) : SV_Position {
  // One triangle covering the target; the scissor keeps it to the surface.
  float2 p = float2((i << 1) & 2, i & 2);
  return float4(p * 2.0 - 1.0, 0.0, 1.0);
}

// Apple's continuous corners (corner.rs): the corner is a polyline of
// UIKit's curve, `CORNER` (r = 1, from (K, 0) to (0, K)), prepended to this
// source. `uv`: insets from the two edges of the nearest corner, in radii.
float corner_sdf(float2 uv) {
  float best = 1e9;
  float edge_v = 0.0; // the curve's inset from the horizontal edge at uv.x
  [loop] for (uint i = 0; i + 1 < CORNER_N; i++) {
    float2 a = CORNER[i], b = CORNER[i + 1];
    float2 ab = b - a;
    float t = saturate(dot(uv - a, ab) / dot(ab, ab));
    best = min(best, length(uv - (a + ab * t)));
    if (uv.x <= a.x && uv.x >= b.x && a.x > b.x) edge_v = lerp(a.y, b.y, (a.x - uv.x) / (a.x - b.x));
  }
  bool inside = uv.x > 0.0 && uv.y > edge_v;
  return inside ? -best : best;
}

// Signed distance to the surface (a rounded rectangle of half size c, its
// corners continuous of radius r), from p (surface px).
float sdf(float2 p, float2 c, float r) {
  float2 q = abs(p - c);
  if (r > 0.0) {
    float2 uv = (c - q) / r;
    if (uv.x < CORNER_K && uv.y < CORNER_K) return corner_sdf(uv) * r;
  }
  float2 d = q - c;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}

float2 outward(float2 p, float2 c, float r) {
  const float e = 0.5;
  float2 g = float2(sdf(p + float2(e, 0), c, r) - sdf(p - float2(e, 0), c, r),
                    sdf(p + float2(0, e), c, r) - sdf(p - float2(0, e), c, r));
  float l = length(g);
  return l > 1e-5 ? g / l : float2(0, 0);
}

float profile_at(float t) {
  float x = clamp(t, 0.0, 0.9999) * 128.0;
  uint i = (uint)floor(x);
  uint j = min(i + 1, 127u);
  float a = profile[i >> 2][i & 3];
  float b = profile[j >> 2][j & 3];
  return lerp(a, b, frac(x));
}

float3 sample_at(float2 px) {
  return desktop.SampleLevel(samp, px / tex_size, 0).rgb;
}

float3 frosted(float2 px) {
  if (blur <= 0.0) return sample_at(px);
  float3 acc = sample_at(px) * 0.2;
  [unroll] for (uint k = 0; k < 8; k++) {
    float a = k * 0.7853982;
    float ring = (k & 1) == 1 ? 1.0 : 0.5;
    acc += sample_at(px + float2(cos(a), sin(a)) * blur * ring) * 0.1;
  }
  return acc;
}

float4 ps(float4 pos : SV_Position) : SV_Target {
  float2 p = pos.xy - surf_origin;
  float2 c = surf_size * 0.5;
  // Continuous corners need 1.53 r of each side: a pill takes h / 2 / K.
  float r = min(radius, min(c.x, c.y) / CORNER_K);
  float d = sdf(p, c, r);
  float coverage = clamp(0.5 - d, 0.0, 1.0);
  // The drop shadow, outside the glass only (CSS blur b: a Gaussian of
  // sigma b / 2, its CDF approximated by a logistic).
  float shadow = 0.0;
  if (shadow_alpha > 0.0 && coverage < 1.0) {
    float sigma = max(shadow_blur * 0.5, 0.5);
    float ds = sdf(p - float2(0.0, shadow_y), c, r);
    shadow = shadow_alpha / (1.0 + exp(1.702 * ds / sigma)) * opacity * (1.0 - coverage);
  }
  if (coverage <= 0.0) return float4(0, 0, 0, shadow);

  float from_edge = max(-d, 0.0);
  float b = min(bezel, r);
  float2 n = float2(0, 0);
  if (from_edge < max(b, dpr)) n = outward(p, c, r);

  float2 disp = float2(0, 0);
  if (b > 0.0 && from_edge < b) disp = -n * profile_at(from_edge / b) * disp_scale;

  float2 at = pos.xy - tex_origin;
  float3 col;
  if (dispersion > 0.0 && dot(disp, disp) > 0.0) {
    col = float3(frosted(at + disp * (1.0 - dispersion)).r,
                 frosted(at + disp).g,
                 frosted(at + disp * (1.0 + dispersion)).b);
  } else {
    col = frosted(at + disp);
  }

  float rim = 1.0 - pow(1.0 - min(from_edge / dpr, 1.0), 2.0);
  float facing = 0.0;
  if (from_edge < dpr && rim > 0.0) facing = abs(dot(float2(n.x, -n.y), light)) * sqrt(rim);
  float spec = facing * facing;
  float lum = dot(col, float3(0.2126, 0.7152, 0.0722));
  float3 saturated = saturate(lum + (col - lum) * spec_saturation);
  col = lerp(col, saturated, spec);
  col = lerp(col, float3(facing, facing, facing), spec * spec_opacity);

  float a = coverage * opacity;
#ifdef GLASS_DEBUG
  col = lerp(col, float3(1, 0, 1), 0.6); // GLINT_GLASS_DEBUG=1: shows which pixels Rust draws
#endif
  return float4(col * a, a + shadow);
}
"#;

/// Stacks capture frames into the desktop texture: one quad per layer.
const BLIT_HLSL: &str = r#"
cbuffer B : register(b0) {
  float4 dst;      // quad x, y, w, h in desktop texture px
  float2 target;   // desktop texture size
  float2 uv_max;   // part of the source texture holding the frame
};
Texture2D src : register(t0);
SamplerState samp : register(s0);

struct V { float4 pos : SV_Position; float2 uv : TEXCOORD0; };

V vs(uint i : SV_VertexID) {
  // Triangle strip: (0,0) (1,0) (0,1) (1,1).
  float2 c = float2(i & 1, i >> 1);
  float2 px = dst.xy + c * dst.zw;
  V o;
  o.pos = float4(px / target * float2(2, -2) + float2(-1, 1), 0, 1);
  o.uv = c * uv_max;
  return o;
}

float4 ps(V v) : SV_Target {
  return src.SampleLevel(samp, v.uv, 0); // WGC frames are premultiplied, as the blend wants
}
"#;

fn compile(entry: PCSTR, target: PCSTR) -> Result<ID3DBlob, String> {
    compile_src(
        &format!("{}{GLASS_HLSL}", crate::corner::hlsl_polyline()),
        entry,
        target,
    )
}

fn compile_src(src: &str, entry: PCSTR, target: PCSTR) -> Result<ID3DBlob, String> {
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

fn bytes(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) }
}

// ---------------------------------------------------------------- renderer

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

pub struct Renderer {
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
    blit: Blit,
    swap: Option<(IDXGISwapChain1, ID3D11RenderTargetView, (u32, u32))>,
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
            )
            .map_err(err("D3D11 device"))?;
            let device: ID3D11Device = device.ok_or("D3D11 device: none")?;
            let ctx: ID3D11DeviceContext = ctx.ok_or("D3D11 context: none")?;
            let dxgi: IDXGIDevice = device.cast().map_err(err("DXGI device"))?;
            // One frame in flight at most: a present shows at the next vblank,
            // the one the slide was evaluated for (`clock::next_vblank`), not
            // two or three frames later from the back of a queue.
            if let Ok(d1) = device.cast::<windows::Win32::Graphics::Dxgi::IDXGIDevice1>() {
                let _ = d1.SetMaximumFrameLatency(1);
            }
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

            let vs_code = compile(s!("vs"), s!("vs_4_0"))?;
            let ps_code = compile(s!("ps"), s!("ps_4_0"))?;
            let mut vs = None;
            device
                .CreateVertexShader(bytes(&vs_code), None, Some(&mut vs))
                .map_err(err("vertex shader"))?;
            let mut ps = None;
            device
                .CreatePixelShader(bytes(&ps_code), None, Some(&mut ps))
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
                let vs_code = compile_src(BLIT_HLSL, s!("vs"), s!("vs_4_0"))?;
                let ps_code = compile_src(BLIT_HLSL, s!("ps"), s!("ps_4_0"))?;
                let (mut vs, mut ps, mut cbuf, mut sampler) = (None, None, None, None);
                device
                    .CreateVertexShader(bytes(&vs_code), None, Some(&mut vs))
                    .map_err(err("blit vertex shader"))?;
                device
                    .CreatePixelShader(bytes(&ps_code), None, Some(&mut ps))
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

            Ok(Self {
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
                blit,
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
        let Some(d) = &self.desktop else {
            return Ok(());
        };
        let b = &self.blit;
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

    /// A swap chain the size of the window's client area. It never moves:
    /// moving the visual (a commit) and presenting new pixels are two steps
    /// DWM may show a frame apart, and while a panel opened the glass was drawn
    /// for the new capture rectangle at the old place (a flicker to the left).
    fn ensure_swap(&mut self, size: (u32, u32)) -> Result<(), String> {
        if self.swap.as_ref().is_some_and(|s| s.2 == size) {
            return Ok(());
        }
        unsafe {
            if let Some((swap, rtv, _)) = self.swap.take() {
                drop(rtv);
                self.ctx.OMSetRenderTargets(None, None);
                self.ctx.Flush();
                swap.ResizeBuffers(
                    2,
                    size.0,
                    size.1,
                    DXGI_FORMAT_UNKNOWN,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )
                .map_err(err("resize swap chain"))?;
                let rtv = self.rtv(&swap)?;
                self.swap = Some((swap, rtv, size));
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
                ..Default::default()
            };
            let swap = self
                .factory
                .CreateSwapChainForComposition(&self.device, &desc, None)
                .map_err(err("swap chain"))?;
            let rtv = self.rtv(&swap)?;
            self.swap = Some((swap, rtv, size));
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
        let scene = SCENE.lock().clone();
        let (Some((swap, rtv, _)), Some(desktop)) = (&self.swap, &self.desktop) else {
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
                ctx.PSSetShaderResources(0, Some(&[Some(desktop.srv.clone())]));
                ctx.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
                // Where the pill will be when this frame is on screen: the UI
                // evaluates the same slide for the same vblank.
                let at = crate::clock::next_vblank();
                let dy = scene.slide.at(at);
                for f in &scene.surfaces {
                    let s = &f.at(at, dy);
                    let Some((u, clip)) = uniforms(
                        s,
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
            swap.Present(1, DXGI_PRESENT(0))
                .ok()
                .map_err(err("present"))?;
            if !self.committed || !self.shown {
                // Once (and after a hide): the visual stays at 0, 0 for good.
                self.visual
                    .SetContent(swap)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        Look {
            bezel: 10.0,
            refraction: 1.0,
            dispersion: 0.06,
            blur: 0.0,
            specular_opacity: 0.5,
            specular_saturation: 4.0,
            light_angle: 0.0,
            profile: vec![1.0; 128],
        }
    }

    #[test]
    fn uniforms_place_surfaces_in_swap_chain_pixels() {
        let scene = Scene {
            surfaces: vec![],
            dpr: 1.5,
            look: None,
            slide: Slide::still(0.0),
            version: 0,
        };
        let s = Shape {
            x: 100.0,
            y: 20.0,
            w: 200.0,
            h: 60.0,
            r: 16.0,
            opacity: 1.0,
        };
        let (u, clip) = uniforms(
            &s,
            &Shadow::NONE,
            &scene,
            &look(),
            (1920, 1040),
            (800, 200),
            (120.0, 10.0),
        )
        .unwrap();
        // Surfaces in client px; the texture's place goes to the shader.
        assert_eq!((u[0], u[1], u[2], u[3]), (150.0, 30.0, 300.0, 90.0));
        assert_eq!((u[4], u[5]), (800.0, 200.0));
        assert_eq!(u[6], 24.0);
        assert_eq!((u[17], u[18]), (120.0, 10.0));
        assert_eq!(
            (clip.left, clip.top, clip.right, clip.bottom),
            (150, 30, 450, 120)
        );
        assert_eq!(u[FIELDS], 1.0);
    }

    #[test]
    fn surfaces_outside_or_invisible_are_skipped() {
        let scene = Scene {
            surfaces: vec![],
            dpr: 1.0,
            look: None,
            slide: Slide::still(0.0),
            version: 0,
        };
        let off = Shape {
            x: 900.0,
            y: 0.0,
            w: 50.0,
            h: 50.0,
            r: 8.0,
            opacity: 1.0,
        };
        assert!(
            uniforms(
                &off,
                &Shadow::NONE,
                &scene,
                &look(),
                (800, 200),
                (800, 200),
                (0.0, 0.0)
            )
            .is_none()
        );
        let faded = Shape {
            opacity: 0.0,
            x: 0.0,
            ..off
        };
        assert!(
            uniforms(
                &faded,
                &Shadow::NONE,
                &scene,
                &look(),
                (800, 200),
                (800, 200),
                (0.0, 0.0)
            )
            .is_none()
        );
    }

    /// FXC is part of Windows (d3dcompiler_47.dll): the shader must compile on every machine.
    #[test]
    fn blit_shader_compiles() {
        compile_src(BLIT_HLSL, s!("vs"), s!("vs_4_0")).unwrap();
        compile_src(BLIT_HLSL, s!("ps"), s!("ps_4_0")).unwrap();
    }

    #[test]
    fn shader_compiles() {
        compile(s!("vs"), s!("vs_4_0")).unwrap();
        compile(s!("ps"), s!("ps_4_0")).unwrap();
    }

    #[test]
    fn uniforms_match_the_hlsl_cbuffer_size() {
        // cbuffer U: 6 float4 rows of fields + 32 float4 of profile.
        assert_eq!(size_of::<Uniforms>(), (6 + 32) * 16);
    }
}
