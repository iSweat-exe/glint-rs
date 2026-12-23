# Changelog

One section per version, the newest first. Glint shows it after an update.

## 0.5.0

- The drop in the top bar now holds widgets of your choice: music, AI usage,
  time, weather, a timer with Pomodoro, the system, quick switches and the
  month.
- Right-click the drop to add widgets (from the same gallery as the dock), to
  remove one, or to choose what its "Quick view" shows while it is closed.
- Drag the drop's widgets to reorder them, in the open drop as in the closed
  one. Drag a card to the top to see it at all times.
- Installing or updating no longer fails with "Access is denied" on a file
  other programs keep open (`glint_genie_hook.dll`).
- The installer no longer cuts off its buttons when an error message is long.
- Glint uses less memory. It keeps less of what is behind the glass, lets go
  of it while the dock is hidden, and gives idle memory back to Windows.
- Fixed memory that grew without ever going down: the icons and pictures of
  the top bar were never freed, and were loaded again and again. They no
  longer blink either.
- The clock, countdowns and other numbers no longer shift what is beside them
  as they change.
- The mascot walks more smoothly: it now steps with the screen.
- The widget gallery uses less memory: it only draws the widgets on screen.
- With the dark and white themes, the glass effect no longer runs behind the
  dock: less work for the graphics card. These themes lose the dock's shadow.
- The graphics card and temperature readings are only taken while something
  shows them. The GPU graph of the system panel now starts when you open it.
- The dock now opens, minimizes and closes the windows of programs run as
  administrator (without the genie effect).
- A walking mascot no longer fills the log with errors.

## 0.4.1

- Win+S now opens Glint's launcher instead of Windows search (Alt+Space still
  works). Win+Shift+S still captures the screen. To give Win+S back to Windows,
  turn it off in Settings > General. While an app run as administrator is in
  front, Win+S opens Windows search.
- The launcher has a new shape: its corners follow those of its rows, with the
  same margin on all sides, and it is only as tall as its results. The last
  result no longer touches the bottom edge.
- A widget that opens a panel now sinks a little while you press it.
- Small animations in the dock: an app jumps while it starts, icons dim under
  the press, widgets light up under the pointer, and a folder's apps come one
  after another.
- In the launcher, the highlight slides from one result to the next and the
  panel's height follows smoothly. The entry chosen in the right-click menu
  blinks before it acts.
- In the top bar, Glint's menu comes down as it fades in, the notification
  icons slide out of the arrow, and scrolling on the speaker shows the volume.
- Switches and choices slide, gauges move to their new value, and play turns
  into pause with a fade.
- All of these are off when Windows' animation effects are.
- Seven new mascots in Settings > Mascot: bear, sheep, wolf, snake, rat,
  pigeon and seagull (pixel art by Kacper Woźniak, CC BY 4.0).
- The mascot cards show the animals themselves, at each size too. The chosen
  one moves, and so does the one under the pointer.

## 0.4.0

- Much smoother motion: the dock no longer draws at 30 frames a second. It now
  follows your screen (VSync), or a limit of 60, 120, 144, 200 or 240 frames a
  second (Settings > Animations).
- New magnification: icons follow the pointer with no lag, and grow and shrink
  without bouncing.
- The dock comes out and goes away on a spring: turn it around halfway and it
  keeps its momentum. It also answers sooner when the pointer reaches the
  screen's edge.
- When the dock moves to another screen, it is drawn there before it slides in.
- Settings are now in eight pages: Appearance, Dock, Animations, Top bar,
  Mascot, Claude, General and About.
- What's new can be read again at any time, for every version and offline, in
  Settings > About. Its popup now stays until you press "Continue".
- The Claude logo replaces the orange dot in the top bar's drop.
- The top bar can have a background of its own: dark, white, glass or
  transparent (the default, as before), chosen apart from the drop's theme
  (Settings > Top bar).
- Window previews are larger, framed to each window's proportions, and no
  longer shifted to the left of their frame.
- New setting for the dock's padding, the margin around its content: small,
  normal (as before) or spacious (Settings > Dock).
- A slider sets the dock's height above the screen's edge, up to 100 px
  (Settings > Dock). The settings stay open while the dock's size changes.
- Settings are easier to use: a search box finds any setting, choices are large
  cards with a drawing of the result, every setting says what it does, a
  setting that has no effect is greyed out and says why, a changed slider shows
  a Reset button, and the window is larger. It reopens on the page you left.
  Their corners now follow the panel's, with the same margin all round.
- Full width dock: put the icons on the left, in the middle or on the right,
  with the widgets on the opposite side. The bar is lower, and no longer loses
  its ends when the pointer is on it.
- Widgets can be shown without their background (Settings > Dock).
- "Always visible" (was "Reserve space") is now in Settings > Dock.
- Fixed: with the Windows taskbar hidden, maximized windows of Chrome and of
  apps built like it (Electron) left a thin line of wallpaper at the bottom of
  the screen. Maximize an already maximized window again to see it go.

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
