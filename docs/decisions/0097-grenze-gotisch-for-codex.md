# 0097. Grenze Gotisch for Codex; UnifrakturMaguntia removed

- Status: Accepted
- Date: 2026-12-27

Changes the display fonts listed in [0016](0016-themes-and-desktop-accent.md).

## Context

Codex, the default theme, drew its headings in UnifrakturMaguntia. It follows the old German
letterforms closely: its x reads as an r, and its y is hard to recognise. Scene and project names
are written by the user and are read at a glance during a session, so a name with those letters
could be misread. The font has no alternate shapes for them, in the packaged version or in the one on
Google Fonts.

## Options considered

- **Pirata One** (already bundled): modern letters, still clearly blackletter.
- **Grenze Gotisch** (already bundled): a cross between blackletter and roman type, with
  recognisable x and y. Ironwood and Birch use it already.
- **New Rocker:** not bundled, so one more font to ship; the Horde theme uses it already.
- **Keep UnifrakturMaguntia in the font list** for custom themes: harmless, but keeps shipping a
  font with a known problem.

## Decision

Codex uses **Grenze Gotisch**, chosen by the owner from samples of each. UnifrakturMaguntia is
removed from the app: the font list, the package and the credits. The website
([0060](0060-website-on-github-pages.md)), which borrows Codex's look, changes the same way.

## Consequences

- The three built-in themes share a display font. They differ by colour only.
- A user theme that names UnifrakturMaguntia is shown with Grenze Gotisch
  (`replaceRemovedFonts` in `lib/themes.ts`). The saved file changes only if the theme is edited
  and saved. A theme that brings its own copy of the font keeps it.
- One font package less.
