# 0087. Environments: putting the sounds in a room

- Status: Proposed (the behaviour is built; the Library tab to edit environments is still being designed)
- Date: 2026-12-14

## Context

A GM wants the same music, ambience or effects to sound as if they're heard in a church, a cave
or a tavern, or muffled through a wall, without preparing a separate recording for each place.
In audio terms that's a reverb (the room's tail), sometimes a distinct echo, and a filter for
muffling. kira, which plays every sound (0002), has these effects built in, and their settings
can glide while sounds play.

## Options considered

- **Algorithmic reverb, echo and filter (kira's own effects):** cheap, every setting can change
  live, no new dependency. A little generic next to a recording of a real space.
- **Convolution reverb** with recordings of real spaces (impulse responses): the most realistic,
  but needs a custom kira effect, an FFT crate and freely licensed recordings. A possible later
  step.
- Where the room comes from: a live control in the mixer bar, each sound, or **each scene**.
- With scenes stacked: **one room at a time (the top scene's)**, or each sound in its own scene's
  room (a mixer track per playing sound).

## Decision

- An **environment** is a named set of settings: *reverb* (how much of what's heard is the
  room), *size* (how long the tail lasts), *damping* (soft surfaces dull the tail sooner), *echo*
  (repeats, every 260 ms; more echo means louder and more repeats) and *muffle* (a low-pass filter's cutoff). Each project keeps its own
  list (`environments`), starting with the built-in ones (Church, Cathedral, Great hall, Cave, Deep
  cavern, Canyon, Dungeon, Sewer, Tavern, Small room, Forest, Behind a wall, Behind a door,
  Underwater), deliberately strong while the behaviour is tested.
- A **scene can have an environment**. As with the category volumes, **the top-most enabled
  scene sets the room** of its own sounds and of the pad's effects; sounds from the scenes below
  keep their own scene's room (see 0088). A top scene without one means no
  room for them: a scene below never lends it its room (trying that, a cave scene coloured the
  scene put above it). Changing room glides over the scene's transition (at least half a
  second). Sounds from the scenes below can get a room of their own: see
  [0088](0088-outside-room.md).
- A **sound can ignore the room** (in the sound editor): for a recording that already has its
  room in it, like a cave ambience. It takes effect the next time the sound starts.
- **In the engine**, a sound plays through a room: a sub-track of its category track with a
  filter, an echo and a reverb, all dry when there's no environment. Inside the category track,
  the room follows the category volume. Sounds that ignore the room skip it, and previews stay
  dry. (0088 gives each playing sound its own room.)
- Environments will get a tab of their own in the Library (create, duplicate, delete, a few
  knobs), designed first in `pencil/comilito.pen`.

## Consequences

- The same scene content sounds different in different places, with no extra files.
- Only the top scene's settings count, so a scene's room is predictable from the scene alone.
- kira fixes an echo's delay when it's made, so every environment echoes at the same rate.
- The wet/dry mix crossfades, so a very wet room makes the direct sound a little quieter.
- New optional fields, format version unchanged: `environments` on the project (missing: the
  built-in ones), `environment` on a scene, `ignoresRoom` on a sound.
