// @vitest-environment jsdom
import { act, createElement as h, Fragment, useState } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const setShape = vi.fn();
vi.mock("./tauri", () => ({ shell: { setShape: (...a: unknown[]) => setShape(...a) } }));

const { useShapeSync } = await import("./useShapeSync");

// jsdom has no ResizeObserver; frames run when the test flushes them.
class NoopResizeObserver {
  observe() {}
  disconnect() {}
}
let frames: FrameRequestCallback[] = [];
const flushFrames = () => {
  const run = frames;
  frames = [];
  run.forEach((f) => f(0));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.stubGlobal("ResizeObserver", NoopResizeObserver);
  vi.stubGlobal("requestAnimationFrame", (f: FrameRequestCallback) => (frames.push(f), frames.length));
  vi.stubGlobal("cancelAnimationFrame", () => {});
  setShape.mockClear();
});
afterEach(() => vi.unstubAllGlobals());

function Harness({ frozen, onReady }: { frozen: boolean; onReady: (dock: HTMLDivElement, panel: HTMLDivElement) => void }) {
  const [dock, setDock] = useState<HTMLDivElement | null>(null);
  const [panel, setPanel] = useState<HTMLDivElement | null>(null);
  useShapeSync([dock, panel], true, "bottom", frozen);
  if (dock && panel) onReady(dock, panel);
  return h(Fragment, null, h("div", { ref: setDock }), h("div", { ref: setPanel, "data-shape-live": "", style: { left: "-9999px" } }));
}

async function mount(frozen: boolean) {
  const host = document.createElement("div");
  document.body.append(host);
  let els: [HTMLDivElement, HTMLDivElement] | null = null;
  await act(async () => createRoot(host).render(h(Harness, { frozen, onReady: (d, p) => (els = [d, p]) })));
  await act(async () => flushFrames());
  return els!;
}

/** Moves an element the way a re-anchored popover does (style only). */
async function move(el: HTMLElement, left: number) {
  Object.defineProperty(el, "offsetLeft", { configurable: true, value: left });
  el.style.left = `${left}px`;
  await act(async () => {
    await Promise.resolve(); // MutationObserver callbacks are microtasks
    flushFrames();
  });
}

describe("useShapeSync while the dock magnifies (frozen)", () => {
  it("still follows a live surface that gets placed after its first measure", async () => {
    const [, panel] = await mount(true);
    const before = setShape.mock.calls.length;
    await move(panel, 240);
    expect(setShape.mock.calls.length).toBe(before + 1);
    const rects = setShape.mock.calls.at(-1)![0].rects as { x: number }[];
    expect(rects[1]!.x).toBe(240);
  });

  it("ignores the magnifying bar itself", async () => {
    const [dock] = await mount(true);
    const before = setShape.mock.calls.length;
    await move(dock, 30);
    expect(setShape.mock.calls.length).toBe(before);
  });
});
