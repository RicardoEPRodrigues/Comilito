# 0081. One filter menu next to every search

- Status: Accepted (amends [0017](0017-library-drawer-and-presets-tab.md), [0018](0018-library-workspace.md) and [0049](0049-mini-player.md))
- Date: 2026-12-13

## Context

The Grimoire (0080) brought a search field with a filter button beside it, whose menu holds
the filters and which turns the accent colour while one is on. The other lists still filtered
their own way:

- the Library drawer had a row of chips (All, Favourites, Recent, In tapestry, Unused, then the
  four most used tags), which took most of its bar;
- the Library workspace listed its smart lists (All sounds, Favourites, Recent, Unused, Missing
  files; on the Videos tab also Only images and May not play) as rows above the shelves. A
  smart list and a folder couldn't be combined: choosing one cleared the other;
- the mini player's Grimoire had a search and nothing else.

## Options considered

- **Keep each as it is:** three ways to do one thing, and the chips crowd the drawer's bar.
- **Chips everywhere:** they don't fit the Grimoire, the Library's narrow column or the mini
  player.
- **The Grimoire's button and menu everywhere.**

## Decision

Every list with a search gets **the same filter button** beside it (`FilterButton.svelte`): it
opens a menu with icons and a check on the filter that's on, ends with *Show everything* while
something is hidden, and is filled with the accent colour while a filter is on.

- **Library drawer:** Everything, Favourites, Recent, In the tapestry, Unused; then the six most
  used tags (each searches for `#tag`). The bar keeps only the search and the button.
- **Library workspace:** the smart lists move into the menu, each with its count; the column
  keeps *All sounds* (or *All videos*), the shelves and their folders. **A filter combines with
  the selected shelf or folder:** it lists what passes in that folder and the folders inside
  it (as a search does), and the counts in the column show what passes in each. Missing files
  (and videos that may not play) still show as a warning row above the shelves when there are
  any, so they're seen without opening the menu.
- **Mini player:** the Grimoire's own menu (only scenes or presets, in the tapestry, in no
  preset, with video, with a hotkey, Ignore folders). Its filter is its own, apart from the full
  window's; *Ignore folders* lists the whole Grimoire, as there's no open folder there. A search
  lists what it finds in one list, as in the full window.

## Consequences

- One way to filter, learnt once. The drawer's bar has room again.
- The tags in the drawer are a click further away (in the menu).
- In the Library workspace a filter now stays on while moving between folders, which the
  button's colour and the subtitle ("Ambience · Favourites · 3 sounds") make visible.
