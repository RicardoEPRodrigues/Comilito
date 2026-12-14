# 0084. "Ignore folders" in the Library workspace

- Status: Accepted (amends [0081](0081-filter-menu-everywhere.md))
- Date: 2026-12-14

## Context

The Library workspace lists a shelf or folder like a file manager: the sounds directly in it,
with its subfolders as rows above them. To see all the music, every folder of Music had to be
opened in turn. A search or a filter already listed the subfolders' contents too, but there was
no way to ask for that alone.

## Decision

The Library workspace's filter menu gets **Ignore folders**, the same switch as in the
Grimoire (0080): the selected shelf or folder lists everything inside it, its subfolders'
contents included, in one list, without the subfolder rows. Each sound (or video) from a
subfolder says which one ("› Battle/Bosses"), and the subtitle adds "subfolders included".

It combines with the other filters and the search, turns the filter button on, and is cleared
by *Show everything*. It isn't remembered between sessions, like the Grimoire's.

## Consequences

- One click shows a whole shelf, for sorting or bulk editing across folders.
- With *All sounds* selected it changes nothing: that list already holds every sound.
