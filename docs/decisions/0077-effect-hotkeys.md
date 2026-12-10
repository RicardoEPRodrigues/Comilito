# 0077. Effects and video effects have hotkeys, set on the effect, working while it's on the pad

- Status: Accepted
- Date: 2026-12-10

## Context

Scenes have hotkeys, but effects, the thing a game master fires most often mid-game, could only
be played by clicking their pad button. Reaching for the mouse at the moment a door slams is too
slow.

## Options considered

- **On the effect itself** (the sound or video in the Library): set once, the same key in every
  scene. One optional field, like a scene's `hotkey`.
- **Per scene, on its pad:** the same effect could have a different key in each scene, but each
  scene's `effects` list would change from ids to objects (a migration), and the same sound
  could answer to several keys at once.
- **Automatic, by position on the pad** (Q W E R …): nothing to set up, but a key moves whenever
  scenes are turned on or off, so it can't be learnt.

And when the key is pressed while the effect isn't on the pad: play it anyway (a global
soundboard key), or do nothing.

## Decision

- A **sound effect** or **video effect** has an optional `hotkey`, set in the Library (the sound
  editor for an effect, the video's page for a video effect). Right-clicking a pad button
  offers *Edit in the Library*.
- The key works **only while the effect is on the pad** (one of its scenes is enabled in the
  tapestry), and does what clicking its button does: a sound effect starts, or stops if still
  playing; a video effect plays in the video window.
- Scenes and effects share one set of keys. Space, Esc and / stay fixed. If a key is used twice,
  the Preferences shortcut wins, then a scene, then an effect; every hotkey field warns when its
  key is already taken.
- Pad buttons show their key.
- A duplicated sound or video starts without a hotkey, like a duplicated scene.

## Consequences

- The pad stays the list of what's available: a stray key does nothing when its effect isn't
  part of the scene.
- Save format: an optional `hotkey` on sounds and videos, only written when set. No version bump;
  older versions of the app ignore it.
- A key on a sound that later moves out of the Effects category (or a video that becomes an
  ambience video) is kept but does nothing, since only pad effects answer to keys.
