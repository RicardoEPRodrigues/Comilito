# 0092. Undo and redo, with named steps

- Status: Accepted
- Date: 2026-12-17

## Context

A GM edits scenes between sessions and changes the Tapestry during one. A scene deleted or a
Tapestry entry removed by mistake had no way back. Rust owns the project (decision 0002), and
every change already ends in one place, `AppState::project_changed` (or `levels_changed`,
for sliders), so undo can be built there without each command knowing about it.

## Decision

- **Snapshots, in Rust.** Each open project has a `History` (`history.rs`): an undo list and a
  redo list of whole-project copies, up to 100 steps each way. `project_changed` takes a
  `Change` that says what kind of change it was; the compiler makes every caller choose:
  - `Edit(label)`: undoable, named for the tooltip ("delete “Storm”");
  - `Merge { label, key }`: the same, but merged with the step before it when that has the
    same key and was made under 1.5 s ago: a slider drag, typing in a scene's field, turning
    a knob is one step;
  - `Moves { label, moves }`: undoable, and the files it moved are moved back on undo
    (moving sounds or videos, renaming a Library folder);
  - `Kept`: not undoable, but the steps before it still are: imports, downloads, duplicates,
    relinking, conversions, the folder scan;
  - `ClearsHistory`: deleting a sound's or a video's file (to the trash or for good) and
    cropping over the original. Their confirmation says Undo can't bring it back.
- **What a step covers:** everything in `comilito.json`, the Tapestry included (adding,
  removing, reordering, turning scenes on and off). Undoing fades the audio to the restored
  mix over half a second.
- **What survives an undo** (`history::restore`): each sound's and video's file details (path,
  fingerprint, loudness, video info) unless the step moved that file; when scenes, sounds and
  videos were last used; and sounds and videos added since by `Kept` changes. So undo never
  throws away the background work, nor a download that finished in the meantime.
- **Not saved:** the history belongs to the open project, and is cleared when it's closed or
  reloaded.
- **UI:** Undo and Redo buttons in the header, before Video, dimmed when there's nothing to do.
  Their tooltip names the step and the key. **Ctrl+Z** undoes, **Ctrl+Shift+Z** and **Ctrl+Y**
  redo (⌘ on macOS), outside text fields, where they stay the field's own undo; after one, a
  notice says what was undone ("Undone: delete “Storm”").
- The keys are **fixed**, like Space and Esc: Preferences › Shortcuts takes single keys
  without Ctrl, and widening it for one action wasn't worth it yet.
- Commands `undo` and `redo` return the name of what they did (or `null`); the snapshot
  carries `undo` and `redo`, the names of the next steps, for the buttons.

## Consequences

- Every new command that changes the project has to name its change; forgetting is a
  compile error, not a silent gap.
- Memory: up to 200 copies of the project. A project is a few hundred KB at most, so tens of
  MB in the worst case; less in practice.
- Undoing a step whose files can't be moved back (one was moved or deleted outside the app)
  fails with a notice, and that step is dropped.
- A folder emptied by undoing a move is removed (only below `audio/<category>/`).
