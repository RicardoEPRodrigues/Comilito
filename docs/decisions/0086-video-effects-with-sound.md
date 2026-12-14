# 0086. Video effects can play their own sound

- Status: Accepted (amends [0002](0002-audio-in-rust.md) and [0035](0035-video.md))
- Date: 2026-12-14

## Context

A video's own sound was never played (0035): conversions, trims and downloads dropped it, and
every `<video>` in the video window was muted. For a video effect (a dragon's roar, a
lightning strike, a short clip shown to the players) the sound is often half the effect.

Decision 0002 keeps every sound in Rust (kira), because the webview's audio depends on the
GStreamer plugins each Linux distribution installs. kira can't decode the sound inside a WebM
(Opus or Vorbis in Matroska) anyway, and keeping it in step with the picture would need the two
players to start together.

## Options considered

- **Extract the sound to its own file and play it in Rust**, next to the video: keeps 0002, and
  the mixer's volumes and ducking apply as to any sound. But a second file per video, and the
  sound and picture start separately (a few tens of milliseconds apart).
- **Unmute the video effect in the video window:** sound and picture always in step, one file;
  the webview plays the sound, so it depends on the webview's codecs and ignores Comilito's
  chosen output (0032). Rust can still set its volume and duck the rest.
- **Leave videos silent.**

## Decision

**Video effects** (not ambience videos) can keep their sound, and the **video window plays it**,
unmuted, as an exception to 0002:

- **Choosing it:** adding video effects (Add files, or dropping files on Video effects) and
  downloading one from a URL have a **With sound** checkbox, off by default. It's also on each
  video effect's page in the Library (*Play its sound*), so it can change later. Images have no
  sound.
- **Keeping it:** a video effect with sound keeps its first sound track through conversion and
  trimming, as **Opus** in the WebM (the others still drop it). A URL download fetches the best
  sound track too: WebM picture with WebM (Opus) sound stays WebM; anything else is merged into
  an MKV, which is then offered for conversion like any video that may not play. ffprobe now
  says whether a file has a sound track (`hasAudio`, `audioCodec`), and the page warns when it
  has none.
- **Its volume:** Rust works it out and sends it with the mix (`mix.videoSound`): the master
  volume times the **Ambience volume of the scene** whose pad the effect is on (the top-most
  enabled one). The window follows it while the effect plays.
- **The rest of the mix**, per video effect (*While it plays*): everything keeps playing, **the
  music ducks** (the default; to the project's duck level, or its own), or **all other sound
  goes silent** (music, ambience and effects). Rust does this on the category tracks as the
  effect starts, and undoes it when it ends, is stopped, or the window closes.
- Its page in the Library previews it with its sound too, at the master volume.
- If the webview refuses to play the effect with sound, it plays muted, so the picture still
  shows, and the problem is logged.

## Consequences

- One file per video effect, and its sound is always in step with its picture.
- The effect's sound goes to the system's default output, not the one chosen in Preferences ›
  Audio (0032), and doesn't go through kira (no normalization, no fades of its own).
- A video effect left unconverted (an MP4 with AAC sound, say) may play silent on Linux
  without extra GStreamer plugins; the page says so, and converting keeps the sound as Opus.
- Turning a video effect's sound on after a conversion or trim without sound finds no sound
  track: it has to be added or downloaded again with sound.
- New fields (all optional, format version unchanged): on a video, `sound`, `whileSound`,
  `soundDuckLevel`; in its `info`, `hasAudio`, `audioCodec`.
