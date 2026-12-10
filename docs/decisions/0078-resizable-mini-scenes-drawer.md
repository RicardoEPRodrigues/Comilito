# 0078. The mini player's Scenes / Presets drawer can be resized

- Status: Accepted (amends [0049](0049-mini-player.md))
- Date: 2026-12-10

## Context

The mini player's Tapestry tab splits its room between the stack and the Scenes / Presets drawer
below it: the drawer took up to half, and wasn't resizable (0049). With many scenes in the
stack, its entries were squashed to fit instead of scrolling (a CSS bug: a flex item that hides
its overflow may shrink below its content). Fixing that made the split matter more: a game master
with a long stack wants more of the stack, one picking scenes wants more of the drawer.

## Options considered

- **Fixed half and half:** simple, but neither part gets room when it needs it.
- **Resizable, like the Library drawer in the full window:** a familiar gesture already in the app.

## Decision

The open drawer's top edge is a grip: drag it to resize, double-click it for the default (half
the room). The height is remembered on this computer (`miniDrawerHeight`, like the Library
drawer's `drawerHeight`), kept between the header and one row, and leaves the stack at least
5rem. The stack's entries keep their height and the stack scrolls.

## Consequences

- One more remembered value per computer, not per project.
- When the window gets shorter, the drawer gives way first, so the stack is never hidden.
