# 0073. Middle-click drag enables or disables several scenes, applied on release

- Status: Accepted
- Date: 2026-12-09

## Context

Middle-click (or Ctrl-click) on a Tapestry entry toggles that one scene. Turning several on or
off, for example everything above the base scene, took one click each, and each click faded
the audio on its own.

## Options considered

- **Paint as you go:** every entry the pointer touches changes at once. Immediate, but the audio
  fades several times during one gesture, and passing over an entry by mistake changes it.
- **A range, shown while dragging and applied on release:** the entries between the first one
  and the pointer show their new state; moving back takes entries out of the range again.
  Releasing applies them all as one change, with one fade.

## Decision

- Middle-click, or Ctrl-click (Cmd on macOS), on an entry and drag. The first entry decides:
  every entry in the range gets the opposite of its state. A click without dragging toggles
  that entry, as before. Same in the mini player.
- Entries in the range are drawn with their pending state and a dashed outline. Releasing the
  button applies them; losing the window's focus mid-drag cancels.
- `stack_set_enabled` takes a list of entry ids (`entry_ids`) instead of one, so a range is one
  command and one fade (the top-most changed scene's transition). No new command.

## Consequences

- A Ctrl-drag no longer moves an entry: the plain left-button drag still does.
- The gesture lives in `src/lib/enableSweep.svelte.ts`, shared by both Tapestry views.
