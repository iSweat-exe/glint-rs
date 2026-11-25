// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

// Stacks capture frames into the desktop texture: one quad per layer.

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
