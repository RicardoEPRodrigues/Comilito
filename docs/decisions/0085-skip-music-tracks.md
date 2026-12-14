# 0085. Skipping music tracks

- Status: Accepted (amends [0030](0030-os-media-controls.md))
- Date: 2026-12-14

## Context

A scene's music is a playlist, played in order or shuffled, one track after another. There was
no way to move on from a track that doesn't suit the moment, or to hear again the one that
just ended, short of editing the playlist or taking the scene out and back in.

## Decision

- **Previous and next** buttons sit beside play and stop, in the mixer bar and the mini player.
  They act on the music playing now: the playlist of the top-most enabled scene with music.
- **Next** moves to the next track in the play order (shuffled or not), wrapping around at the
  end. It's greyed out with a single track.
- **Previous** goes back one track, wrapping around at the start, or starts the track again
  when it's more than 3 seconds in, as music players do.
- The old track fades out and the new one fades in over **0.4 s**: quick, without a click. While
  paused, the switch is immediate and the new track waits, paused, for Space. While stopped,
  or with no music, the buttons are greyed out and do nothing.
- The **OS media controls'** Next and Previous (media keys, headset buttons, the desktop's
  player widget, 0030) do the same.
- One new command, `skip_music(forward)`.

## Consequences

- A track can be skipped mid-session without touching the scene.
- No keyboard shortcut yet: Space and Esc are fixed, and the configurable shortcuts could take
  one if it's wanted.
- Skipping in a covered (paused) scene's music isn't possible: only the music playing now.
