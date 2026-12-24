# TODO

## Bugs



## Feature

### v1.4.0 - The usability update

1. Expand the sample project. Two parts: a small **bundled sample** (inside the app, works offline, enough for the first time experience to show every feature) and a bigger **extended sample** (a `.comilito` file attached to every GitHub release, e.g. v1.4.0, and linked from the website next to the themes; imported with the existing Import, so no new app code). Only public domain, CC0 or CC BY media (see "Free media sources" below).
   * Write the decision record: bundled vs extended sample, extended sample as a release file built from a recipe, same version numbers as the app, licence rules.
   * Bundled sample (done in code, 10 MB): try it in the app. Listen to the levels (the fireplace at 0.7, the rain at 0.8 and 0.5), the outside room, the haunted abbey muting everything below, the candle and the paintings panning, and the Doré video effect (G). The README screenshot still shows the old sample.
   * Extended sample recipe in `extras/sample/`: the project's `comilito.json`, a `sources.json` (URL, page, author, licence, SHA-256 of the original, how it's processed) and a build script that downloads, checks, re-encodes and zips the `.comilito`.
   * Release workflow: build the extended sample and upload it with the AppImage and MSI, so `releases/latest/download/` always has it.
   * Website: a download button for the extended sample, with its size and a link to its credits.
   * Choose the extended sample's content: more music (Battle, Victory, Defeat, Market Day, King's Feast, Rising Moon...), real videos (campfire, hearth, rain, storm, mist, snow, aurora, sea) and more paintings. Watch every clip before picking: modern things in frame (lights, houses, cars) don't fit.
   * Update docs (sample section, CHANGELOG under Unreleased).
2. Create a first time experience.

### v1.5.0 - The plugin update

1. Add ability to have plugins. Ideas:
   * twitch integration;
   * discord integration;
   * video/audio streaming;
   * spotify integration (play songs or playlists instead of music).
   * Roll20 or dedicated map app (idea for another app with the same stack)

### Future releases

1. Nested presets: let a preset hold another preset. Until then, adding a preset to a preset adds its scenes (scene library design in pencil/comilito.pen).


## Free media sources

For the sample project, or anything else that ships media files. The sample passes the files on unchanged, so only **public domain, CC0 or CC BY** will do (CC BY needs a row in CREDITS.md). Always check the licence on each file's own page: it varies from file to file on the same site.

### Usable (licence allows passing the files on)

- **Music (CC0):** RandomMind's fantasy/medieval tracks on OpenGameArt. Collection: "CC0 Audio - Uploader: RandomMind".
  * [The Old Tower Inn](https://opengameart.org/content/medieval-the-old-tower-inn) (tavern, full and loop versions)
  * [King's Feast](https://opengameart.org/content/medieval-kings-feast)
  * [Minstrel Dance](https://opengameart.org/content/medieval-minstrel-dance)
  * [The Bard's Tale](https://opengameart.org/content/medieval-the-bards-tale)
  * [Exploration](https://opengameart.org/content/medieval-exploration)
  * also Battle, Victory Theme, Defeat Theme, Market Day, Rejoicing, Harvest Season, Lament for a Warrior's Soul, Rising Moon, and sea/river wave sounds
- **Music (CC BY 4.0):** Kevin MacLeod, [incompetech.com](https://incompetech.com/) (e.g. "Minstrel Guild", "Master of the Feast"; check each track's licence version). [Fantasy music and drum loops pack](https://opengameart.org/content/fantasy-music-and-drum-loops-pack) (CC BY 4.0).
- **Music (public domain):** [Musopen](https://musopen.org/) recordings (the old sample's Chopin).
- **Ambience (CC0):** [Dungeon Ambience](https://opengameart.org/node/32333), JaggedStone's "Loopable Dungeon Ambience", [good cc0 ambient](https://opengameart.org/content/good-cc0-ambient) (OpenGameArt).
- **Ambience, mixed licences:** [Freesound](https://freesound.org/), filtered by licence. Tavern candidates, licence still to check: [ivolipa's tavern](https://freesound.org/people/ivolipa/sounds/326313), [arnaud coutancier's pub ambience](https://freesound.org/people/arnaud%20coutancier/sounds/435942). [SoundBible](https://soundbible.com/) (many CC BY; the sample's rain and bell).
- **Effects (CC0):** [Kenney's RPG Audio](https://kenney.nl/assets/rpg-audio): 50 small files (doors, footsteps, coins, weapons). Kenney has other CC0 audio packs too.
- **Videos:** Wikimedia Commons, per file: [Videos of fire](https://commons.wikimedia.org/wiki/Category:Videos_of_fire) (incl. burning candles, bonfires), [Videos of bonfires](https://commons.wikimedia.org/wiki/Category:Videos_of_bonfires), [Fire.ogv](https://commons.wikimedia.org/wiki/File:Fire.ogv) (public domain campfire). Other categories: "Videos of rain", waterfalls, sea, fog and so on. US government footage (NASA, NOAA) is public domain. Or film our own and release it as CC0.
- **Videos checked (licence read on each Commons page; clips not watched yet unless noted).** All under `https://commons.wikimedia.org/wiki/File:<name>`. Most are big: cut and re-encode.
  * Fire: `Fire_آتش_01.ogv` (CC0, campfire, 1080p; 02, 05, 08 and 10 are similar), `Valley_Forge_Yule_Log.webm` (PD, NPS, hearth, 28 min), `Feu.ogv` (CC BY 2.0, bonfire), `Candles+camera_dolly.ogv` (PD, many candles), `White_candle_video.webm` (CC0, one candle, 0.5 MB; watched: good).
  * Storm and rain: `Time-lapse_Video-_Winter_Storm_at_Yaki_Point_Grand_Canyon_2014-01-31_(12242435983).webm` (PD), `Rain_Moving_Through_Grand_Canyon_National_Park_(9281641242).webm` (PD), `Overlooking_Browne_Lake_on_a_Calm_Rainy_Morning_in_Late_Autumn.webm` (CC0), `မိုးတိမ်တိုက်.webm` (CC0, storm cloud with thunder). `လျှပ်စီးလက်_မိုးချုန်းသည်.webm` (CC0) was watched: too dark, town lights on the horizon.
  * Mist and forest: `Misty_river.webm` (CC0), `Mazandaran_Province_04.ogv` (CC0, forest), `Lost_Forest_Research_Natural_Area_(44359678475).webm` (PD).
  * Water: `Athirapally_falls.webm` (CC0), `Kullaojan_putous_7.webm` (PD), `Running_Creek.ogv` (CC0), `Шторм_на_Черном_море_Storm_on_the_Black_Sea..webm` (CC BY 3.0, storm waves).
  * Snow: `FluffySnowfallByFence.webm` (CC0), `Slow_falling_across_Lake_Okanagan_near_Maude_Roxby_Wetlands.webm` (CC0).
  * Sky: `Time-lapse_of_Aurora_Borealis_in_Norway.webm` (CC0), `Foggy_Aurora_DSC03334.webm` (CC0), `Northern_Lights_over_Lake_Myvatn.webm` (CC BY 3.0), `Lenticular_cloud_over_Longs_Peak,_Colorado_(time_lapse).ogv` (CC0).
  * Many good fire clips on Commons are CC BY-SA: not usable.
- **Images used as videos (public domain):** paintings and engravings on Wikimedia Commons: Gustave Doré, Caspar David Friedrich, Bruegel, John Martin, medieval manuscripts. Checked PD: Friedrich's *Abtei im Eichwald*, *Der Mönch am Meer*, *Das Eismeer*; Bruegel's *Hunters in the Snow*; Böcklin's *Isle of the Dead III*; Aivazovsky's *The Ninth Wave*; Doré's *Inferno* plate 8 (gate of Hell); *Très Riches Heures*, October.
- **More music checked (CC0, RandomMind):** [Battle](https://opengameart.org/content/medieval-battle), [Victory Theme](https://opengameart.org/content/medieval-victory-theme), [Defeat Theme](https://opengameart.org/content/medieval-defeat-theme), [Market Day](https://opengameart.org/content/medieval-market-day), [Rejoicing](https://opengameart.org/content/medieval-rejoicing), [Harvest Season](https://opengameart.org/content/medieval-harvest-season), [Lament for a Warrior's Soul](https://opengameart.org/content/fantasy-lament-for-a-warriors-soul), [Rising Moon](https://opengameart.org/content/fantasy-rising-moon).
- **Ambience (CC0), fire:** [Fireplace sound loop](https://opengameart.org/content/fireplace-sound-loop) (PagDev, 29 s, seamless), [Fire crackling](https://opengameart.org/content/fire-crackling) (AntumDeluge, 3.5 s).

### Not usable for shipping (free to use, but not to pass the files on)

- [Pixabay](https://pixabay.com/service/terms/): forbids distributing content "on a standalone basis".
- [Pexels](https://www.pexels.com/license/): forbids redistributing unmodified files.
- [Mixkit](https://mixkit.co/), [Coverr](https://coverr.co/): own licences, same problem.
- Sonniss GDC bundles: free to use, but the EULA forbids republishing the raw files.
- Tabletop Audio, [ambient-mixer](https://rpg.ambient-mixer.com/) mixes: not licensed for redistribution.


## Left to do or to check (added by Claude)

### Documented but not built yet

1. Grimoire (decision 0080): folders are sorted by name; ordering them by hand isn't possible. On hold: only if users ask for a custom order.


### Docs out of date

### Other checks

1. Comilito crashes (segfault) when a file chooser returns no local path: rfd 0.17.2's GTK backend passes GTK's result to `CStr::from_ptr` without checking for null (`backend/gtk3/file_dialog/dialog_ffi.rs`). Seen in the Flatpak when the portal failed to register a folder; a network location (gvfs, no local path) may do the same anywhere on Linux. Report it upstream (rfd), or check whether a newer rfd fixes it.
2. ffmpeg is pinned to BtbN's 8.1 release branch (`FFMPEG_BRANCH` in tools.rs, decision 0051) because the 9.0 builds' NVENC needs NVIDIA driver 610+. Raise it once that driver is common.

## Platform Specific Issues/Checks

1. macOS: choose where ffmpeg comes from (decision 0019); the app currently expects one on the PATH.
2. macOS: the OS media controls (decision 0030) compile but are untested.
3. macOS: the video window (decision 0035) is untested: WKWebView play MP4 as well as WebM, the borderless window's drag handle (`data-tauri-drag-region`), fullscreen on a chosen screen, and the asset protocol URLs (`convertFileSrc`).
4. macOS: the progress of downloading part of a video comes from ffmpeg's status line, which it redraws with `\r`. Output is split at `\r` and `\n` (so Windows' `\r\n` works too), and ffmpeg prints the same `time=` everywhere, so it should work; untested.
5. macOS: dropping audio files onto the window (decision 0022) uses a different path from Linux (file contents sent from the webview) and is untested.
6. macOS: choosing the audio output (decision 0032) lists devices through cpal's own hosts there; untested.

7. Adapt the UI to play nicely on mobile. A first design is in pencil/comilito.pen, section "Later · Mobile" (Scenes / Tapestry / Effects tabs, the mixer bar on two rows). On the desktop a narrow window uses the mini player (decision 0049).

8. GPU video encoding (decision 0051) was tested only with NVENC on Linux (RTX 5070 Ti). VA-API (Intel and AMD on Linux), Quick Sync and AMF (Windows) are untested: their quality settings are a bitrate for the picture size, and a failure falls back to the CPU.