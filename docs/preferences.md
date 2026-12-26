# Preferences

> Status: accepted ([decision 0012](decisions/0012-preferences.md)).

Settings live at two levels:

| Level | Stored in | Applies to | Opened from |
|---|---|---|---|
| **App preferences** | `preferences.json` in the OS config folder (`~/.config/comilito/` on Linux, `%APPDATA%\comilito\` on Windows) | this computer: app behaviour, plus the starting defaults for **new** projects | *Preferences* window (the header's menu) |
| **Project defaults** | `comilito.json` (`defaults`) | every scene and sound in this project that doesn't set its own value | *Project settings* window (the header's menu) |

### How a value is resolved

```
sound / scene value  →  if not set: project default  →  (always set; copied from app preferences when the project is created)
```

- Scenes and sounds store a value **only when it differs** from the project default. Changing
  a project default updates everything that inherits it. In the editor, inherited values are
  shown greyed out, with a "reset to default" button on overridden ones.
- Project defaults are always written in full to `comilito.json`. A project therefore sounds the
  same on every computer, whatever that computer's app preferences are.
- App preferences never change an existing project. They only seed new ones. A button in
  *Project settings* ("Reset to my app defaults") copies them over explicitly.

## Preferences window

### Levels (defaults for new projects)

| Setting | Default |
|---|---|
| Ducking level | 30% |
| Master volume | 100% |
| Music / Ambience / Effects category volume (for scenes without their own) | 80% / 60% / 100% |
| New sound volume | 100% |
| Scene transition time | 2.5 s |
| Stop ambience below (ducked, times the Ambience volume; 0% = never) | 5% ([0095](decisions/0095-stopping-ambience-too-quiet-to-hear.md)) |
| Loudness normalization | on for music and ambience, off for effects; target −18 LUFS ([0015](decisions/0015-loudness-normalization.md)) |

### Sound defaults per category (defaults for new projects)

| Setting | Music | Ambience | Effects |
|---|---|---|---|
| Loop | on | on | off |
| Fade in | 2 s | 1.5 s | 0 s |
| Fade out | 2 s | 1.5 s | 0 s |
| Shuffle playlist | off | — | — |

### Playback (this computer)

| Setting | Default |
|---|---|
| Audio output device | system default (follows the desktop). Or one of the outputs the desktop lists; if it isn't connected, the system default is used ([0032](decisions/0032-choosing-the-audio-output.md)) |
| Pause / resume fade (Space) | 0.3 s (a short fade avoids clicks) |
| Stop all fade (Esc) | 1 s |

### Projects and backups

| Setting | Default | Level |
|---|---|---|
| Projects folder | `~/Documents/Comilito`. *Move to…* moves every project to another folder (backups stay in the app data folder, decision 0026); *Choose…* only changes where Comilito looks (decision 0023) | this computer |
| Open the last project at start | off (also a switch on the home screen) | this computer |
| Welcome answered (`welcomed`) | off until the first start's welcome, which offers the guided tour, is answered. Not in the window: *Take the tour*, under *More* on the home screen, starts the tour any time ([0096](decisions/0096-guided-tour.md)) | this computer |
| App menu (AppImage on Linux only) | *Add…*, *Update…* or *Remove…* the launcher and icons that put Comilito in the desktop's app menu; each asks first ([0065](decisions/0065-appimage-in-the-app-menu.md)) | this computer |
| At start, offer to add Comilito to the app menu, or to update it (`behaviour.askAppMenu`) | on. The offer's *Don't ask again* turns it off | this computer |
| Window size, position and maximised state | remembered from the last run (1280×800, centred, the first time) | this computer, in `.window-state.json` next to `preferences.json` |
| Mini player | off. Left on when quitting, the app starts in it again; `.mini-player.json` next to `preferences.json` keeps the full window's size and place (and the pin) meanwhile ([0049](decisions/0049-mini-player.md)) | this computer |
| Backup interval | 30 min | default for new projects |
| Backups to keep | 1 | default for new projects |
| Include audio in backups | off | default for new projects |

### Behaviour

| Setting | Default |
|---|---|
| When adding a scene that's already in the stack | ask (other choices: always move, always duplicate) |
| When removing a sound | ask (other choices: always move to trash) |
| When loading a preset over an unsaved tapestry | ask (other choice: always replace without saving) |
| Closing a window with unsaved changes (✕ or Esc) | ask (other choices: save, discard). The window's Cancel button always discards. |
| Warn when quitting during downloads, fingerprinting or a backup (also while moving the projects folder) | on ([0033](decisions/0033-resuming-downloads-and-quit-warning.md)) |
| Check for a new version at start (`checkForUpdates`): asks GitHub once per run and, if there's a newer release, shows a notice. The AppImage and the Windows install get an **Update** button, which installs it and restarts ([0071](decisions/0071-in-app-updates.md)); other copies get a Download button to the website | on ([0066](decisions/0066-checking-for-new-versions.md)) |

### Video ([0035](decisions/0035-video.md))

| Setting | Default | Level |
|---|---|---|
| Use videos (the whole feature) | on | this computer |
| Screen for the video window | the main screen. Fullscreen goes to it everywhere; on Wayland a window that isn't fullscreen can't be moved by the app and has to be dragged there (decision 0045) | this computer |
| Open the video window in fullscreen | off | this computer |
| Picture | fill the window (crop the edges); or show the whole picture | this computer |
| Crossfade between videos | 1 s | this computer |
| Keep the video playing while the sound is paused (Space; Esc still blanks it) | on | this computer |
| Decode videos on the GPU (NVIDIA, Linux) | on. Applies from the next start ([0052](decisions/0052-gpu-video-decoding-preference.md), [0054](decisions/0054-gpu-video-decoding-by-default.md)) | this computer |
| Video resolution when downloading | up to 1080p | this computer |
| Videos that may not play | ask (other choices: always convert, never convert) | this computer |
| Convert videos with | Automatic: the first GPU that works, else the CPU (other choices: a GPU found on this computer, CPU only) ([0051](decisions/0051-gpu-video-encoding.md)) | this computer |
| Switch videos every | 5 min (0 = play each to its end) | default for new projects |
| Coming back to a video | resume where it left off | default for new projects |
| Shuffle videos | off | default for new projects |
| Include videos in backups | off | default for new projects |

### Shortcuts

| Setting | Default |
|---|---|
| Remove the top scene from the tapestry | Backspace (any key except Space, Esc and /; or none) |
| Restart the interface (decision 0044) | F5. Works with a dialog open, and in a text field when the key doesn't type anything. In the video window it restarts only that window |
| Widen or narrow the Grimoire (decision 0080) | F6: from the default width to half the window, and from any wider width back |

Fixed, not in this list: Space (pause), Esc (stop all), / (search), and Ctrl+Z / Ctrl+Shift+Z
or Ctrl+Y (undo, redo; [0092](decisions/0092-undo-and-redo.md)).

### Appearance

| Setting | Default |
|---|---|
| Theme | follow system (light / dark) |
| Interface size | 100% (50%–200%; also Ctrl + / Ctrl − / Ctrl 0 outside Preferences). Scales the main window only, not the video window ([0048](decisions/0048-interface-scale.md)) |

## Project settings window

Shows the same **Levels** and **Sound defaults per category** sections, plus **Backups**, but for
the open project. These values are stored in `comilito.json` under `defaults` and `backups`.

## Data

App `preferences.json` (`src-tauri/src/prefs.rs`), with its defaults:

```json
{
  "formatVersion": 1,
  "projectsFolder": null,
  "openLastProject": false,
  "recentProjects": ["/home/me/Documents/Comilito/Curse of Strahd"],
  "otherProjects": ["/media/me/Drive/Campaigns/Tomb of Annihilation"],
  "playback": { "outputDevice": null, "pauseFadeMs": 300, "stopFadeMs": 1000 },
  "behaviour": {
    "duplicateInStack": "ask",
    "removeSound": "ask",
    "unsavedChanges": "ask",
    "replaceUnsavedTapestry": "ask",
    "warnOnQuit": true,
    "askAppMenu": true,
    "checkForUpdates": true
  },
  "shortcuts": { "removeTopScene": "Backspace", "restartInterface": "F5", "toggleGrimoireWidth": "F6" },
  "appearance": {
    "mode": "system",
    "theme": "codex",
    "lightTheme": "codex",
    "darkTheme": "ironwood",
    "accent": "theme",
    "customAccent": "#7a4fb5",
    "capitals": true,
    "watermark": true,
    "rules": true,
    "blackletter": true,
    "scale": 1.0
  },
  "video": {
    "enabled": true,
    "screen": null,
    "fullscreen": false,
    "fit": "cover",
    "crossfadeMs": 1000,
    "downloadHeight": 1080,
    "convert": "ask",
    "keepPlayingWhenPaused": true,
    "encoder": "auto",
    "gpuDecode": false
  },
  "newProjectDefaults": { "...": "masterVolume, categories, defaults and backups, as in a project" }
}
```

- `projectsFolder: null` means the default, `~/Documents/Comilito`.
- `recentProjects` and `otherProjects` are written only by Rust. `otherProjects` lists project
  folders opened from outside the projects folder (*Open a project folder…*, decision 0042), so
  the home screen shows them; omitted when empty. *Remove from list* takes one out.
- `playback.outputDevice`: the chosen output's id (for example
  `pulseaudio:alsa_output.usb-…-stereo`), or `null` for the system default.
- `shortcuts` values are `KeyboardEvent.key` names (`"Backspace"`, `"Delete"`, `"x"`); `""` turns
  the shortcut off.
- `appearance.mode` is `"system"` (follow the desktop's light/dark, using `lightTheme` /
  `darkTheme`) or `"fixed"` (always `theme`). `accent` is `"theme"`, `"desktop"` or `"custom"`
  (then `customAccent` is used). See [themes.md](themes.md).
- `appearance.scale` is the interface size, `1.0` = 100%; values outside 0.5–2.0 are brought
  within it on load.
- Missing fields get their defaults, so older files still load. Files from before themes existed
  had `appearance.theme` set to `"system"`, `"light"` or `"dark"`; these are migrated on load.

Project `comilito.json`:

```json
"defaults": {
  "duckLevel": 0.3,
  "transitionMs": 2500,
  "soundVolume": 1.0,
  "categories": {
    "music":    { "loop": true,  "fadeInMs": 2000, "fadeOutMs": 2000, "shuffle": false },
    "ambience": { "loop": true,  "fadeInMs": 1500, "fadeOutMs": 1500 },
    "effects":  { "loop": false, "fadeInMs": 0,    "fadeOutMs": 0 }
  },
  "normalize": { "music": true, "ambience": true, "effects": false, "targetLufs": -18 },
  "stopBelow": 0.05
}
```

In scenes and sounds, `duckLevel`, `transitionMs`, `volume`, `loop`, `fadeInMs` and `fadeOutMs`
become **optional**: if a field is missing, the project default is used.
