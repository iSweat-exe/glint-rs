import { describe, expect, it } from "vitest";
import { fmtPlaytime, friendLine, launchUrl, presence, steamId } from "./model";

describe("steam model", () => {
  it("reads a SteamID64 or a profile link, nothing else", () => {
    const id = "76561197960287930";
    expect(steamId(id)).toBe(id);
    expect(steamId(` https://steamcommunity.com/profiles/${id}/ `)).toBe(id);
    expect(steamId("https://steamcommunity.com/id/someone")).toBe("");
    expect(steamId("7656119796028793")).toBe("");
    expect(steamId(`${id}&key=x`)).toBe("");
    expect(steamId(undefined)).toBe("");
  });

  it("formats play time", () => {
    expect(fmtPlaytime(45)).toBe("45 min");
    expect(fmtPlaytime(60)).toBe("1 h");
    expect(fmtPlaytime(210)).toBe("3.5 h");
    expect(fmtPlaytime(7260)).toBe("121 h");
  });

  it("ranks presence and describes friends", () => {
    expect(presence({ state: 3, game: "Portal 2" })).toBe("game");
    expect(presence({ state: 6, game: null })).toBe("online");
    expect(presence({ state: 2, game: null })).toBe("away");
    const p = { steamid: "1", name: "Bob", avatar: null, state: 3, game: null, appid: null };
    expect(friendLine(p)).toBe("Bob · Away");
    expect(friendLine({ ...p, game: "Portal 2" })).toBe("Bob in Portal 2");
  });

  it("launches games through Steam's own link", () => {
    expect(launchUrl(620)).toBe("steam://rungameid/620");
  });
});
