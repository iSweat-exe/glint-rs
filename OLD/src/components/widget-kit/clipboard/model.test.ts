import { describe, expect, it } from "vitest";
import type { ClipboardData, ClipboardItem } from "../../../data/types";
import { ago, itemLabel, oneLine, tileStatus } from "./model";

const item = (over: Partial<ClipboardItem>): ClipboardItem => ({ id: "a", kind: "text", text: "", thumb: null, ts: 0, pinned: false, ...over });

describe("clipboard model", () => {
  it("collapses whitespace for the dock line", () => {
    expect(oneLine("  first line\n\tsecond   line \r\n")).toBe("first line second line");
  });

  it("labels items without text", () => {
    expect(itemLabel(item({ kind: "image" }))).toBe("Image");
    expect(itemLabel(item({ kind: "files", text: "a.pdf" }))).toBe("a.pdf");
    expect(itemLabel(item({ kind: "files", text: "a.pdf\nb.xlsx\nc.png" }))).toBe("a.pdf +2");
    expect(itemLabel(item({ kind: "files", text: "" }))).toBe("Files");
    expect(itemLabel(item({ kind: "other" }))).toBe("Copied item");
    expect(itemLabel(item({ text: "   " }))).toBe("Blank text");
    expect(itemLabel(item({ kind: "html", text: "Fish & chips" }))).toBe("Fish & chips");
    expect(itemLabel(item({ kind: "html", text: "" }))).toBe("Web content");
  });

  it("says how long ago", () => {
    const now = 10 * 86_400_000;
    expect(ago(now - 5_000, now)).toBe("now");
    expect(ago(now - 5 * 60_000, now)).toBe("5 min");
    expect(ago(now - 3 * 3_600_000, now)).toBe("3 h");
    expect(ago(now - 2 * 86_400_000, now)).toBe("2 d");
    expect(ago(now + 60_000, now)).toBe("now");
  });

  it("shows the latest copy on the tile, not the oldest pin", () => {
    const data: ClipboardData = { status: "ok", items: [item({ id: "pin:1", text: "pinned", pinned: true }), item({ id: "b", text: "latest" })] };
    expect(tileStatus(data)).toBe("latest");
    expect(tileStatus({ status: "ok", items: [item({ id: "pin:1", text: "pinned", pinned: true })] })).toBe("pinned");
    expect(tileStatus({ status: "ok", items: [] })).toBe("Nothing copied yet");
    expect(tileStatus({ status: "disabled", items: [] })).toBe("History is off");
    expect(tileStatus({ status: "denied", items: [] })).toBe("Unavailable");
    expect(tileStatus(undefined)).toBe("Loading…");
  });
});
