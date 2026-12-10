# 0075. Scenes are edited in place, in the Tapestry and on one shared page

- Status: Accepted
- Date: 2026-12-10

## Context

An expanded Tapestry entry listed every sound of the scene, but only its ambience could be
changed there (role, volume, remove). Everything else (music order, shuffle, video timing,
the "below" switches, transition, hotkey, group) needed the scene editor page, which listed the
same sounds again, added them with `+ Add …` dropdowns, and saved them with Save / Discard.
Two places showed nearly the same thing, and neither did all of it.

Designs compared in `pencil/comilito.pen`, board *Scene review · expanded entry vs. scene
editor*: A (everything inline), B (tabs in the entry), C (mix in the entry, settings in a
popover), D (a slimmer editor page); then A with a big scene (8 tracks, 7 layers, 19
effects): as drawn (~1000 px tall, more than the whole Tapestry), with folding sections, and in
two columns.

## Options considered

- **Everything inline, every list shown:** one place, but a big scene doesn't fit on screen.
- **Tabs, or a settings popover:** compact, but half the scene is a click away.
- **Keep a separate editor, slimmed down:** smallest change, still two lists of the same sounds.
- **Everything inline, in sections that fold to one line:** a small scene shows everything, a
  big one stays readable.

## Decision

- An expanded entry shows the whole scene in sections: **Music**, **Ambience**, **Ambience
  video**, **Effects** (with the video effects). A section folds to a one-line summary (what
  plays, what's next, the first effects). Until the user opens or closes one, a section is open
  when it has 4 items or fewer; Ambience is always open by default (it's the mix played with
  mid-game). A section opens by itself when something is added to it. Which sections are open
  is remembered per scene while the app runs, not saved.
- Music tracks and videos have no volume, so they're **chips that wrap**, numbered in playlist
  order, the playing one filled. Chips are dragged to reorder; their ✕ shows on hover.
- A **footer** holds the settings: Transition, Hotkey, Group, then *Below*: Mute, Duck all,
  the duck level, and *Silence music* / *Hide video* when the scene has none of its own.
- **Every change applies at once** (`update_scene`); there's no draft and no Save.
- The **scene editor page stays** for scenes that aren't in the Tapestry (a new scene, one
  opened from the Scenes list, a preset or a sound), and shows the same component
  (`SceneDetails.svelte`), with its empty sections, so it's clear where things go.
- The `+ Add …` dropdowns are gone. Sounds and videos are dragged in, or **double-clicked in the
  Library**: that adds to the scene open in the editor page if there is one, otherwise to the
  top-most enabled scene, as before ([0067](0067-double-click-adds-to-the-top-scene.md)).
- Renaming from the Tapestry: the entry's menu, *Rename…*.

## Consequences

- One component to maintain instead of two lists that drifted apart.
- Changes can't be discarded any more. A misclick mid-session changes the scene; the controls
  that matter while playing (sliders, roles) already worked this way.
- Every edit sends the whole scene to Rust. Scenes are small, and edits happen at human speed,
  so this is fine; a field-level command can come later if it ever isn't.
- Supersedes the scene part of the in-place editor with Save / Discard from
  [0017](0017-library-drawer-and-presets-tab.md); sounds and presets keep theirs.
