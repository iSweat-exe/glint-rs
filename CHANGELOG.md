# Changelog

One section per version, the newest first. Glint shows it after an update.

## 0.3.0

- Genie effect: minimized windows are drawn into their icon in the dock, and come back out of it (Settings > Dock: off, fast, normal or slow). Its DLL method is the smoothest, but anti-cheat and antivirus software may object to it: the Standard one loads nothing into other programs.
- A bar at the top of the screen (off by default), with a drop in its middle: Claude and Codex usage, or what is playing, opening into a panel under the pointer. Four themes: dark, white, glass (the same glass as the dock), transparent.
- The top bar shows the icon of the app in front.
- Settings › Claude: install hooks and a status line in Claude Code with one
  button. Clawd then works while Claude answers, calls you when it asks for a
  permission, celebrates when it is done, and your plan limits stay up to date.
- Optional unofficial reading of the limits with `claude -p /usage`.
- The plan limits last shown by Claude Desktop are read from its cache, even
  without Claude Code. Desktop locks that cache while it runs: quit it (from
  its tray icon) and Glint picks the limits up. You can turn this off in
  Settings › Claude.
- The right of the top bar: notification icons under a chevron, Bluetooth device batteries, battery, sound, network, Bluetooth, quick settings, the time as Windows writes it, notifications.
- A mascot on the dock (Settings, off by default), with Clawd: it walks, takes breaks, hops and parachutes, sleeps when you are away, and can be picked up and dropped (from high, by parachute), works when Claude Code does, hides now and then when nothing goes on, and reacts to clicks, notifications, music, the night and your AI limits. Four sizes; you can add your own mascots.
- An app with a notification now jumps in the dock as on macOS, until you open it.
- Panels unfold smoothly, their text never ahead of their background; the drop's panel grows with its text.
- The battery widgets' waves move at the screen's refresh rate.
- Icon spacing in the dock: compact, normal or large.
- Choose how fast the dock comes out and goes away, and how long it waits before hiding.
- Animations and the glass now follow your screen's refresh rate.
- A minimized window slides under the dock's icons, and its icon takes the blow with a small bounce, mirrored when the window comes back out.
- The highlight around the glass is 2 px wide and smooth: no more jagged corners.
- Fixed: a thin line of wallpaper under maximized windows when the Windows taskbar is hidden.
- Fixed: "reserve space" did not keep maximized windows off the dock.

## 0.2.0

- Glint now updates itself from GitHub releases.
- Every change to Glint is published as a new version.

## 0.1.0

- First version of Glint in Rust.
