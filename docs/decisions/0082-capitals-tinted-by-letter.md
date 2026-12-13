# 0082. Decorated capitals tinted by their letter

- Status: Accepted
- Date: 2026-12-13

## Context

Scene cards (in the Grimoire's cards, the Tapestry, the mini player, a preset's page) start with
a decorated capital on a gold square. Every square had the same gold, so a long list of cards
was a wall of one colour, and the capital helped little to find a scene by eye.

## Options considered

- **A colour chosen per scene:** the most control, but one more setting on every scene and a
  save-format change.
- **A colour per folder:** folders aren't always used, and a folder's scenes are already
  together.
- **Tint by letter:** no setting, and scenes starting alike look alike.

## Decision

Each capital's square is tinted by its letter: eight muted hues (rust, ochre, olive, sage,
teal, slate, plum, rose), taken by the letters in turn (A, I, Q and Y share one), **mixed 35%
into the theme's gold**. Accented letters count as their base letter ("É" as "E"); digits and
other scripts go by their character code. The letter keeps the theme's text colour.

Only the square changes. What's in the tapestry is still shown by the scene's name and dot in
the accent colour, and the capital of the scene that's playing (the Tapestry's top entry, the
sound and scene editors) stays in the accent colour.

## Consequences

- Mixed into the gold, the tints follow every theme, light or dark, and a theme's gold still
  sets the mood. A theme can't choose the hues.
- Scenes starting with A and I look the same; with eight hues that's the trade-off between
  telling letters apart and keeping the tiles muted.
