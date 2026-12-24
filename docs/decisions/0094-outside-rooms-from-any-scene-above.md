# 0094. Outside rooms add up: every scene above counts, folded into one room

- Status: Accepted (supersedes the "top scene only" part of 0088)
- Date: 2026-12-24

## Context

Decision 0088 gave only the **top** scene's outside room a say: a sound from a scene below went
through its own room, then the top scene's outside room, and a top scene left on *keep* meant no
second stage at all.

That breaks as soon as an overlay goes on top. The sample's "Locked out in the rain" is a
tavern, *Outside the inn* (Behind a wall outside) above it, and *Rainy night* on top. The rain is
weather, not a place: it leaves the outside room on *keep*. But because it's the top scene, the
wall below it stopped counting, and the tavern's music played as if the listener were inside.
The owner reported it as a bug, and asked whether the rooms above a sound could simply
accumulate.

## Options considered

- **Keep 0088:** every overlay would have to repeat the outside room of the scene below it, and
  forgetting it silently lifts the wall.
- **Only the highest scene above that sets one:** fixes the overlay case, but with a wall and a
  door above a sound, one of them is ignored.
- **Chain a stage per outside room:** the most faithful. But kira fixes a track's effects when
  it's made and can't move a playing sound, so each sound would need a fixed number of stages
  up front (say four), and kira's reverb and echo run even when dry: about 6 million operations
  a second per stage, so 100–150 stages for a busy stack, on the audio thread, all the time,
  for a rare case. Chained reverbs mostly blur into each other anyway.
- **Fold every outside room above into the one outside stage:** no extra cost, no limit on how
  many. The rooms' distinct tails in a row are lost, their combined muffling isn't.

## Decision

- A sound (music or ambience) from a scene goes through its own scene's room, then through the
  outside rooms of **every enabled scene above it that sets one**. A scene on *keep* adds
  nothing. The top scene's own sounds have no outside room, and pad effects play in the top
  scene's room alone, as before.
- The mix lists those rooms (bottom to top; the same room twice counts twice), and the audio
  engine folds them into the sound's single outside stage (`Environment::merged`):
  - **Muffling compounds** like filters in a row: `1 / cutoff² = 1 / a² + 1 / b² + …`. A wall
    (500 Hz) and a door (1500 Hz) come to about 474 Hz; two walls to about 354 Hz. Rooms that
    don't muffle add nothing.
  - **Reverb, size, damping and echo:** the strongest of them.

## Consequences

- Overlays (weather, a combat layer) can go on top without undoing the room below them, and
  rooms stack: a door outside a side room with a wall outside it muffles more than either.
- Projects that relied on a top scene on *keep* to cancel an outside room below it sound
  different: the wall now stays. To hear the sounds below as they are, turn the scene with the
  outside room off.
- Stacked rooms don't get quieter, only duller: environments have no loudness setting.
- The Environments tab marks every outside room a sound goes through as in use.
- No save format change. The mix's `outside` (sent to the interface) becomes a list.
