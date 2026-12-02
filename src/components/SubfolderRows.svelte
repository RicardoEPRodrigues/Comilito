<script lang="ts">
  // The subfolders of the folder shown in the Library workspace's list, as rows above its
  // sounds (or videos), like a file manager: the list shows only what's directly in the folder,
  // and a click on one of these opens it. Used by the Sounds and the Videos tab. Like the
  // folders in the tree, they take sounds, videos and folders dropped on them (moving them
  // there), files dropped from the file manager (FileDropImport), and can be dragged.
  import { ChevronRight, Folder } from "@lucide/svelte";
  import { dropOnFolder, folderAcceptsDrop, foldersOf } from "../lib/actions";
  import { findSounds } from "../lib/library";
  import { remember, ui } from "../lib/store.svelte";
  import type { Shelf } from "../lib/types";
  import { findVideos, kindOfShelf } from "../lib/video";

  /** `folder` is null for the shelf itself (Music, Ambience videos...). */
  let { shelf, folder }: { shelf: Shelf; folder: string | null } = $props();

  const lib = ui.library;

  /** Only the folders one level down: "A/B" inside "A", but not "A/B/C". */
  const subfolders = $derived(
    foldersOf(shelf).filter((f) => {
      const parent = f.includes("/") ? f.slice(0, f.lastIndexOf("/")) : null;
      return parent === folder;
    }),
  );

  /** Everything inside, subfolders included, as the tree on the left counts it. */
  function countIn(f: string): number {
    const project = ui.snapshot?.project;
    if (!project) return 0;
    if (shelf === "music" || shelf === "ambience" || shelf === "effects")
      return findSounds(project, [], { filter: "all", category: shelf, folder: f, deep: true, search: "" }).length;
    return findVideos(kindOfShelf(shelf), f, "", true).length;
  }

  /** The row something is being dragged over. */
  let dropTarget = $state<string | null>(null);

  function dragOver(e: DragEvent, f: string) {
    if (!folderAcceptsDrop(shelf, f)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dropTarget = f;
  }
  async function drop(e: DragEvent, f: string) {
    if (!folderAcceptsDrop(shelf, f)) return;
    e.preventDefault();
    dropTarget = null;
    await dropOnFolder(shelf, f);
  }
  function dragStart(e: DragEvent, f: string) {
    ui.drag = { kind: "folder", category: shelf, folder: f };
    e.dataTransfer?.setData("text/plain", f);
    // WebKit refuses a drop unless "move" is allowed (see soundDragStart).
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
  }

  function open(f: string) {
    lib.smart = "all";
    lib.category = shelf;
    lib.folder = f;
    lib.cropping = false;
    // Unfold the shelf and the folders above it in the tree, so the selected one shows there.
    const parts = f.split("/");
    const keys = [`tree:${shelf}`, ...parts.slice(0, -1).map((_, i) => `tree:${shelf}:${parts.slice(0, i + 1).join("/")}`)];
    if (ui.collapsed.some((k) => keys.includes(k))) {
      ui.collapsed = ui.collapsed.filter((k) => !keys.includes(k));
      remember("collapsed", ui.collapsed);
    }
  }
</script>

{#each subfolders as f (f)}
  <button
    class="folder"
    class:drop={dropTarget === f || ui.fileDropTarget === `${shelf}:${f}`}
    title="Open this folder · drop sounds here to move them into it"
    data-drop-category={shelf}
    data-drop-folder={f}
    draggable="true"
    onclick={() => open(f)}
    ondragstart={(e) => dragStart(e, f)}
    ondragend={() => ((ui.drag = null), (dropTarget = null))}
    ondragover={(e) => dragOver(e, f)}
    ondragleave={() => (dropTarget = null)}
    ondrop={(e) => drop(e, f)}
  >
    <Folder size={16} />
    <span class="name">{f.split("/").pop()}</span>
    <span class="n">{countIn(f)}</span>
    <ChevronRight size={14} />
  </button>
{/each}

<style>
  .folder {
    width: 100%;
    height: 40px;
    display: flex;
    align-items: center;
    justify-content: flex-start;
    gap: 0.6rem;
    padding: 0 1rem;
    border: none;
    border-bottom: 1px solid color-mix(in srgb, var(--rule) 60%, transparent);
    border-radius: 0;
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text);
  }
  .folder.drop {
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
  }
  .folder:hover {
    background: color-mix(in srgb, var(--text) 5%, transparent);
  }
  .folder :global(svg) {
    color: var(--muted);
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    text-align: left;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .n {
    font-size: 0.72rem;
    font-weight: 400;
    color: var(--muted);
  }
</style>
