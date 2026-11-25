# Glint

**A glass dock for Windows 11 that replaces the taskbar.** Your apps, your open windows and live widgets — weather, music, calendar, system stats, AI usage — in one floating bar that refracts whatever is behind it.

- **Out of your way.** Glint reserves no space: maximized and full-screen windows use the whole screen. The dock slides away while a window covers it and comes back when you push the cursor against the screen edge.
- **Widgets, not just icons.** 77 widgets to add, resize and reorder: clock and weather, Now Playing (Spotify, YouTube, any media app), calendar (Google, Outlook, iCloud), CPU, RAM, battery, network, storage, quick toggles, focus timer, app usage, GitHub, crypto, Claude and Codex usage, and more.
- **Real glass.** The bar bends the light of your wallpaper and the windows beneath it, live. Prefer something calmer? Switch to an opaque White material.
- **Built for several screens.** One dock follows you: push the cursor against another screen's edge and it moves there.
- **Your taskbar is safe.** Quit Glint and the Windows taskbar comes back exactly as it was — even if Glint is force-closed, the next launch restores it first.

## Install

1. Download the latest installer from the [Releases page](https://github.com/iSweat-exe/Glint/releases/latest).
2. Run it. Glint starts at once and offers a short tour.

Requires Windows 11 (64-bit). Glint updates itself: when a new version is out, the right-click menu shows **Update to v…**.

## Getting started

| To… | Do this |
| --- | --- |
| Open settings | Right-click the dock > **Settings** |
| Add widgets | Right-click the dock > **Widgets…**, then click or drag a card |
| Rearrange or remove | Press and hold any item, then drag it or click the red **−** |
| Resize a widget | In edit mode, click the widget to cycle its sizes |
| Change a widget's options | In edit mode, click the gear on its corner |
| Pin an app | Settings > **Apps & Dock**, or keep an open app with the blue **+** in edit mode |
| Group apps | In edit mode, drag one app onto another to make a folder |
| Put the dock at the top | Settings > **Position** |
| Keep maximized windows above the dock | Settings > General > turn on **Reserve space for the dock** |
| Bring back the Windows taskbar | Settings > General > turn off **Replace Windows taskbar**, or **Quit Glint** |

**Magnification** (icons swell under the pointer) is off by default: right-click > **Turn Magnification On**.
**Ready-made docks** — Classic, Essentials, Focus, Developer, Music, System Monitor — are in Settings > Dock. Your apps stay where they are, and Undo brings your previous dock back.

## Keyboard and accessibility

Glint works without a mouse, with Narrator and with Windows Contrast themes.

| Keys | Does |
| --- | --- |
| **Win+Shift+D** | Move keyboard focus to the dock (press again to leave). If another app holds it, Glint uses **Ctrl+Alt+Shift+D**. |
| **Alt+Space** | Open the launcher to find and start an app |
| **←** **→**, **Home**, **End** | Move between items in the dock |
| **Enter** or **Space** | Open the app, folder or widget panel |
| **Shift+F10** or the **Menu** key | Open the dock's menu (Add Widgets, Edit Dock, Settings, Quit) |
| **Tab** / **Shift+Tab** | Move between the controls of a panel, Settings or the gallery |
| **↑** **↓** | Move through the dock menu; arrows also pick an option in a row of choices in Settings |
| **Esc** | Close the menu, panel or Settings and go back to the item that opened it; leave edit mode; press again to give focus back to your previous window |
| **Ctrl+←** / **Ctrl+→** (edit mode) | Move the focused item |
| **Delete** (edit mode) | Remove the focused item |
| **Enter** (edit mode) | Change a widget's size, or keep an open app in the dock |

- **Narrator** reads each item's name and state ("Edge, running", "Work, folder, 3 apps"), and a widget's content after its name. Panels, Settings and the gallery are announced as dialogs. Changes made from the keyboard (an item moved, removed or added) are spoken once.
- **Contrast themes** (Settings > Accessibility > Contrast themes): the dock and its panels switch to your theme's colours, with plain surfaces instead of glass and visible edges, selection and focus.
- **Transparency effects off** (Settings > Accessibility > Visual effects): Clear Glass turns into a solid surface.
- **Animation effects off** (Settings > Accessibility > Visual effects): the dock stops sliding, bouncing and wiggling; panels fade instead of zooming.

## Widgets that go online

Most widgets work entirely on your PC. The ones below fetch data from a service, only while they are on your dock:

| Widget | Service | What is sent |
| --- | --- | --- |
| Weather (all) | Open-Meteo | Your location, rounded to about 1 km |
| Calendar | Your calendar provider | Requests to the iCal links you paste |
| Crypto | Binance | The trading pair you chose |
| GitHub, GitHub Activity | GitHub | The user name you set |
| osu!, YouTube, X and other account widgets | That service | Your user name, and your key when one is needed |
| Steam | Steam Web API (api.steampowered.com only) | Your Web API key and SteamID64. Game icons and friends' avatars load from Steam's image servers |
| Wallpaper of the day | Bing | Nothing personal |
| Ping | The target you chose (your router, 1.1.1.1 or a host you typed) | ICMP echo requests (pings), one per second while the widget is visible; a DNS lookup of the host name, at most once a minute |
| Claude Usage (live plan usage) | Anthropic | Off by default, see below |

When a service can't be reached, the widget keeps showing the last value it got, with a small orange dot (hover it to see how old the value is). A widget with nothing to show says what went wrong, in plain words, with a **Retry** button. Glint waits longer between tries while a service is down, and tries again right away when your PC is back online.

Keys you enter for online widgets are stored in the Windows Credential Manager. They are only sent to the service they belong to.

### Claude Usage

Without any setup, the Claude widgets read Claude Code's local logs and show your token usage: nothing leaves your PC.

To see your real 5-hour and weekly plan usage, open Settings > General > Claude and choose **Connect…**. Glint explains what it will do before you agree: it reads the sign-in Claude Code saved on this PC and sends it only to api.anthropic.com, at most every 2 minutes. Anthropic doesn't document this endpoint publicly, so it may stop working. **Disconnect** stops it and withdraws your consent. Glint never opens the sign-in file without your consent.

## Languages

Glint speaks English, French, German, Spanish and Italian. It follows Windows' display language; pick another one in Settings > General > Language. Dates, times and numbers follow the language too. The installer offers the same five languages.
### Smart Home (local network only)

The Smart Home widget shows and switches lights, plugs and sensors from **Home Assistant** and **Philips Hue**. It uses their official local APIs and never goes through the internet:

- **Home Assistant**: Glint calls the REST API (`/api/states`, `/api/services/…`) at the address you enter, with a long-lived access token (your Home Assistant profile > Security). Glint only accepts an address on your local network: a private IP, a `.local` / `.lan` / `.home.arpa` name, or a name that resolves only to private addresses. Plain `http://` works; for `https://` the certificate must be one Windows trusts.
- **Philips Hue**: Glint finds the bridge on your network (mDNS, `_hue._tcp.local`) or uses the IP you type, then pairs when you press the bridge's button. It talks to the bridge over HTTPS (CLIP v2 API). The bridge's certificate can't be checked the usual way (it is signed for the bridge's ID by Signify, not for its IP, and Windows doesn't know Signify's root), so Glint remembers that certificate when you pair and refuses any other one afterwards. If the bridge's certificate ever changes, Glint asks you to pair again.

Click the widget to open its panel, then **Manage…** to connect a service and choose the devices to show. The token and the bridge key are stored in the Windows Credential Manager together with the address they belong to, and are only sent to that address. Redirects are not followed. Nothing about your devices leaves your network.

## Privacy

- No account, no analytics, no ads.
- Your layout and settings stay on your PC (`%APPDATA%\app.glint.dock`).
- App usage time (for the App Usage widget) is tracked locally only, and only the last 35 days are kept.
- Compatible with Wallpaper Engine: while it runs, the Wallpaper Gallery reads its settings on your PC to show the current wallpaper. Nothing is sent anywhere.
- The Clipboard History widget reads the Windows clipboard history (the Win+V list) on your PC only: nothing you copy is sent anywhere or written to the logs. Items you pin in Glint are saved in `%LOCALAPPDATA%\app.glint.dock`, encrypted so that only your Windows account can read them.
- Update checks go to GitHub.
- The interface language is read from Windows on your PC; it is not sent anywhere. (City search already passes it to Open-Meteo so city names come back in your language.)
- The Smart Home widget only talks to devices on your local network (see above).

## Troubleshooting

**The Windows taskbar didn't come back.** Start Glint again, then choose **Quit Glint** in Settings: the first thing Glint does at launch is restore the taskbar.

**A widget says it can't reach a service.** Check your connection, then click **Retry**. If it keeps failing, the service may be down: the widget will catch up on its own.

**"Use my location" doesn't work.** Allow it in Windows: Settings > Privacy & security > Location > *Let desktop apps access your location*. You can also search for a city instead.

**Something else is wrong.** Settings > General > Diagnostics > **Open Folder** shows Glint's log files. Attach them when you [report an issue](https://github.com/iSweat-exe/Glint/issues). Private links and keys are removed from the logs before anything is written.

## Uninstall

Windows Settings > Apps > Installed apps > Glint > Uninstall. The Windows taskbar is restored when Glint quits.

---

Building Glint from source, adding a widget, or publishing a release: see the [developer guide](docs/DEVELOPMENT.md).

Glint is not affiliated with or endorsed by Apple Inc., Microsoft Corporation or the makers of Wallpaper Engine. Windows is a trademark of Microsoft Corporation; Wallpaper Engine is a trademark of its owner.
