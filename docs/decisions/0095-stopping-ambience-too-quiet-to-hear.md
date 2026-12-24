# 0095. Ambience too quiet to hear stops, below a project setting

- Status: Accepted
- Date: 2026-12-24

## Context

Ducking multiplies (docs/scenes.md): a few scenes stacked on top leave the ambience at the bottom
at a few percent, and a scene that mutes everything below leaves it at 0. Those layers kept
playing: decoding, and since environments (0087, 0088) each through its own two room stages, a
filter, an echo and a reverb each, which run whether anyone hears them or not. The owner asked
for sounds that are too quiet to be stopped, with a project setting for where "too quiet" is.

## Options considered

- **Keep playing everything:** a muted layer comes back exactly where it was, but a deep stack
  costs as much as if every layer were heard.
- **Pause instead of stopping:** the stream keeps its place, but its rooms stay, and they're
  most of the cost.
- **Stop it, and start again when it's louder:** frees everything. It comes back from the start
  of its file, fading in, which for looping ambience (rain, wind, a crowd) isn't noticed.
- **What counts as quiet:** the layer's volume after ducking, times the category volume of the
  top scene (what the Ambience track is set to). The master volume is left out, so turning the
  whole app down never stops sounds. Loudness normalization is left out too: it evens files
  out, it doesn't say how loud the layer is meant to be.

## Decision

- A project setting, `defaults.stopBelow` (*Stop ambience below*, in the Levels of Project
  settings and Preferences), default **5%**; 0% turns it off.
- In the target mix, an ambience layer whose volume after ducking, times its category's volume
  in the top scene, is below it leaves the mix: the engine fades it out over the transition and
  drops its rooms. When it's above again, it starts like any layer entering the mix.
- Only ambience. Music is never ducked by the stack (a scene silences it or it plays), and
  effects are one-shots.
- `layerVolumes` keeps every layer, so the Tapestry still shows how far down a stopped one is.

## Consequences

- Layers under a *Mute* scene stop (unless the setting is 0%), so taking the Mute scene off
  starts them from the beginning instead of resuming them.
- A layer hovering around the setting while a volume is dragged starts and stops; each is a
  fade, so it's heard as the sound coming and going, not a click.
- New field in `defaults`, with a default when missing: no format version bump.
