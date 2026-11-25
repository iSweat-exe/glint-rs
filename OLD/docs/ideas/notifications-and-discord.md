# Parked: notification badges and Discord status

Two ideas that need something outside the code first. Notes for when we pick them up.

## Notification badges on dock icons

**Goal:** an unread count on Discord, Mail, Teams… icons, like macOS.

**API:** `Windows.UI.Notifications.Management.UserNotificationListener`
(`RequestAccessAsync`, `GetNotificationsAsync`, `NotificationChanged`). Windows
itself asks the user for access, so consent is handled by the OS.

**Blocker:** the listener needs the `userNotificationListener` capability,
which only an app with *package identity* can declare. Glint ships as an NSIS
installer (no identity), so the API refuses.

**Path forward:**
1. Give Glint identity with a *sparse package* (an MSIX manifest with
   `AllowExternalContent`, registered by the installer next to the existing
   install) — or ship Glint itself as MSIX.
2. Both need the package signed with a code-signing certificate trusted on the
   user's PC (an OV/EV certificate, or the Microsoft Store signing).
3. Declare `<uap3:Capability Name="userNotificationListener"/>`, call
   `RequestAccessAsync` from a user action (a button in Settings), then map each
   notification's `AppInfo.AppUserModelId` to a dock icon.

**Fallback without identity (not chosen):** count taskbar buttons that flash
(`FlashWindowEx` / `HSHELL_FLASH` via a shell hook). Coarse: a flash, not a count.

## Discord: status and voice channel

**Goal:** show your Discord status and the voice channel you're in.

**Blocker:** reading that needs Discord's local RPC with the `rpc` /
`rpc.voice.read` scopes. Discord keeps these scopes for apps it approves; an
unapproved app works for at most 50 test users it lists by hand. Fine for
development, not for a product on sale.

**Path forward:**
1. Create the Glint application in the Discord Developer Portal.
2. Ask Discord for RPC approval, explaining the read-only use.
3. Until then, only *Rich Presence* (showing "Using Glint" on the user's own
   profile) is open to everyone. It writes a status; it reads nothing.
