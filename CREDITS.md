# Credits

Comilito is made by Ricardo Rodrigues — [colorcrow.me](https://colorcrow.me/) ·
[GitHub](https://github.com/RicardoEPRodrigues). The same information is shown in the app's
About window (`src/components/About.svelte`); keep the two in sync.

## Made with AI

Comilito was created with the help of AI: most of its code and documentation were written by
[Claude](https://www.anthropic.com/claude) (Anthropic), through Claude Code, with Ricardo
Rodrigues directing the design, making the decisions and testing the app.

## Sample media

Bundled in `src-tauri/resources/sample/` and copied into a new project when the user starts
from the sample (built by `src-tauri/src/sample.rs`).

| File | Work | Author / source | Licence |
|------|------|-----------------|---------|
| `music/the-old-tower-inn.mp3` | [Medieval: The Old Tower Inn](https://opengameart.org/content/medieval-the-old-tower-inn) | RandomMind, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `music/minstrel-dance.mp3` | [Medieval: Minstrel Dance](https://opengameart.org/content/medieval-minstrel-dance) | RandomMind, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `music/exploration.mp3` | [Medieval: Exploration](https://opengameart.org/content/medieval-exploration) | RandomMind, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `music/battle.mp3` | [Medieval: Battle](https://opengameart.org/content/medieval-battle) | RandomMind, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `effects/victory.mp3` | [Medieval: Victory Theme](https://opengameart.org/content/medieval-victory-theme) | RandomMind, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `ambience/fireplace.ogg` | [Fireplace Sound Loop](https://opengameart.org/content/fireplace-sound-loop) | PagDev, OpenGameArt | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `ambience/heavy-rain.mp3` | [Heavy Rain Wind](https://soundbible.com/2217-Heavy-Rain-Wind.html) | Daniel Simion, SoundBible | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| `effects/door-open.ogg`, `door-close.ogg`, `coins.ogg`, `creak.ogg`, `draw-blade.ogg` | `doorOpen_1`, `doorClose_1`, `handleCoins`, `creak1`, `drawKnife1` from [RPG Audio](https://kenney.nl/assets/rpg-audio) | Kenney ([kenney.nl](https://kenney.nl/)) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `effects/tolling-bell.mp3` | [Tolling Bell](https://soundbible.com/2206-Tolling-Bell.html) | Daniel Simion, SoundBible | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| `video/ambience/candle.webm` | [White candle video](https://commons.wikimedia.org/wiki/File:White_candle_video.webm) | Jahobr, Wikimedia Commons | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `video/ambience/hunters-in-the-snow.jpg` | [Hunters in the Snow](https://commons.wikimedia.org/wiki/File:Pieter_Bruegel_the_Elder_-_Hunters_in_the_Snow_(Winter)_-_Google_Art_Project.jpg) (1565) | Pieter Bruegel the Elder, Wikimedia Commons | Public domain |
| `video/ambience/abbey-in-the-oakwood.jpg` | [Abbey in the Oakwood](https://commons.wikimedia.org/wiki/File:Caspar_David_Friedrich_-_Abtei_im_Eichwald_-_Google_Art_Project.jpg) (1809–1810) | Caspar David Friedrich, Wikimedia Commons | Public domain |
| `video/effects/gate-of-hell.jpg` | [Inferno, Plate 8: Abandon all hope ye who enter here](https://commons.wikimedia.org/wiki/File:Gustave_Dor%C3%A9_-_Dante_Alighieri_-_Inferno_-_Plate_8_(Canto_III_-_Abandon_all_hope_ye_who_enter_here).jpg) | Gustave Doré, Wikimedia Commons | Public domain |

All files were renamed. The music, *Heavy Rain Wind*, *Tolling Bell* and the fireplace loop were
re-encoded to a lower bitrate (MP3 80 kbps, or Ogg Vorbis), and the paintings scaled down (the
engraving's white margin cropped), to keep the app small; nothing else was changed. CC0 and
public-domain works need no credit; they're listed so their source can be found.

## Images

- The app icon, a skeletal pale horse in the style of medieval manuscript illumination, is original
  artwork generated with AI in [Pencil](https://pen.dev) and cleaned up for Comilito. There are
  two versions: a simplified mark, used at every size, and a decorated icon kept for later use.
  The sources are in `src-tauri/icons/source/` and the design file in `pencil/`.
- Interface symbols are Unicode emoji, drawn by the system's fonts.

## Downloaded tools

Comilito downloads these on first use, into its own data folder (decision 0019):
[yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense) and
[FFmpeg](https://ffmpeg.org) (GPL release builds from [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)).
They run as separate programs; Comilito doesn't link to them.

## Inspiration

- [Ascapes Mixer](https://github.com/ilyaly/ascapes-mixer) by ilyaly (MIT), and
  [dnd-soundboard](https://github.com/carolinabras/dnd-soundboard) by carolinabras. Comilito is an
  independent implementation, not a fork of either.

## Built with

[Tauri](https://tauri.app), [kira](https://github.com/tesselode/kira),
[Symphonia](https://github.com/pdeljanov/Symphonia), [Svelte](https://svelte.dev),
[Lucide](https://lucide.dev) icons (ISC), the UnifrakturMaguntia, Grenze Gotisch, Pirata One,
MedievalSharp and Inter fonts (SIL Open Font Licence, bundled via [Fontsource](https://fontsource.org)),
and the other
open-source libraries listed in `src-tauri/Cargo.toml` and `package.json`, each under its own licence.
