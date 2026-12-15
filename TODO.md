# TODO

## Bugs

* In the duck percentil in the scene details, if I click up or down and it reaches 30 (the default) it resets to 0 and the next up click goes to 5.

## Feature

### v1.2.2


### v1.3.0 - The Audio update

1. Add sound post-effects to make sounds appear as if they are in a certain environment. Echo for caves, reverb for churches, etc.
2. Double clicking a sound/video on a scene in the tapestry should open the library page on that item. Right click should also show an option.

### v1.4.0 - The usability update

1. Expand the sample project.
2. Create a first time experience.
3. Nested presets: let a preset hold another preset. Until then, adding a preset to a preset adds its scenes (scene library design in pencil/comilito.pen).

### v1.5.0 - The plugin update

1. Add ability to have plugins. Ideas:
   * twitch integration;
   * discord integration;
   * video/audio streaming;
   * spotify integration (play songs or playlists instead of music).
   * Roll20 or dedicated map app (idea for another app with the same stack)


## Left to do or to check (added by Claude)

### Documented but not built yet

1. Grimoire (decision 0080): folders are sorted by name; ordering them by hand isn't possible.
2. Grimoire: the designs have a "Recent" filter and "Recently used" sort for scenes, which need
   scenes to remember when they were last used (a new optional field).


### Docs out of date

### Other checks

1. Comilito crashes (segfault) when a file chooser returns no local path: rfd 0.17.2's GTK
   backend passes GTK's result to `CStr::from_ptr` without checking for null
   (`backend/gtk3/file_dialog/dialog_ffi.rs`). Seen in the Flatpak when the portal failed to
   register a folder; a network location (gvfs, no local path) may do the same anywhere on Linux.
   Report it upstream (rfd), or check whether a newer rfd fixes it.
2. ffmpeg is pinned to BtbN's 8.1 release branch (`FFMPEG_BRANCH` in tools.rs, decision 0051)
   because the 9.0 builds' NVENC needs NVIDIA driver 610+. Raise it once that driver is common.

## Platform Specific Issues/Checks

1. macOS: choose where ffmpeg comes from (decision 0019); the app currently expects one on the PATH.
2. macOS: the OS media controls (decision 0030) compile but are untested.
3. macOS: the video window (decision 0035) is untested: WKWebView play
   MP4 as well as WebM, the borderless window's drag handle (`data-tauri-drag-region`),
   fullscreen on a chosen screen, and the asset protocol URLs (`convertFileSrc`).
4. macOS: the progress of downloading part of a video comes from ffmpeg's status
   line, which it redraws with `\r`. Output is split at `\r` and `\n` (so Windows' `\r\n` works
   too), and ffmpeg prints the same `time=` everywhere, so it should work; untested.
5. macOS: dropping audio files onto the window (decision 0022) uses a different path
   from Linux (file contents sent from the webview) and is untested.
6. macOS: choosing the audio output (decision 0032) lists devices through cpal's own
   hosts there; untested.

7. Adapt the UI to play nicely on mobile. A first design is in pencil/comilito.pen, section
   "Later · Mobile" (Scenes / Tapestry / Effects tabs, the mixer bar on two rows). On the desktop
   a narrow window uses the mini player (decision 0049).

8. GPU video encoding (decision 0051) was tested only with NVENC on Linux (RTX 5070 Ti). VA-API
   (Intel and AMD on Linux), Quick Sync and AMF (Windows) are untested: their quality settings are
   a bitrate for the picture size, and a failure falls back to the CPU.