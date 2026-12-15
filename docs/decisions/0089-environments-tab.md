# 0089. The Library's Environments tab

- Status: Accepted
- Date: 2026-12-15

## Context

Environments (0087, 0088) started with a fixed set written in the code. A GM wants to tune
them for their table and make their own, and needs to hear a change to judge it: the numbers
alone say little about how a room sounds.

## Options considered

- Environments in Project settings, as a list with sliders.
- **A third tab in the Library workspace**, next to Sounds and Videos, laid out like them:
  filters on the left, the list in the middle, an editor on the right.
- Sliders, or **knobs** like on a mixing desk.
- Hearing changes: only through the scenes that use the environment, or with **a sound looping
  through the unsaved draft**.

## Decision

- **An Environments tab** in the Library. The tab row now shows the open tab's name and count,
  and only the icon of the others, so three tabs fit in the column.
- Left: *New environment*, a search, and *All* / *In scenes* / *Unused*. Every project starts
  with the same built-in environments; **Restore built-ins** adds back any that were deleted,
  as they first were, and leaves edited ones alone.
- Middle: the environments by name, each with a one-line summary, the number of scenes using
  it, a dot when something in the tapestry plays in it, and a button to listen through it.
- Right: the editor, with a draft saved or discarded from the context bar like a sound.
  **Knobs** for reverb, size, damping and echo, and a muffle knob (100 Hz to 8 kHz on a
  logarithmic scale) turned on with a switch. Drag up or down (Shift: fine), scroll, or use the
  keys; double-click goes back to the saved value.
- **Listen with**: a Library sound loops through the draft (a sub-track of the main track, like
  the other previews), following every knob as it turns; *Dry* plays it without the room to
  compare. Leaving the editor stops it.
- Deleting an environment that scenes use asks first; those scenes are then left without one
  (or on *keep*, for the scenes below).
- The built-in ids are sent with the state (`builtinEnvironments`), to mark them and count them.

## Consequences

- Environments can be shaped by ear, without a scene playing.
- The draft is only heard through *Listen with*: scenes using it change when it's saved.
- New commands: `create_environment`, `update_environment`, `delete_environment`,
  `restore_environments`, `preview_environment`. The save format doesn't change.
