// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

// The frost: one pass of a separable Gaussian blur of the desktop texture
// (two passes, horizontal then vertical, make the whole blur). Pairs of taps
// are read at once between their two texels (bilinear filtering does the
// weighting), so a pass costs half as many reads as the kernel has taps.

cbuffer U : register(b0) {
  float2 step;    // one texel along the pass' axis, in uv
  float sigma;    // the Gaussian's standard deviation, in texels
  float taps;     // kernel half width, in texels
};

Texture2D src : register(t0);
SamplerState samp : register(s0);

float4 vs(uint i : SV_VertexID) : SV_Position {
  float2 p = float2((i << 1) & 2, i & 2);
  return float4(p * 2.0 - 1.0, 0.0, 1.0);
}

float4 ps(float4 pos : SV_Position) : SV_Target {
  uint w, h;
  src.GetDimensions(w, h);
  float2 uv = pos.xy / float2(w, h);
  float k = -0.5 / (sigma * sigma);
  float4 acc = src.SampleLevel(samp, uv, 0);
  float total = 1.0;
  [loop] for (float i = 1.0; i <= taps; i += 2.0) {
    float w0 = exp(k * i * i);
    float w1 = i + 1.0 <= taps ? exp(k * (i + 1.0) * (i + 1.0)) : 0.0;
    float wt = w0 + w1;
    float at = (i * w0 + (i + 1.0) * w1) / wt;
    acc += wt * (src.SampleLevel(samp, uv + step * at, 0) +
                 src.SampleLevel(samp, uv - step * at, 0));
    total += 2.0 * wt;
  }
  return acc / total;
}
