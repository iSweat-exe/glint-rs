import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "steam",
  name: "Steam",
  category: "social",
  icon: "🎮",
  description: "Games you played in the last two weeks (click one to start it) and friends online.",
  keywords: ["steam", "games", "gaming", "friends", "online", "playtime", "recent"],
  sizes: { medium: { w: 2, h: 1 }, large: { w: 3, h: 1 }, xlarge: { w: 5, h: 1 } },
  defaultSize: "large",
  settingsSchema: [
    {
      type: "string",
      key: "id",
      shared: "steam.id",
      label: "SteamID64",
      default: "",
      placeholder: "7656119… or your profile link",
    },
    {
      type: "secret",
      key: "key",
      label: "Steam Web API key",
      default: "",
      secret: "steam.key",
      placeholder: "32 characters",
      help: "Any domain name works on Steam's form. Sent only to api.steampowered.com, with your SteamID.",
      link: { label: "Get a key on steamcommunity.com", url: "https://steamcommunity.com/dev/apikey" },
    },
  ],
};
