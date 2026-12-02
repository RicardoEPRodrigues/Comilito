# 0067. Double-click adds a sound to the top scene; on/off changes don't count as unsaved

- Status: Accepted
- Date: 2026-12-02

## Context

Mid-session, adding a sound to a scene meant dragging it from the Library drawer onto the scene
in the tapestry. A quicker way was asked for: double-click the sound to add it to "the active
scene". Comilito had no active scene, and double-click on a sound in the drawer opened it in the
Library workspace.

Separately, replacing the tapestry (loading a preset, switching to one scene, clearing) offered
to save it whenever it differed from its preset (decision 0017). Turning scenes on and off is how
a tapestry is played during a session, so the question came up almost every time.

## Options considered

- **The active scene** could be: the top-most enabled scene of the tapestry (the one whose music
  plays, already known as `volumesScene`); a new "last clicked" state with its own highlight; or
  the scene open in the editor (only while one is open).
- **Double-click** could keep opening the Library (adding with Ctrl+double-click), or add.
- **Reordering** scenes could count as playing (no question) or as an edit.

## Decision

- Double-click on a sound or a video in the Library drawer or its quick search adds it to the
  **top-most enabled scene** of the tapestry, like dropping it there. With no scene on, a notice
  says so. "Edit in the Library" stays in a sound's right-click menu, and video rows get a
  right-click menu with it.
- Ctrl-click (Cmd-click on macOS) on a tapestry entry enables or disables it, like a middle
  click, for touchpads and mice without a middle button.
- The "save the tapestry first?" question is skipped when the tapestry has the same scenes in the
  same order as its preset (the origin, or any preset if it wasn't loaded from one) and only
  which ones are on or off differs. Adding, removing or reordering scenes still asks. The
  tapestry's status (saved / modified) is unchanged: it still shows as modified, and *Update
  preset* still saves the new on/off state.

## Consequences

- No new state to keep or show: the top scene is already highlighted as live.
- Opening a sound or video in the Library from the drawer takes a right-click instead of a
  double-click.
- On/off changes made while playing are lost without asking when another preset is loaded; that's
  the point, but someone who meant to keep them has to use *Update preset* first.
