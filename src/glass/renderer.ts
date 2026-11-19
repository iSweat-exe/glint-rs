import { FRAGMENT, VERTEX } from "./shaders";
import type { Backdrop } from "./source";

export interface GlassParams {
  radius: number;
  bezel: number;
  thickness: number;
  ior: number;
  chroma: number;
  /** Edge capture distance (device px). */
  reach: number;
  frost: number;
  saturation: number;
  brightness: number;
  /** 0..1: how much the tint reacts to the content behind. */
  adapt: number;
  dark: boolean;
  dpr: number;
  tint: [number, number, number, number];
  lightAngleDeg: number;
  specular: number;
}

const UNIFORMS = [
  "uTex", "uTexSize", "uTexOrigin", "uOrigin", "uSize", "uBgra", "uRadius", "uBezel", "uThickness",
  "uIor", "uChroma", "uReach", "uFrost", "uSaturation", "uBright", "uTint", "uAdapt", "uDark", "uLight", "uSpecular",
  "uDpr", "uHasTex",
] as const;

type Uniform = (typeof UNIFORMS)[number];

function compile(gl: WebGL2RenderingContext, type: number, src: string): WebGLShader {
  const s = gl.createShader(type)!;
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader error");
  return s;
}

/** Draws one glass surface on its own canvas from a shared backdrop. */
export class GlassRenderer {
  private gl: WebGL2RenderingContext;
  private u = {} as Record<Uniform, WebGLUniformLocation | null>;
  private tex: WebGLTexture;
  private texSize: [number, number] = [1, 1];
  private texOrigin: [number, number] = [0, 0];
  private bgra = 0;
  private hasTex = false;
  /** Size and kind of the texture's current storage, to update it in place. */
  private texAlloc = "";
  private prog: WebGLProgram;
  private shaders: WebGLShader[] = [];
  private buf: WebGLBuffer | null;

  constructor(private canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { premultipliedAlpha: true, alpha: true, antialias: false });
    if (!gl) throw new Error("WebGL2 unavailable");
    this.gl = gl;
    const prog = gl.createProgram()!;
    this.prog = prog;
    this.shaders = [compile(gl, gl.VERTEX_SHADER, VERTEX), compile(gl, gl.FRAGMENT_SHADER, FRAGMENT)];
    for (const sh of this.shaders) gl.attachShader(prog, sh);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) ?? "link error");
    gl.useProgram(prog);
    for (const name of UNIFORMS) this.u[name] = gl.getUniformLocation(prog, name);

    const buf = gl.createBuffer();
    this.buf = buf;
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, "aPos");
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

    this.tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.uniform1i(this.u.uTex, 0);
  }

  setBackdrop(b: Backdrop) {
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    // Same size as the previous frame: overwrite the pixels instead of
    // reallocating the texture (and its mip chain) 30 times a second.
    const alloc = `${b.kind}:${b.width}x${b.height}`;
    const reuse = alloc === this.texAlloc;
    this.texAlloc = alloc;
    if (b.kind === "pixels") {
      if (reuse) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, b.width, b.height, gl.RGBA, gl.UNSIGNED_BYTE, b.data);
      else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, b.width, b.height, 0, gl.RGBA, gl.UNSIGNED_BYTE, b.data);
      this.bgra = 1;
    } else {
      if (reuse) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, b.canvas);
      else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, b.canvas);
      this.bgra = 0;
    }
    gl.generateMipmap(gl.TEXTURE_2D);
    this.texSize = [b.width, b.height];
    this.texOrigin = [b.x, b.y];
    this.hasTex = true;
  }

  /** `origin` = canvas top-left relative to the window, device px. */
  draw(origin: [number, number], p: GlassParams) {
    const gl = this.gl;
    const { width, height } = this.canvas;
    gl.viewport(0, 0, width, height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    const a = (p.lightAngleDeg * Math.PI) / 180;
    gl.uniform2f(this.u.uTexSize, ...this.texSize);
    gl.uniform2f(this.u.uTexOrigin, ...this.texOrigin);
    gl.uniform2f(this.u.uOrigin, ...origin);
    gl.uniform2f(this.u.uSize, width, height);
    gl.uniform1f(this.u.uBgra, this.bgra);
    gl.uniform1f(this.u.uRadius, p.radius);
    gl.uniform1f(this.u.uBezel, p.bezel);
    gl.uniform1f(this.u.uThickness, p.thickness);
    gl.uniform1f(this.u.uIor, p.ior);
    gl.uniform1f(this.u.uChroma, p.chroma);
    gl.uniform1f(this.u.uReach, p.reach);
    gl.uniform1f(this.u.uFrost, p.frost);
    gl.uniform1f(this.u.uSaturation, p.saturation);
    gl.uniform1f(this.u.uBright, p.brightness);
    gl.uniform1f(this.u.uAdapt, p.adapt);
    gl.uniform1f(this.u.uDark, p.dark ? 1 : 0);
    gl.uniform1f(this.u.uDpr, p.dpr);
    gl.uniform4f(this.u.uTint, ...p.tint);
    gl.uniform2f(this.u.uLight, Math.cos(a), Math.sin(a));
    gl.uniform1f(this.u.uSpecular, p.specular);
    gl.uniform1f(this.u.uHasTex, this.hasTex ? 1 : 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  get ready() {
    return this.hasTex;
  }

  dispose() {
    // Don't lose the context: the canvas may be reused (React StrictMode remounts).
    // Free every GL object, or each remount leaks a program and a buffer.
    const gl = this.gl;
    gl.deleteTexture(this.tex);
    gl.deleteBuffer(this.buf);
    for (const sh of this.shaders) gl.deleteShader(sh);
    gl.deleteProgram(this.prog);
  }
}
