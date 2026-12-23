struct V { float2 pos : POSITION; float2 uv : TEXCOORD0; };
struct P { float4 pos : SV_Position; float2 uv : TEXCOORD0; };
P vs(V v) { P o; o.pos = float4(v.pos, 0, 1); o.uv = v.uv; return o; }
Texture2D window : register(t0);
SamplerState smooth_sampler : register(s0);
float4 ps(P p) : SV_Target { return window.Sample(smooth_sampler, p.uv); }
