# 0080. The Grimoire: one tree of folders for scenes and presets, at any width

- Status: Accepted (supersedes the Presets tab of [0017](0017-library-drawer-and-presets-tab.md); amends [0049](0049-mini-player.md))
- Date: 2026-12-13

## Context

Scenes and presets lived in two tabs of the left column (0017), each with one level of groups.
With 50 scenes a project became hard to manage:

- each scene card took two lines, so one group filled the column;
- groups were one level deep, so a campaign couldn't be split by chapter and then by place;
- there was no search;
- presets were a tab away from the scenes they're made of, with groups of their own.

Preparing a session also needs more room than the column gives, but scenes are edited only in
the Tapestry (0075), so a bigger "scene library" page must not become a second editor.

The designs are in `pencil/comilito.pen`, page *Explorations*, board "Scenes & presets".

## Options considered

- **A library page like the Library workspace** (a whole screen of scenes): consistent with sounds,
  but it takes the Tapestry away, where scenes are edited, and presets would need a page of
  their own.
- **Keep the two tabs, add nested folders and search to each:** two trees to keep in step,
  and a preset still can't sit next to the scenes it plays.
- **One tree holding both**, with a filter to see only one kind, and a column that can widen.

Fixed widths (snapping to three) were tried first and dropped: any width, with the layout
following the room, is less fiddly to drag and suits every window size.

Presets inside presets came up too: a preset dropped into another one could stay a link, or
add its scenes.

## Decision

**The Grimoire** replaces both tabs (and the mini player's drawer tabs):

- **One tree of folders**, nested as deep as wanted. Each folder lists its folders, then its
  presets, then its scenes, by name (numbers in order: "Session 3" before "Session 10").
- A **scene** is one line: a dot (filled while it's in the Tapestry), its name, what it holds as
  icons with counts, its hotkey. A **preset** has a layers icon instead of the dot (in the accent
  colour while it's loaded), its name in italics and "N scenes".
- **Search** finds scenes by name or by the sounds and videos in them, and presets by name, in
  one list from the whole Grimoire. A **filter menu** next to it:
  - shows scenes and presets, only scenes or only presets, **in their folders** (folders with
    nothing left hide; the rest stay folded or open as they were);
  - narrows to scenes in the Tapestry, in no preset, with video or with a hotkey;
  - **Ignore folders**, a switch that combines with all of the above: one list of what's left
    in the open folder and the folders inside it (the open folder is the one last clicked).
- **Scenes and presets behave alike:** a click selects, a double-click adds the scene on top or
  loads the preset. **A preset is edited from its menu** (Edit), on its page in the Tapestry's
  place (0017). Presets in the tree take no drops; scenes are dragged into the open preset.
  **Dropping a preset into a preset adds its scenes**, as they are in it (on or off): presets
  don't nest for now (a future feature in TODO.md).
- **Any width:** the Grimoire's edge can be dragged to any width (double-click: the default),
  and the window adapts to the room each part gets:
  - wide enough for both (520 px), the Grimoire shows folders on the left and the open
    folder as cards on the right; narrower, the tree;
  - the Effects pad shows while the Tapestry keeps enough room beside it;
  - a Tapestry narrower than 440 px becomes a list (reorder, on/off, remove; entries don't
    open). Opening a scene or preset to edit it then widens the Tapestry to half the window.
  A small **toggle** at the top of the Grimoire shows which of the three it is (tree; folders
  and cards; cards and a Tapestry list) and switches between the default width and half the
  window (F6 does the same). The width is remembered as a share of the window.
- **Save format:** a folder is a path such as `"Barovia/Village"` in the `group` field scenes
  and presets already have. Folders that exist while empty are kept in a new
  `grimoireFolders` list. The old `presetGroups` list is read and merged into it, and no longer
  written. Both are optional fields, so the format version stays 2.
- **Folders are sorted by name**, like the Library's. The order preset groups had is not kept.

## Consequences

- A project of any size fits: folders fold away, and search or the filter find the rest.
- Scenes and presets share folders, so a chapter's folder can hold its scenes and the presets
  built from them.
- Older versions of the app show a nested folder as a group named "Barovia/Village", and lose
  empty preset groups (they read `presetGroups`, which is no longer written).
- New commands: `grimoire_folder_create / rename / move / delete`. The scene and preset group
  commands are gone; `scene_set_group` and `preset_set_group` take a folder path.
- There's no way to order folders by hand; they're by name. Sorting scenes by when they were
  last used (in the designs) needs a new field and is left for later.
