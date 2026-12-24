# 0088. An outside room for the scenes below

- Status: Accepted (which scenes' outside rooms count: superseded by 0094)
- Date: 2026-12-15

## Context

With one room for everything (0087), a side room on top of a church scene puts the church's
bells and choir inside the side room. Heard from there, they should still sound like a church,
then come through the wall, muffled. The top scene knows where the listener is, so it can say
how the scenes below it should reach them.

A playing sound can't be moved to another kira track, and a sound's rooms can change while it
plays: the church choir is in the listener's room while the church is the top scene, and behind
a wall once the side room goes on top of it.

## Options considered

- **Each playing sound with its own room**, whose settings glide when the stack changes.
- Shared rooms per category, restarting a sound in another room when it changes: restarted
  streams never line up exactly, so the crossfade would be heard.
- Shared rooms with send tracks, each sound feeding them by adjustable amounts: the direct sound
  wouldn't be muffled, and the send tracks would bypass the category volumes.
- For the sounds below: the outside room *instead of* their own room, or **after** it. Instead of
  it lost the church: the bells came through the wall dry.

## Decision

- The top scene has, besides its environment, an **outside environment**.
- **Rooms stack:** a sound goes through the room of the scene it comes from (the highest enabled
  scene that has it), then, if that's a scene below the top one, through the top scene's outside
  room. Left unset (**keep**, the default), there's no second stage: a sound from below sounds as
  it did in its own scene. The scenes below never change the top scene's own room.
- This holds for **ambience and music** (the music comes from the top-most scene with music,
  which can be one below). **Pad effects** always play in the top scene's room alone, whichever
  scene put them on the pad: they happen where the listener is.
- **Each playing sound has its own room** in two stages (own, then outside), each a filter, an
  echo and a reverb on a sub-track of the category track. When the stack changes, every stage
  glides to its new settings over the transition. A room outlives its handle until its sound has
  faded out.

## Consequences

- A side room over a church sounds like a church heard through a wall, and turning the side
  room off brings the church back around the listener, smoothly.
- Two reverbs per playing sound cost more than one per category, but a few dozen sounds play at
  most, and kira's reverb is light. The echo's buffer is only as long as its delay.
- Only two stages: three scenes deep (a city under a church under a side room), the city comes
  through its own room and the side room's outside, not the church's too.
- New optional field, format version unchanged: `outsideEnvironment` on a scene.
