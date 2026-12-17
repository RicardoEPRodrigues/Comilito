# 0093. A menu in the header for what isn't used during a session

- Status: Accepted
- Date: 2026-12-17

## Context

The header held Video, the mini player, the Library, Export, Project settings, Preferences,
About and Close. Undo and Redo (0092) needed room there too. During a session a GM uses the
first three and the new two; the others are for before or after.

## Decision

Export…, Project settings, Preferences and About go into a menu (a menu icon) where the close
button was, with Close project last, after a line. The header keeps Undo, Redo, Video, the
mini player and the Library. Designed in `pencil/comilito.pen` (Explorations, "Undo and redo ·
round 1", version B).

## Consequences

- The header is quieter, and the project title and the status text (loudness, fingerprinting)
  have more room.
- Export, the settings and About take one more click; Close project too, which also makes it
  harder to hit by accident.
