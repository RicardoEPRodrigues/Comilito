# 0091. Recently used scenes in the Grimoire

- Status: Accepted
- Date: 2026-12-17
- Builds what [0080](0080-the-grimoire.md) left for later (sorting scenes by when they were
  last used)

## Context

In a long campaign the Grimoire holds many scenes, and the ones a GM needs are often the ones
from the last session or two. The Grimoire's designs had a "Recent" filter and a "Recently
used" sort, but scenes didn't remember when they were used: only sounds and videos did, for the
Library's Recent list.

## Decision

- **A scene is used when it starts playing:** when it's on in the stack and wasn't at the
  previous change. That covers adding it to the Tapestry, switching to it, its hotkey, turning
  it on, and loading or inserting a preset where it's on, without each command having to
  remember. Rust keeps the set of scenes that were on (`OpenProject::playing_scenes`) and, in
  `project_changed`, stamps `lastUsed` on the ones that just turned on. Opening a project
  doesn't count as using the scenes already on in it. Editing a scene doesn't either.
- **Save format:** an optional `lastUsed` on each scene (RFC 3339), like sounds'. The format
  stays at version 2. A duplicated scene starts without one.
- **Filter menu:** *Scenes used recently*, beside the other scene filters: scenes used in the
  last 30 days (the Library's Recent window). Like them, it hides presets.
- **Sort:** *Sort by name* (the default) or *Sort by last used*, at the end of the same menu.
  It orders the scenes and presets in each folder, and the flat lists (search, *Ignore
  folders*): the most recently used first, then the never-used ones by name. Folders stay by
  name. A preset counts as used when its most recently used scene was. The sort hides nothing,
  so it doesn't light the filter button and *Show everything* leaves it as it is. The full
  window's choice is remembered; the mini player's drawer has its own, starting by name.

## Consequences

- The project is saved a little more often: turning a scene on now changes the file
  (`lastUsed`), as turning it on already did (`stack`).
- Scenes used before this version have no `lastUsed`, so they count as never used until they
  play again.
- Older versions of the app ignore `lastUsed`, and drop it when they save.
