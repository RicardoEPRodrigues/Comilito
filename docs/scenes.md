# Scenes

> Status: accepted ([0008](decisions/0008-scenes.md), [0010](decisions/0010-scene-stack.md),
> [0011](decisions/0011-stack-ui-and-presets.md)).

## Sounds vs. scenes

- **Sounds** are the project's library: an audio file plus its default settings (volume, loop,
  fades), in one of three categories: Music, Ambience, Effects.
- **Scenes** are saved mixes that say what plays together:
  - **Music:** an optional playlist (one or more tracks, optional shuffle).
  - **Ambience:** an optional set of layers, each with its own volume in this scene.
  - **Effects:** the sounds shown on the quick-access pad for this scene.

The same sound can appear in many scenes at different volumes. A scene may contain only music,
only ambience, or both.

## The scene stack

What plays is decided by a **stack of scenes**. Any scene can go anywhere in the stack, there's
no limit on its depth, and each entry can be **enabled or disabled** without removing it.
Disabled entries keep their position but are ignored when working out the mix.

```
  ┌──────────────────────┐
  │ ☑ Combat             │  ← top: drums, battle clash, goblin chatter
  ├──────────────────────┤
  │ ☐ Rain   (disabled)  │  ← kept in place, not playing
  ├──────────────────────┤
  │ ☑ Forest             │  ← birds, wind, stream (no music)
  ├──────────────────────┤
  │ ☑ Travelling music   │  ← bottom: music only
  └──────────────────────┘
```

The stack is **saved in the project**, so each session starts from where the last one ended.
On opening a project the stack is loaded but **paused**; press Space to start.

### Music

Only the **top-most enabled scene that has music** plays its music. Music from lower scenes fades
out and **pauses**, and resumes where it left off when it's uncovered. This includes when the scene
covering it is disabled. Music is never ducked.

A scene without music normally lets the music below play through. With **`blocksMusic`** set
(*Silence music*, under *Below* at the bottom of an expanded scene), it covers the music below like a music
scene would, so nothing plays (useful for a tense silence). Music in scenes above it still plays.

### Muting everything below

A scene with **`mutesBelow`** set (*Mute*, under *Below* at the bottom of an expanded scene)
silences the music and ambience of every enabled scene below it while it's enabled, whatever
its own `duckLevel` ([0072](decisions/0072-scenes-that-mute-everything-below.md)).
It covers *Silence music* and ducking the ambience below with a duck level of 0, in one switch. Its own music and ambience play, and scenes above it play and duck
it as usual. The effects pad still lists the effects of the scenes below, and their video still
shows (a scene's *Hide the video of the scenes below* switch does that).

Muted music pauses like covered music. Muted ambience keeps looping at volume 0, so it fades
back in where it is when the muting scene is disabled or removed.

### Ambience and ducking

Every enabled scene **ducks** the ambience of the enabled scenes below it to its `duckLevel`
(default **30%**: a layer plays at 30% of its volume). Ducking multiplies, once per enabled
scene above that ducks the layer:

| Stream (40%) with… | Effective volume |
|---|---|
| nothing above | 40% |
| 1 scene above | 40% × 30% = 12% |
| 2 scenes above | 40% × 30% × 30% = 3.6% |

Each scene uses its own `duckLevel`, so a scene with `duckLevel` 0.5 above one with 0.3 gives 40% × 0.3 × 0.5 = 6%.

Which scenes above duck a layer ([0076](decisions/0076-no-ambience-roles.md)):

| Scene above… | Effect |
|---|---|
| has ambience of its own | ducked to its duck level |
| has no ambience, with **Duck ambience** on (`ducksAll`) | ducked to its duck level |
| has **Mute** on (`mutesBelow`) | silent, whatever the duck level |
| has no ambience (music only, say) | not ducked by this scene |

To keep a layer playing at full volume under a scene, set that scene's duck level to 100%.

A layer that ends up too quiet to hear **stops** instead of playing unheard, and starts again
(from the beginning, fading in) when it's louder ([0095](decisions/0095-stopping-ambience-too-quiet-to-hear.md)).
"Too quiet" is below the project's *Stop ambience below* level (default 5%), measured after
ducking and times the top scene's Ambience volume, but not the master volume. Layers under a
*Mute* scene stop too. A stopped layer doesn't cost anything, its rooms included; the
Tapestry still shows the level it would play at. 0% turns this off.

### Volumes

The **top-most enabled scene** sets the Music, Ambience and Effects volumes for everything that
plays, including music coming from a scene below it. A tavern scene on top of travelling music
can turn that music down while it's there. When the top scene changes, the volumes fade over its
transition, and the mixer bar's sliders glide along. A scene that has no volumes of its own uses the project's. The master volume is
project-wide ([0028](decisions/0028-scene-volumes.md)).

### Effects pad

Shows the effects of every enabled scene in the stack, top scene first. Clicking an effect plays
it; clicking it again while it's still playing stops it (with its fade-out).

Drag the column's left edge to any width (double-click it for the default); the width is
remembered. The buttons take one column at the default width, each full width, and two, three
or four as the column gets wider ([0083](decisions/0083-resizable-effects-column.md)).

### Video

Scenes can have videos ([0035](decisions/0035-video.md), [video.md](video.md)). The same rule
as music decides what the video window shows: the top-most enabled scene with videos. A scene
without videos lets the video below show through, unless its *Hide the video of the scenes
below* switch is on (a black screen). Video effects of every enabled scene are listed under the
effects pad. Esc blanks the video; Space pauses only the sound, the video keeps playing
([0038](decisions/0038-video-keeps-playing-on-pause.md); a preference brings back pausing both).

### Environments

A scene can put its sounds in a room: a church, a cave, a tavern, behind a wall
([0087](decisions/0087-environments.md)). The *Environment* setting, the first row of an expanded scene's
settings, picks one of the project's environments. Like the category volumes, only the top-most
enabled scene's setting counts for its own sounds and every effect on the pad (from whichever
scene): they play in its environment, and a top scene with none leaves them dry, whatever the
scenes below have. Music and ambience from a scene below play in that scene's environment.

*Scenes below heard* (on the same row; *Outside* in the save file) adds a second room for the
music and ambience coming from the scenes below it, after their own ([0088](decisions/0088-outside-room.md)): a Side room scene with *Behind a
wall* outside, on top of a Church scene, makes the choir sound like a church heard through a
wall. Every enabled scene above a sound that sets one counts, so a Rain scene on *keep* above the
side room still hears the church through the wall, and a door outside on top of that muffles it
more ([0094](decisions/0094-outside-rooms-from-any-scene-above.md)). The rooms are folded into
one: their muffling compounds (a wall and a door: a little duller than the wall; two walls: much
duller), and the strongest reverb and echo are kept. With no scene above setting one, sounds
only go through their own scene's room. A layer the top scene has
too plays in the top scene's room. When the stack changes, the sounds glide to their new rooms.
A sound marked *Ignore the scene's environment* in the sound editor always plays dry.

Environments are made and tuned in the Library's *Environments* tab
([0089](decisions/0089-environments-tab.md)), where a sound can loop through one while its knobs
turn. Every project starts with the same built-in set; *Restore built-ins* brings back deleted
ones.

### Same sound in several scenes

A sound plays only once. If several enabled stack entries contain it, the **highest** entry's
volume (after its own ducking) is used. This also covers the same scene added twice.

### Example

| Sound | Stack: Music + Forest | + Combat on top |
|---|---|---|
| 🎵 Travelling theme (Music) | ▶ playing | ⏸ paused |
| 🎵 Battle drums (Combat) | — | ▶ fades in |
| 🌲 Birds (Forest, 80%) | 80% | 24% (ducked to 30%: Combat has ambience) |
| 🌲 Wind (Forest, 50%) | 50% | 15% |
| 🌲 Stream (Forest, 40%) | 40% | 12% |
| ⚔️ Battle clash (Combat, 80%) | — | 80% |
| ⚔️ Goblin chatter (Combat, 60%) | — | 60% |

Disabling or removing Combat restores the left column.

## Stack presets

A **preset** is a saved stack (its entries, order and enabled state) with a name, for example
"Forest ambush" or "Tavern night".

- **Save stack as preset** stores the current stack.
- **Load preset** (right-click → *Replace stack*) replaces the whole stack.
- Replacing a stack that isn't saved in a preset (loading a preset, switching to one scene,
  clearing) first offers to save it. Not when the only difference from its preset is which
  scenes are on or off: that's playing the stack, not editing it. Adding, removing or
  reordering scenes still asks.
- **Dragging a preset** into the stack inserts its scenes at the drop position.

## The Grimoire

The left column ([0080](decisions/0080-the-grimoire.md)): every scene and preset in one tree of
folders. Each folder lists its folders, then its presets, then its scenes, by name.

```
  Grimoire  50 scenes · 9 presets               [▌▌]
  [Search scenes, presets or sounds   ] [filter]
  ▾ Sessions                                     4
      ≣ Session 3 · Arrival in Barovia     4 scenes
  ▾ Barovia                                      8
      ≣ A quiet night in Barovia           3 scenes
      ● Castle gate              ♪1 ≋2 ⚡3     [C]
      ○ Church of Barovia        ♪1 ≋2
  ▸ Vallaki                                     10
    ○ Silence                                  [0]
  [+ New scene] [New preset] [New folder]
```

- A **scene**: a dot (filled while it's in the tapestry), its name, what it holds, its hotkey.
  What it holds shows only when the whole name fits beside it: widen the Grimoire to see it.
  Double-click adds it on top; drag it into the tapestry, or drop sounds and videos on it.
- A **preset**: a layers icon (in the accent colour while it's loaded), its name in italics and
  how many scenes it has. Double-click loads it; dragging it into the tapestry inserts its
  scenes; right-click → *Edit* opens it in the Tapestry's place.
- A click selects a scene or preset. Clicking a folder opens or folds it and makes it the
  **open folder**.
- **New preset** saves the tapestry as a preset. **New scene** and **New folder** put it at the
  top level, or in the open folder when the Grimoire is wider.

Its **width** is free: drag its edge (double-click it for the default), or use the toggle at
its top right (or **F6**) to go between the default width and half the window. The window
adapts to the room:

| Room | Grimoire | Tapestry | Effects |
|---|---|---|---|
| Default width | the tree | full | shown |
| Wider (from 520 px) | folders, and the open folder as cards | full, editable | shown while there's room |
| So wide the Tapestry is under 440 px | folders and more columns of cards | a list: reorder, on/off, remove; entries don't open | hidden |

The toggle shows which of the three it is. Opening a scene or a preset to edit it while the
Tapestry is a list widens the Tapestry to half the window.
The width and the open folder are remembered.

The mini player's drawer has the same tree, search and filter menu, with a filter of its own
([0081](decisions/0081-filter-menu-everywhere.md)); there, *Ignore folders* lists the whole
Grimoire.

A scene card's decorated capital is tinted by its letter: eight muted hues mixed into the
theme's gold ([0082](decisions/0082-capitals-tinted-by-letter.md)). Being in the tapestry is
shown by the name and dot in the accent colour, not by the capital.

## Controls

The stack is the focus, and it's driven mainly by drag and drop.

| Action | How |
|---|---|
| Add a scene | drag it from the list into the stack, at any position (top, bottom, between two scenes) |
| Add a sound to a scene | drag it from the Sounds tab onto the scene in the stack (music joins the playlist, ambience becomes a layer, effects go on the pad) |
| Add a sound or video to the top scene | double-click it in the Library drawer (or its quick search): it goes to the top-most enabled scene of the stack, or to the scene open on the scene page ([0075](decisions/0075-scenes-edited-in-place.md)) |
| Folders | scenes and presets share the Grimoire's folders, nested as deep as wanted (see [The Grimoire](#the-grimoire)). ⋯ on a folder (or right-click it): new scene here, new folder inside, rename, move up a level, delete (what's in it moves up a level). A scene's or preset's menu has *Move to folder*; or drag it onto a folder, or onto anything in a folder. Folders can be dragged into other folders, or onto empty space for the top level |
| Find a scene | type in the Grimoire's search field (names, and the names of the sounds and videos in scenes): one list from the whole Grimoire. The filter button next to it shows only scenes or only presets (in their folders), or scenes in the tapestry, used recently (last 30 days), in no preset, with video or with a hotkey; *Ignore folders* turns any of these into one list of what's in the open folder and the folders inside it. At its end, *Sort by name* or *Sort by last used* (the most recently played first; folders stay by name; [0091](decisions/0091-recently-used-scenes.md)) |
| Widen the Grimoire | drag its edge to any width, or the toggle at its top right / **F6** (Preferences › Behaviour › Shortcuts) for half the window and back. Double-click the edge for the default width |
| Import audio files | drop them onto the window from the file manager; after choosing a category and folder, copies go into the project |
| Remove a sound from a scene | expand the entry in the stack and press ✕ next to the layer, or on the track, video or effect chip (it shows on hover); the sound stays in the library |
| Edit a scene's sound or video | double-click it in an expanded scene (a layer's name, or a track, video or effect chip), or right-click it → *Edit in the Library*: the Library opens on it |
| Reorder a playlist or the effects | expand the entry and drag the chips |
| Rename a scene | right-click its entry → *Rename…*, or its name on the scene page |
| Reorder | drag an entry within the stack |
| Enable / disable | the checkbox on the entry, or middle-click or Ctrl-click the entry |
| Enable / disable several | middle-click (or Ctrl-click) an entry and drag up or down: every entry covered becomes the opposite of the first one's state (a disabled first entry turns them all on). Applied on release, with one fade ([0073](decisions/0073-sweeping-to-enable-scenes.md)) |
| Remove | × on the entry, or drag it out of the stack |
| Remove the top scene | **Backspace** (can be changed in Preferences › Behaviour › Shortcuts) |
| Undo, redo | the arrows in the header, or **Ctrl+Z** and **Ctrl+Shift+Z** (or Ctrl+Y). Every change can be undone, the Tapestry's too; the tooltip names it. Not deleting a file or cropping over one ([0092](decisions/0092-undo-and-redo.md)) |
| Add on top | right-click a scene → *Add on top* |
| Switch stack | right-click a scene → *Switch stack to this scene* (the stack becomes just this scene) |
| Replace with preset | double-click a preset, or right-click it → *Load* |
| Edit a preset | right-click it → *Edit*: it opens in the Tapestry's place. Drag scenes into it; a preset dragged into it adds its scenes (presets don't nest) |
| Scene hotkey | not in the stack → added on top; in the stack → toggles enabled/disabled |
| Touch screen | hold a scene, preset, entry, sound, video or chip for a moment until it lifts, then drag it as with a mouse. A quick swipe still scrolls; a tap is a click; held and let go without moving opens its menu ([0079](decisions/0079-touch-drag-and-drop.md)) |
| Effect hotkey | set on the effect (sound editor) or video effect (its page in the Library); right-click a pad button → *Edit in the Library*. While the effect is on the pad, its key does what clicking its button does; otherwise nothing. Pad buttons show their key. A key used twice: Preferences shortcut first, then a scene, then an effect ([0077](decisions/0077-effect-hotkeys.md)) |
| Pause / resume | **Space** pauses everything (positions kept); Space again resumes |
| Stop all | **Esc** fades everything out and resets positions; the stack is kept |
| Skip a music track | the previous / next buttons beside play and stop (mixer bar, mini player), or the media keys. Next goes to the next track of the playing music's playlist; previous goes back one, or starts the track again when it's more than 3 s in ([0085](decisions/0085-skip-music-tracks.md)) |
| Change a volume | drag its slider, or scroll over it: 5% per wheel notch, 1% with Shift. Works on the mixer bar, the mini player, a scene's layers (in the stack and on the scene page), and the Volume fields of the sound editor |

**Duplicates:** adding a scene that's already in the stack asks:
*"Forest is already in the stack. Move it here / Add a duplicate / Cancel."*

### How a change is applied

Every operation works the same way:

1. Change the stack.
2. Compute the **target mix** from the enabled entries: for every sound, whether it plays and
   at what volume, using the rules above.
3. Move the audio engine from the current mix to the target mix with fades. Sounds already
   playing never restart; they only change volume, pause or resume.

The fade time is the `transitionMs` of the scene being added, removed or toggled. For a switch
or preset load it's the top scene's.

## UI layout (draft)

```
┌ Library ─────────────────┬ Stack ────────────────────────────┬ Effects ───────┐
│ PRESETS                  │ ▲ top                             │ [Goblin screech]│
│  ▸ Forest ambush         │ ┌───────────────────────────────┐ │ [Sword hit]     │
│  ▸ Tavern night          │ │ ⠿ ☑ Combat     🎵▶ ⚔️×2     ✕ │ │ [Arrow]         │
│                          │ ├───────────────────────────────┤ │ [Twig snap]     │
│ SCENES                   │ │ ⠿ ☐ Rain       disabled      ✕ │ │                 │
│ Wilderness               │ ├───────────────────────────────┤ │                 │
│  ▸ Forest      ── drag ──▶ │ ⠿ ☑ Forest     🌲×3          ✕ │ │                 │
│  ▸ Rain                  │ ├───────────────────────────────┤ │                 │
│ Battle                   │ │ ⠿ ☑ Travelling 🎵⏸           ✕ │ │                 │
│  ▸ Combat                │ └───────────────────────────────┘ │                 │
│                          │ ▼ bottom                          │                 │
│ [+ New scene]            │ [Save stack as preset]            │                 │
└──────────────────────────┴───────────────────────────────────┴─────────────────┘
 ⏯ Space   Master ▮▮▮▮▮▮▯   Music ▮▮▮▮▯   Ambience ▮▮▮▯   Effects ▮▮▮▮▮
```

- **Grimoire** (left): presets and scenes in folders (for example "Wilderness", "Session 3"); see
  [The Grimoire](#the-grimoire).
- **Stack** (centre): top of the stack at the top. `⠿` is the drag handle. Clicking an entry
  expands it to show and edit the whole scene ([0075](decisions/0075-scenes-edited-in-place.md)):
  - sections **Music**, **Ambience** (each layer's *effective* volume and a live slider),
    **Ambience video** and **Effects** (with the video effects). A section folds to one line
    saying what plays; it's open by default when it has 4 items or fewer (Ambience always), and
    opens by itself when something is added to it.
  - music tracks and videos are numbered chips in playlist order, the playing one filled; drag
    to reorder. Shuffle and the video timing sit on the section's heading.
  - a footer: Transition, Hotkey, Group, then *Below*: Mute, the duck level, and
    *Duck ambience* / *Silence music* / *Hide video* when the scene has none of its own.
  - every change applies at once. A scene that isn't in the stack is edited on its **scene
    page** (Edit in the Grimoire, a new scene, a preset), which shows the same sections.
- **Effects pad** (right): buttons for the enabled scenes' effects, in a column whose width can
  be dragged.
- **Mixer bar** (bottom): play/pause, the project's master volume, and the top scene's Music,
  Ambience and Effects volumes (labelled with its name; with no enabled scene, the project's).
- **No Play / Edit mode:** everything is always editable ([0021](decisions/0021-no-play-edit-mode.md)).
- **Live sliders** in an expanded stack entry change that layer's volume in its scene directly
  (and are saved), so there's no separate "save current mix to scene" step. The same goes for
  everything else in an expanded entry and on the scene page.

## Data (draft, in `comilito.json`)

```json
"scenes": [
  {
    "id": "scn-music",
    "name": "Travelling music",
    "hotkey": "1",
    "music": { "tracks": ["snd-travel-1", "snd-travel-2"], "shuffle": true },
    "ambience": [],
    "effects": [],
    "duckLevel": 0.3,
    "transitionMs": 3000
  },
  {
    "id": "scn-forest",
    "name": "Forest",
    "group": "Wilderness",
    "hotkey": "2",
    "music": null,
    "ambience": [
      { "sound": "snd-birds",  "volume": 0.8 },
      { "sound": "snd-wind",   "volume": 0.5 },
      { "sound": "snd-stream", "volume": 0.4 }
    ],
    "effects": ["snd-twig"],
    "duckLevel": 0.3,
    "transitionMs": 2500
  },
  {
    "id": "scn-combat",
    "name": "Combat",
    "group": "Battle",
    "hotkey": "F1",
    "music": { "tracks": ["snd-battle-drums"], "shuffle": false },
    "ambience": [
      { "sound": "snd-clash",   "volume": 0.8 },
      { "sound": "snd-goblins", "volume": 0.6 }
    ],
    "effects": ["snd-screech", "snd-sword", "snd-arrow"],
    "duckLevel": 0.3,
    "transitionMs": 1500
  }
],
"stack": [
  { "id": "stk-1", "scene": "scn-music",  "enabled": true },
  { "id": "stk-2", "scene": "scn-forest", "enabled": true },
  { "id": "stk-3", "scene": "scn-combat", "enabled": true }
],
"stackPresets": [
  {
    "id": "pre-1",
    "name": "Forest ambush",
    "stack": [
      { "scene": "scn-music",  "enabled": true },
      { "scene": "scn-forest", "enabled": true },
      { "scene": "scn-combat", "enabled": true }
    ]
  }
]
```

- `music`: `null` when the scene has no music, which leaves lower music playing.
- `blocksMusic`: optional, only written when `true`. For a scene without music: silence the music
  of the scenes below while this scene is enabled.
- `ducksAll`: optional, only written when `true`. For a scene without ambience: duck the ambience
  below anyway, as a scene with ambience always does ([0031](decisions/0031-scenes-that-duck-all-ambience.md),
  [0076](decisions/0076-no-ambience-roles.md)).
- `mutesBelow`: optional, only written when `true`. Silence the music and ambience of every scene
  below, whatever the duck level ([0072](decisions/0072-scenes-that-mute-everything-below.md)).
- `duckLevel`: the volume this scene leaves the ambience below it at (0.3 = 30%; 1 = no ducking; 0 = silence).
  Optional: if missing, the project default is used (see [preferences.md](preferences.md)).
- `volumes`: optional, `{ "music": 0.3, "ambience": 0.9, "effects": 1.0 }`. The category volumes
  while this is the top-most enabled scene. If missing, the project's `categories` volumes are used.
- Layers in files from before [0076](decisions/0076-no-ambience-roles.md) also have a `role`
  (`foreground`, `background` or `supporting`); it's ignored.
- `stack`: ordered **bottom to top**. Each entry has its own `id`, so a scene can appear twice.
  It's saved automatically (debounced) whenever it changes.
