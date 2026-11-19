import { describe, expect, it } from "vitest";
import { parseFrame } from "./source";

function frame(w: number, h: number, x: number, y: number, fill = 7): ArrayBuffer {
  const buf = new ArrayBuffer(16 + w * h * 4);
  const v = new DataView(buf);
  v.setUint32(0, w, true);
  v.setUint32(4, h, true);
  v.setInt32(8, x, true);
  v.setInt32(12, y, true);
  new Uint8Array(buf, 16).fill(fill);
  return buf;
}

describe("parseFrame (Rust capture → WebGL)", () => {
  it("reads the header and exposes the pixels without copying", () => {
    const f = parseFrame(frame(3, 2, 590, -4));
    expect(f).toMatchObject({ kind: "pixels", width: 3, height: 2, x: 590, y: -4 });
    expect(f?.kind === "pixels" && f.data.length).toBe(24);
    expect(f?.kind === "pixels" && f.data[0]).toBe(7);
  });

  it("rejects truncated frames", () => {
    expect(parseFrame(new ArrayBuffer(8))).toBeNull();
    expect(parseFrame(frame(4, 4, 0, 0).slice(0, 40))).toBeNull();
  });
});
