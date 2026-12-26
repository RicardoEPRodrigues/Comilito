<script lang="ts">
  // The Library workspace's Videos tab (decisions 0035 and 0039): the videos of the selected
  // shelf and folder (or smart list) on the left, the selected video's page on the right.
  // Videos drag onto folders (to move them) and onto scenes (to add them).
  import { FilePlus, FolderOpen, Star, TriangleAlert } from "@lucide/svelte";
  import { api } from "../lib/api";
  import { foldersOf } from "../lib/actions";
  import { formatBytes, formatDuration, run, ui } from "../lib/store.svelte";
  import { addVideoFiles, findVideos, folderOfVideo, isImage, isVideoShelf, kindOf, VIDEO_SHELVES, videoPassesFilter } from "../lib/video";
  import { mediaUrl, videoSource } from "../lib/videoSource";
  import SubfolderRows from "./SubfolderRows.svelte";
  import VideoPage from "./VideoPage.svelte";

  const lib = ui.library;
  const snapshot = $derived(ui.snapshot!);
  const missing = $derived(new Set(snapshot.missing));
  /** The selected shelf, if a video shelf is selected (otherwise a smart list is). */
  const shelf = $derived(isVideoShelf(lib.category) ? VIDEO_SHELVES.find((s) => s.id === lib.category)! : null);
  const list = $derived.by(() => {
    // Like a file manager, a folder (or shelf) shows only the videos directly in it, with its
    // subfolders as rows above them. A search or a filter looks through the subfolders too.
    const deep = !!lib.search || lib.smart !== "all" || lib.flat;
    const found = shelf ? findVideos(shelf.kind, lib.folder ?? "", lib.search, deep) : findVideos(null, null, lib.search);
    const passing = found.filter((v) => videoPassesFilter(v, lib.smart, missing));
    if (lib.smart === "recent") passing.sort((a, b) => (b.lastUsed ?? "").localeCompare(a.lastUsed ?? ""));
    return passing;
  });
  /** Subfolders show as rows above the videos, unless a search or filter lists what's inside them. */
  const showFolders = $derived(!!shelf && !lib.search && lib.smart === "all" && !lib.flat);
  /** Whether the shown folder has subfolders (then an empty list isn't "nothing here"). */
  const subfolderCount = $derived(
    shelf ? foldersOf(shelf.id).filter((f) => (f.includes("/") ? f.slice(0, f.lastIndexOf("/")) : null) === lib.folder).length : 0,
  );
  const selectedId = $derived(lib.selected.length === 1 && list.some((v) => v.id === lib.selected[0]) ? lib.selected[0] : null);
  const SMART_TITLES: Record<string, string> = {
    all: "All videos",
    images: "Only images",
    favourites: "Favourites",
    recent: "Recent",
    unused: "Unused",
    mayNotPlay: "May not play",
    missing: "Missing files",
  };
  const title = $derived(shelf ? (lib.folder ? lib.folder.split("/").pop()! : shelf.label) : SMART_TITLES[lib.smart]);
  /** A filter on top of a shelf or folder goes in the subtitle (the title names the folder). */
  const filtered = $derived(shelf && lib.smart !== "all" ? `${SMART_TITLES[lib.smart]} · ` : "");
  const counted = $derived(lib.smart === "images" ? `${list.length} image${list.length === 1 ? "" : "s"}` : `${list.length} video${list.length === 1 ? "" : "s"}`);
  const subtitle = $derived(`${shelf ? `${shelf.label} · ` : ""}${filtered}${counted}${shelf && lib.flat ? ", subfolders included" : ""}${lib.search ? ` matching “${lib.search}”` : ""}`);

  /** Adds files to the selected shelf and folder (ambience videos when a smart list is shown). */
  async function addFiles() {
    const ids = await addVideoFiles(shelf?.kind ?? "ambience", shelf ? lib.folder : null);
    if (ids.length) lib.selected = [ids[0]];
  }

  function dragStart(e: DragEvent, id: string) {
    ui.drag = { kind: "video", id };
    e.dataTransfer?.setData("text/plain", id);
    // WebKit refuses a drop unless "move" is allowed too (see soundDragStart).
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
  }
</script>

<section class="list">
  <div class="head">
    <div class="titles">
      <h2 class="display">{title}</h2>
      <span class="caps muted">{subtitle}</span>
    </div>
    <button class="icon framed" title="Add video files" onclick={addFiles}><FilePlus size={15} /></button>
    <button class="icon framed" title="Show this folder in the file manager" onclick={() => run(api.openAudioFolder(shelf?.id ?? "ambienceVideo", shelf ? lib.folder : null))}>
      <FolderOpen size={15} />
    </button>
  </div>
  <div class="rows" role="listbox">
    {#if showFolders && shelf}<SubfolderRows shelf={shelf.id} folder={lib.folder} />{/if}
    {#each list as v (v.id)}
      <div
        class="row"
        class:selected={selectedId === v.id}
        role="option"
        aria-selected={selectedId === v.id}
        tabindex="0"
        draggable="true"
        onclick={() => (lib.selected = [v.id])}
        onkeydown={(e) => e.key === "Enter" && (lib.selected = [v.id])}
        ondragstart={(e) => dragStart(e, v.id)}
        ondragend={() => (ui.drag = null)}
      >
        <div class="thumb">
          {#if !missing.has(v.id)}
            {#if isImage(v)}
              <img src={mediaUrl(v)} alt="" loading="lazy" />
            {:else}
              <!-- A frame a few seconds in, as a thumbnail; only the metadata and that frame load. -->
              <video use:videoSource={{ video: v, at: 3 }} muted tabindex="-1"></video>
            {/if}
          {:else}
            <TriangleAlert size={14} />
          {/if}
        </div>
        <div class="text">
          <span class="name">{v.name}</span>
          <span class="meta" class:warn={v.info && !v.info.playsEverywhere}>
            {isImage(v) ? "Image" : v.info ? formatDuration(v.info.durationMs) : formatBytes(v.file.size)}{v.info && !v.info.playsEverywhere ? " · may not play" : ""}{!shelf ? ` · ${kindOf(v) === "effect" ? "Video effect" : "Ambience video"}` : ""}{folderOfVideo(v) !== (shelf ? (lib.folder ?? "") : "") ? ` › ${folderOfVideo(v)}` : ""}
          </span>
        </div>
        {#if v.favourite}<Star size={13} class="fav" fill="currentColor" />{/if}
      </div>
    {:else}
      {#if !(showFolders && subfolderCount > 0)}<p class="empty">
        {lib.search ? "Nothing matches the search." : lib.smart !== "all" ? "Nothing here matches the filter." : "No videos here yet."}
        {#if !lib.search && lib.smart === "all"}<button class="link" onclick={addFiles}><FilePlus size={12} />Add video files</button>{/if}
      </p>{/if}
    {/each}
  </div>
</section>

<section class="editor" data-tour="library-editor">
  {#if selectedId}
    {#key selectedId}<VideoPage id={selectedId} />{/key}
  {:else}
    <div class="placeholder">
      <h2 class="display">Choose a video</h2>
      <p class="muted">
        Videos play in the video window while their scene is the top-most one with videos. Their
        sound is never played. Add video files here, drop them onto the window, or put them in the
        project's video folder.
      </p>
    </div>
  {/if}
</section>

<style>
  .list {
    width: 24rem;
    flex: none;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--fx-bg);
    border-right: 1px solid var(--rule);
  }
  .head {
    display: flex;
    align-items: flex-end;
    gap: 0.5rem;
    padding: 1.1rem 1rem 0.7rem;
    border-bottom: 1px solid var(--rule);
  }
  .titles {
    flex: 1;
    min-width: 0;
  }
  h2 {
    font-size: 1.9rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .titles .caps {
    font-size: 0.58rem;
  }
  .framed {
    border: 1px solid var(--rule) !important;
  }
  .rows {
    flex: 1;
    overflow: auto;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.45rem 1rem;
    border-bottom: 1px solid color-mix(in srgb, var(--rule) 60%, transparent);
    cursor: default;
  }
  .row:hover {
    background: color-mix(in srgb, var(--text) 5%, transparent);
  }
  .row.selected {
    background: var(--surface);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  .thumb {
    width: 4.5rem;
    height: 2.55rem;
    flex: none;
    border-radius: 2px;
    background: #2a2220;
    color: var(--warn);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .thumb video,
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }
  .name {
    font-weight: 600;
    font-size: 0.85rem;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .meta {
    font-size: 0.7rem;
    color: var(--muted);
  }
  .meta.warn {
    color: var(--warn);
  }
  .row :global(.fav) {
    color: var(--accent);
    flex: none;
  }
  .empty {
    padding: 1rem;
    color: var(--muted);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }
  .link {
    border: none;
    padding: 0;
    color: var(--accent);
  }
  .editor {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .placeholder {
    margin: auto;
    max-width: 28rem;
    text-align: center;
    padding: 2rem;
  }
  .placeholder h2 {
    font-size: 2.2rem;
    margin-bottom: 0.6rem;
  }
</style>
