# 0072. A scene can mute the music and ambience below with one switch

- Status: Accepted
- Date: 2026-12-09

## Context

A DM sometimes wants a scene to cut off everything under it: a dream sequence, a sudden silence
before a jump scare, a scene in a sealed vault. It was possible, but it took three settings:
*Silence the music of the scenes below* (only offered to scenes without music, since a scene with
music already covers the music below), *Duck all the ambience below*, and a duck level of 0%.
Nothing said that those three together meant "mute".

## Options considered

- **A preset button that sets the three existing settings:** no save-format change, but the
  scene still reads as three settings, and changing the duck level later quietly undoes it.
- **A new switch, `mutesBelow`:** one setting that says what it does. While it's on, the two
  switches it covers are shown on and greyed out.
- **What it mutes:** only the sound (music and ambience), or also the effects pad and the video
  of the scenes below. Effects are played by hand, so a DM who leaves one on the pad wants it
  available; the video has its own *Hide the video* switch.

## Decision

- A scene may have `mutesBelow: true`. While it's enabled, no music from the scenes below plays,
  and every ambience layer below plays at volume 0, whatever its role and whatever this scene's
  `duckLevel`. Only written when true; no format version change.
- It doesn't touch the effects pad or the video of the scenes below.
- The switch is at the top of the scene editor, since it's about the whole scene rather than its
  music or ambience. The Tapestry shows a *Mute* status on the scene.

## Consequences

- The mix rules gain one case: a muting scene counts as a scene that blocks music, and as one
  that ducks every layer below to 0.
- Older versions of the app ignore the field, so the scene plays there as if it were off.
- Muted ambience keeps looping silently (like a 0% duck), so it fades back in where it is.
