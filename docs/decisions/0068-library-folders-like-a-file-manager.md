# 0068. Library folders show their own contents, like a file manager

- Status: Accepted
- Date: 2026-12-02

## Context

In the Library workspace (decision 0018), selecting a folder (or a category) listed every sound
in it and in all its subfolders, in one flat list. With nested folders ("Barovia",
"Barovia/Castle", "Barovia/Castle/Crypt") a top-level folder showed most of the library, and it
wasn't clear which sounds were in the folder itself.

## Options considered

- **Only the sounds directly in the folder**; subfolders are reached through the tree. Clear, but
  a folder holding only subfolders looks empty.
- **File-manager style**: the subfolders as rows above the folder's own sounds; a click opens one.
- **Grouped**: keep everything, under a heading per subfolder. Still long for top-level folders.

## Decision

File-manager style, for sounds and videos alike, and for a category (Music, Ambience videos...)
as much as for a folder: it's the top folder of its shelf. Each subfolder row shows how many
sounds it holds, subfolders included (as the tree does); opening it also unfolds it in the tree.
A search still looks through the subfolders, and then says which subfolder each result is in.
Smart lists (All sounds, Favourites...) are unchanged.

## Consequences

- "Select all" and Shift-click ranges cover the folder's own sounds only.
- The subfolder rows work like the tree's folders: sounds, videos and folders dropped on them
  move there, files dropped from the file manager are imported there, and they can be dragged
  into another folder. The drop logic is shared (`folderAcceptsDrop` / `dropOnFolder` in
  `actions.ts`).
