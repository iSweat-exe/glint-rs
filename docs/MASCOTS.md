# Mascots

A mascot is a folder holding `mascot.json` and one PNG strip per animation:
the frames side by side, **one image pixel per art pixel**, transparent
background. Glint shows each art pixel 2 to 5 px wide (before Windows' scaling),
as chosen in Settings.

```json
{
  "name": "My mascot",
  "cell": [23, 24],
  "ground": 22,
  "animations": {
    "idle":  { "fps": 3 },
    "walk":  { "fps": 6 },
    "sleep": { "fps": 2.2 },
    "react": { "fps": 9 },
    "happy": { "fps": 10 }
  }
}
```

- `cell`: width and height of one frame, up to 64.
- `ground`: the row the feet stand on, from 0 at the top.
- `faces`: `"right"` or `"left"` for a mascot drawn in profile: Glint mirrors
  it when it walks the other way. Leave it out for one seen from the front.
- `animations`: each needs `<name>.png`. Only `idle` is required; a missing
  one shows `idle`:
  - `walk` while it moves, `sleep` when the PC has been left for a minute;
  - `react` on a click, `dizzy` after three quick ones, `happy` when an app
    notifies;
  - `limit` when an AI limit is nearly used up, `music` while something plays,
    `late` between midnight and 5;
  - `held` while the user carries it, `work` while Claude Code works;
  - `call` while Claude Code waits for a permission, `compact` while it
    compacts its context (both need the hooks, Settings › Claude; `happy` and
    `dizzy` also mark a turn that ended well or badly);
  - `jump` for hops (and before a parachute), `chute` under the parachute.
    Without these pictures the mascot stays on the ground.
It can be picked up and dropped: from high it comes down by parachute. With
nothing going on it fades away for a minute or three now and then; a
notification, music, a limit or Claude Code at work brings it back.

- `pauses`: names of other animations of yours, played at random between two
  walks, e.g. `"pauses": ["coffee", "read"]` (listed in `animations` too).

**For yourself:** put the folder in `%APPDATA%\Glint\mascots\<name>\` and pick
it in Settings (restart Glint if Settings was open).

**With Glint:** put it in `crates/ui/glint-assets/assets/mascots/<name>/`, with
a `CREDITS.md` saying whose art it is and under which licence. It is embedded
at the next build; no code changes.
