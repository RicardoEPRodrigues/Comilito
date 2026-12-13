# 0083. A resizable Effects column, with one to four columns of buttons

- Status: Accepted (amends [0080](0080-the-grimoire.md))
- Date: 2026-12-13

## Context

The Effects column had a fixed width (13 to 17rem, 12rem in a small window), and its buttons
filled it in columns of at least 6.8rem: two small buttons side by side, whose names wrapped
onto several lines. A game master who uses many effects had no way to give them more room, and
one who uses few couldn't make them easier to read.

## Options considered

- **A few preset widths** (as first tried for the Grimoire in 0080): fiddly, and dropped there
  for the same reason.
- **A divider at the column's edge**, dragged to any width, like the Grimoire's.

## Decision

- The Effects column's **left edge is a divider**: drag it to any width; double-click it for the
  default. The width is remembered (in px). It can't make the Tapestry narrower than 440 px
  (where it would become a list, 0080), and a width remembered from a bigger window shrinks to
  fit. The Preset outline, which takes the column's place, has the same width.
- The **buttons take as many columns as fit at 8.5rem each, up to four**. At the default width
  that's one column, each button full width, so names have room; dragged wider, two, three,
  then four. The mini player's Effects tab follows the same rule.
- **Buttons are one line:** the icon, the name and the hotkey side by side (the name wraps when
  it's long), instead of the icon and hotkey on a row above the name. They're about half as
  tall, so one column still shows many effects.
- Whether the Effects column shows beside a wide Grimoire (0080) now counts its actual width
  instead of the default's.

## Consequences

- Each layout part (Grimoire, Tapestry, Effects) can now be sized by hand, and the Tapestry
  takes what's left.
- One column at the default width shows about as many effects as two columns of the old, taller
  buttons; drag the edge for more.
