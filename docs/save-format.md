# Save format

> Status: implemented (format version 1). See decisions [0005](decisions/0005-storage-location-and-hashing.md) and
> [0006](decisions/0006-project-folders.md).

## Projects are folders

Each project is a self-contained folder under `~/Documents/Comilito/` (the OS Documents folder on Windows):

```
~/Documents/Comilito/
└── Curse of Strahd/
    ├── comilito.json
    ├── audio/
    │   ├── music/
    │   ├── ambience/
    │   └── effects/
    └── video/        (only once videos are added, decisions 0035 and 0039)
        ├── ambience/
        └── effects/
```

- Adding a sound **copies** the file into the project's `audio/<category>/` folder.
- Audio files put into `audio/<category>/` (or its subfolders) outside the app are picked up
  automatically as new sounds while the project is open. Deleting a file there marks its sound
  as missing; the missing-audio banner offers to relink it or remove such sounds.
- All paths in `comilito.json` are relative to the project folder.
- Comilito lists projects by scanning `~/Documents/Comilito/` for folders containing `comilito.json`.
- `comilito.json` is written atomically (temporary file, then rename) so that sync tools never
  see a half-written file.

To sync between devices, put the project folders in a synced location. Only changed files are
transferred. Avoid having the same project open on two devices at the same time.

## `comilito.json` (draft)

```json
{
  "formatVersion": 2,
  "id": "prj-3f2a9c1b…",
  "name": "Curse of Strahd",
  "masterVolume": 1.0,
  "categories": {
    "music":    { "volume": 0.8 },
    "ambience": { "volume": 0.6 },
    "effects":  { "volume": 1.0 }
  },
  "sounds": [
    {
      "id": "b3f1c2e0-...",
      "category": "music",
      "name": "Castle Ravenloft",
      "file": {
        "path": "audio/music/castle-ravenloft.ogg",
        "size": 4821330,
        "modified": "2026-11-12T15:04:00Z",
        "sha256": "9f2c...",
        "loudness": { "lufs": -21.4, "peak": 0.89 }
      },
      "volume": 1.0,
      "loop": true,
      "fadeInMs": 2000,
      "fadeOutMs": 2000
    }
  ],
  "scenes": [],
  "stack": [],
  "stackPresets": [],
  "defaults": { "...": "see preferences.md" },
  "backups": { "intervalMinutes": 30, "keep": 1, "includeAudio": false }
}
```

- `scenes`, `stack`, `stackPresets`: see [scenes.md](scenes.md).
- `defaults`: project-wide default levels; see [preferences.md](preferences.md). Per-sound `volume`, `loop`, `fadeInMs`, `fadeOutMs` and `normalize` are optional and inherit from it (`normalize` from `defaults.normalize`, the switch for the sound's category).

- `formatVersion`: bumped on breaking changes. Older versions must still load (migrated on load).
  Adding an optional field (like a scene's `blocksMusic`) isn't a breaking change: older files
  simply don't have it, and older versions of the app ignore it.
- `path`: relative to the project folder.
- `size`, `modified`, `sha256`: used to find missing files. `sha256` may be absent until hashing finishes.
- `loudness`: measured in the background for loudness normalization
  ([0015](decisions/0015-loudness-normalization.md)); absent until measured.

### Format version 2

Version 2 (2026-11-13) only adds optional fields, so version 1 files load unchanged and are
written back as version 2. On each sound:

- `tags`: labels for searching, stored without `#`, lower-case (`["forest", "night"]`).
- `favourite`: `true` for starred sounds (omitted when false).
- `source`: for downloaded audio, `{ url, title, site, downloadedAt, range? }`, where `range` is
  `{ startMs, endMs }` when only part was downloaded (decision 0019).
- `lastUsed`: when the sound was last previewed, played or added to a scene, for "Recent".

On each scene (added 2026-11-14, still version 2):

- `volumes`: `{ music, ambience, effects }`, the category volumes while the scene is on top of the
  stack ([0028](decisions/0028-scene-volumes.md)). Without it, the project's `categories` volumes
  are used, so `categories` now means "the volumes of scenes that don't set their own".
- `ducksAll`: optional, only written when `true`: the scene ducks all the ambience below it,
  whatever the role ([0031](decisions/0031-scenes-that-duck-all-ambience.md)).
- Ambience layers: `role` is always written; a layer without one loads as `foreground`
  ([0029](decisions/0029-every-layer-has-a-role.md)). Older versions of the app read it as before.
- `file.loudness.durationMs`: the length, measured with the loudness. Files measured before
  this existed are measured again in the background.

On each sound and video (added 2026-12-10, still version 2):

- `hotkey`: optional, only written when set. For an effect or a video effect, the key that plays
  it while it's on the pad ([0077](decisions/0077-effect-hotkeys.md)), a `KeyboardEvent.key`
  such as `"q"` or `"F2"`. Older versions of the app ignore it.

On each scene (added 2026-12-09, still version 2):

- `mutesBelow`: optional, only written when `true`: the music and ambience of the scenes below
  go silent while the scene is enabled ([0072](decisions/0072-scenes-that-mute-everything-below.md)).
  Older versions of the app ignore it, so the scene plays there as if it were off.

On each ambience layer (changed 2026-12-10, still version 2):

- `role` is no longer written, and ignored when an older file has it
  ([0076](decisions/0076-no-ambience-roles.md)). Older versions of the app read a layer without
  one as `foreground`, which ducks the same way the new rule does.
- `ducksAll` only matters for a scene without ambience (one with ambience always ducks the
  ambience below).

On the project:

- `id` (added 2026-11-20, still version 2): unique to the project, `prj-` and a random UUID.
  Backups are filed by it ([0058](decisions/0058-backups-filed-by-project-id.md)). Files without
  one get one the first time they're opened (saved at once); a duplicated or imported project
  gets a new one. Older versions of the app ignore it.
- `grimoireFolders` (added 2026-12-13, still version 2): the Grimoire's folders that exist even
  while empty ([0080](decisions/0080-the-grimoire.md)). A folder is a path, parts separated by
  `/` (`"Barovia/Village"`); each scene's and preset's optional `group` is the folder it's in.
  Folders named by a scene or preset, and the folders above them, exist without being listed.
  Older versions of the app show a nested folder as a group named after the whole path.
- `presetGroups`: preset groups from before 0080 (decision 0017). Still read, and merged into
  `grimoireFolders` on load, but no longer written.
- `stackOrigin`: the preset the current stack was loaded from or last saved to, for
  "From … · Modified", Update and Revert.

Library folders aren't stored: they're the subfolders of `audio/<category>/` on disk. Moving a
folder (dragging it onto another folder or its category in the Library, or *Move to* in its
menu) moves it on disk within its category and rewrites the `file.path` of every sound inside.

## Export and import: the `.comilito` zip

To move a project to a computer without a synced folder, export it as a `.comilito` file. This is
a zip of the project folder with the same layout. Export offers one choice:

- **Include audio:** the whole folder is zipped. Audio is stored without compression, since
  mp3/ogg/flac are already compressed.
- **Without audio:** only `comilito.json` is zipped.

Import unpacks the zip into a new folder under `~/Documents/Comilito/` (renamed if that name
already exists). The zip can then be deleted, so nothing is stored twice. Only `comilito.json`
and files under `audio/` are extracted, and paths that would escape the new folder are refused.

### Missing files

After import (or whenever a project is opened), any sound whose file is missing is listed in a
**"Missing audio" dialog**. The user can:

- **Pick a folder:** searched recursively for files with the same name. If several match, `size`
  and then `sha256` break the tie. One folder can fix many sounds at once.
- **Locate a single file:** a file picker for that one sound.
- **Skip:** the sound stays marked as missing and can be fixed later.

Relinked files are **copied** into the project's `audio/` folder, so the project becomes
self-contained again.

## Backups

See decisions [0007](decisions/0007-backups.md) and [0026](decisions/0026-backups-in-app-data.md).
Backups are `.comilito` zips written to `<app data folder>/backups/<Project name> (<id>)/`, where
`<id>` is the first 8 characters of the project's id after `prj-`
([0058](decisions/0058-backups-filed-by-project-id.md)); folders without the id hold backups from
before it, and are left as they are
(`~/.local/share/me.colorcrow.comilito/backups/` on Linux, `%APPDATA%\me.colorcrow.comilito\backups\` on
Windows). Versions before 0026 wrote them to `<projects folder>/Backups/`; they're moved over the
next time Comilito starts.

- every 30 minutes while there are changes, and when the project is closed
- the newest 1 is kept (configurable); the new backup is written before the oldest is deleted
- audio is not included by default (configurable)

Removing a sound asks whether to move its audio to the system trash (default) or delete it permanently.

## Hashing

`sha256` is computed lazily on a background thread:

- The app stays usable, and a status indicator shows progress.
- Results are stored with the file's size and modification time, and recomputed only if the file changes.
- Unfinished work simply resumes on the next launch (sounds without `sha256` are picked up again).
  Quitting mid-hash warns first (decision 0033), but loses nothing.
- Export doesn't wait for hashes (decision 0090): relinking matches by file name and size first, and only needs
  the hash to choose between several same-sized files with the same name.

### Environments (added 2026-12-14, still version 2)

[0087](decisions/0087-environments.md). All optional, so older files load unchanged:

- `environments` on the project: the rooms scenes can use. Missing: the built-in ones (Church,
  Dungeon, Tavern, Behind a wall and others), which are then written on the next save.

  ```json
  { "id": "env-sewer", "name": "Sewer", "reverb": 0.5, "size": 0.88, "damping": 0.6,
    "echo": 0.35, "muffleHz": 3000 }
  ```

  `reverb`, `size`, `damping` and `echo` run from 0 to 1; `echo` is omitted when 0, `muffleHz`
  when the room doesn't muffle.
- `environment` on a scene: an environment id.
- `outsideEnvironment` on a scene: an environment id the music and ambience of the scenes below
  it are heard through, after their own scene's room ([0088](decisions/0088-outside-room.md)).
  Missing: only their own scene's room.
- `ignoresRoom` on a sound: `true` to play it dry in any room.

Older versions of the app ignore them (and drop `environments` when they save).

### Stopping quiet ambience (added 2026-12-24, still version 2)

- `defaults.stopBelow`: ambience quieter than this (0–1, after ducking, times the category
  volume) stops instead of playing unheard ([0095](decisions/0095-stopping-ambience-too-quiet-to-hear.md)).
  `0` turns it off. Missing: `0.05`. Older versions of the app ignore it.

### Recently used scenes (added 2026-12-17, still version 2)

- `lastUsed` on a scene: when it last started playing (turned on in the stack), RFC 3339, for
  the Grimoire's *Scenes used recently* and *Sort by last used*
  ([0091](decisions/0091-recently-used-scenes.md)). Missing: never used, or not since this was
  added. Older versions of the app ignore it.

### Videos (added 2026-11-15, still version 2)

Videos ([0035](decisions/0035-video.md)) only add optional fields, so older files load
unchanged, and a project without videos is written exactly as before (apart from
`defaults.video`, since defaults are always written in full).

- `videos`: written only when there are some. Each is like a sound without the audio settings:

  ```json
  {
    "id": "vid-…",
    "name": "Castle gate at dusk",
    "kind": "ambience",
    "file": { "path": "video/ambience/ravenloft/castle-gate.webm", "size": 412000000, "modified": "…" },
    "info": { "container": "matroska,webm", "codec": "vp9", "width": 1920, "height": 1080,
              "durationMs": 760000, "playsEverywhere": true },
    "tags": ["castle"], "favourite": true, "seamlessLoop": true,
    "source": { "...": "as for sounds" }, "lastUsed": "…"
  }
  ```

  `seamlessLoop`: `true` when the video's end runs straight into its start, so the video window
  loops it without a fade (omitted when false). Otherwise it crossfades into the start again,
  so the jump doesn't show as a hard cut.

  `kind` is `"ambience"` (for scenes' playlists) or `"effect"` (for video effects); missing means
  ambience ([0039](decisions/0039-ambience-videos-and-video-effects.md)). The file is under
  `video/ambience/` or `video/effects/` to match. Projects from before kinds kept videos straight
  in `video/`; they're moved into `video/ambience/` (and the paths updated) the first time the
  project opens.
  `info` is measured in the background with ffprobe and is absent until then.
  `playsEverywhere` is true for WebM with VP8, VP9 or AV1; other videos are offered for
  conversion.

  An entry in `videos` may be an image (added 2026-12-09, still version 2,
  [0074](decisions/0074-images-as-videos.md)): a `.jpg`, `.jpeg`, `.png`, `.webp` or `.gif`
  file, told apart by its extension. Its `info` has the codec ffprobe names (`png`, `mjpeg`...),
  its size, and `playsEverywhere: true`. Two optional fields are only for images:

  - `panZoom`: a slow pan and zoom while it shows. On by default, so it's only written as
    `false`, when turned off.
  - `effectSeconds`: how long it shows as a video effect; missing means 5 seconds.

  Older versions of the app list an image as a video that won't play.

  A video effect can play its own sound (added 2026-12-14, still version 2,
  [0086](decisions/0086-video-effects-with-sound.md)). All optional:

  - `sound`: `true` to play it (missing: picture only).
  - `whileSound`: what the rest of the mix does meanwhile: `"nothing"`, `"duckMusic"` (the
    default, not written) or `"muteAll"`.
  - `soundDuckLevel`: the music's level while ducked (missing: `defaults.duckLevel`).
  - In `info`: `hasAudio` (whether the file has a sound track; missing in files probed before
    it existed) and `audioCodec` (e.g. `"opus"`).

  Older versions of the app ignore them and play the effect muted.
- On a scene, all optional:
  - `video`: `{ "videos": ["vid-…"], "shuffle": false, "switchMinutes": 10, "resume": true }`.
    The three settings are overrides of `defaults.video`; `switchMinutes: 0` plays each video
    to its end. Without `video`, the scene leaves the video of the scenes below showing.
  - `hidesVideo`: `true` to hide the video of the scenes below (only meaningful without `video`).
  - `videoEffects`: video ids for the video effects pad.
- `defaults.video`: `{ "shuffle": false, "switchMinutes": 10, "resume": true }`.
- `backups.includeVideo`: `false` by default; videos are big.

