# 0076. Ambience layers have no roles: a scene with ambience ducks all the ambience below

- Status: Accepted
- Date: 2026-12-10
- Supersedes [0029](0029-every-layer-has-a-role.md); narrows [0031](0031-scenes-that-duck-all-ambience.md)

## Context

Every ambience layer had a role, Foreground, Background or Supporting (0029). A scene above
ducked a layer only if it had a layer with the same role, so a background drone could play on
under a scene whose layers were all foreground. In use, the roles were hard to understand
(why does this layer get quieter and that one not?) and rarely worth setting: most layers stayed
Foreground, which already meant "any scene with ambience ducks it". *Duck all the ambience below*
(0031) was there to get round the roles, and *Mute everything below* (0072) covers the strong
case.

## Options considered

- **Keep the roles, explain them better:** the rule stays as hard to predict while playing.
- **Remove the roles:** one rule to remember. A layer that should keep playing under a scene can
  still do so: set that scene's duck level to 100%, or put the layer in the scene above too
  (the same sound plays once, at the highest entry's volume).

## Decision

Remove the roles. An enabled scene **with ambience of its own ducks all the ambience of the
enabled scenes below it** to its duck level. A scene **without** ambience ducks nothing, unless
its `ducksAll` switch is on (*Duck ambience*, shown in the scene's footer only when it has no
ambience), or it mutes everything below.

Save format: layers are written without `role`. A `role` in an older file is ignored when it
loads (serde skips unknown fields), so no format version bump. An older version of the app
opening a newer file reads every layer as Foreground, which under its rules ducks exactly like
the new rule, so mixes sound the same there.

## Consequences

- Simpler mix rule (`mix.rs`) and UI: no role picker, no `set_layer_role` command.
- Existing projects can sound different: a Background or Supporting layer that used to escape a
  scene above is now ducked by it. The fix is the duck level of the scene above.
- `ducksAll` now only matters for scenes without ambience.
