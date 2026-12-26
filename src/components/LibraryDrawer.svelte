<script lang="ts">
  import { SHELF_ICONS } from "../lib/icons";
  // The Library drawer along the bottom of the Tapestry view (decision 0017).
  //
  // Open: three columns (Music, Ambience, Effects), each grouped by Library folder, with
  // search and a filter menu (quick filters and the most used tags). Closed: a single bar
  // whose search shows results in a pop-up, so a sound can be found and dragged in
  // mid-session without opening anything.
  import {
    AudioLines,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    ChevronsDownUp,
    ChevronsUpDown,
    CircleDashed,
    Film,
    FilePlus,
    Folder,
    FolderOpen,
    Hash,
    History,
    Layers,
    Library,
    Link,
    Maximize2,
    Pencil,
    Plus,
    Search,
    Star,
    X,
  } from "@lucide/svelte";
  import type { Component } from "svelte";
  import { api } from "../lib/api";
  import { addSoundFiles, addToTargetScene, foldersOf, openVideoInLibrary } from "../lib/actions";
  import { addVideoFiles, findVideos, folderOfVideo, isImage, kindOf, shelfOfKind, VIDEO_SHELVES, videoById, videoEnabled } from "../lib/video";
  import { mediaUrl, videoSource } from "../lib/videoSource";
  import { findSounds, topTags, type Filter } from "../lib/library";
  import { fold, pop } from "../lib/motion";
  import { folderOf, remember, run, showView, ui } from "../lib/store.svelte";
  import { CATEGORIES, type Category, type Shelf, type Sound, type Video, type VideoKind } from "../lib/types";
  import SoundRow from "./SoundRow.svelte";
  import { openMenu, type MenuItem } from "./ContextMenu.svelte";
  import FilterButton from "./FilterButton.svelte";

  const snapshot = $derived(ui.snapshot!);
  const project = $derived(snapshot.project!);
  let search = $state("");
  let filter = $state<Filter>("all");
  let searchFocused = $state(false);
  // The quick-search pop-up stays open while the pointer is over it or one of its results is
  // being dragged, not only while the search box has the focus: pressing a result takes the
  // focus away, and the pop-up closing then would cancel a drag (the row being dragged goes
  // with it) or swallow the second click of a double-click.
  let overQuick = $state(false);
  let draggingQuick = $state(false);

  const ICONS = SHELF_ICONS;
  const FILTERS: { id: Filter; label: string; icon: Component }[] = [
    { id: "all", label: "Everything", icon: Library },
    { id: "favourites", label: "Favourites", icon: Star },
    { id: "recent", label: "Recent", icon: History },
    { id: "tapestry", label: "In the tapestry", icon: Layers },
    { id: "unused", label: "Unused", icon: CircleDashed },
  ];
  const tags = $derived(topTags(project, 6));
  const tagged = (t: string) => search.trim() === `#${t}`;
  /** The filter menu (decision 0081): one filter at a time, then the most used tags, which
   *  search for `#tag` (and combine with the filter). */
  const filterMenu = $derived.by((): MenuItem[] => [
    ...FILTERS.map((f): MenuItem => ({ label: f.label, icon: f.icon, checked: filter === f.id, action: () => (filter = f.id) })),
    ...(tags.length ? (["separator"] as MenuItem[]) : []),
    ...tags.map((t): MenuItem => ({ label: `#${t}`, icon: Hash, checked: tagged(t), action: () => (search = tagged(t) ? "" : `#${t}`) })),
    ...(filter !== "all" || search
      ? (["separator", { label: "Show everything", icon: X, action: () => ((filter = "all"), (search = "")) }] as MenuItem[])
      : []),
  ]);

  const matches = $derived(findSounds(project, snapshot.missing, { filter, search }));

  // ---- The Video column (decision 0035, design screen 8) ----
  const showVideos = $derived(videoEnabled());
  /** The Videos tab (decision 0039): ambience videos and video effects instead of the three
   *  sound columns. Remembered apart from the Library workspace's tab. */
  const videosTab = $derived(showVideos && ui.drawerTab === "videos");
  function setTab(tab: "sounds" | "videos") {
    ui.drawerTab = tab;
    remember("drawerTab", tab);
  }
  const videoMatches = $derived.by(() => {
    const scenesOn = new Set(project.stack.filter((e) => e.enabled).map((e) => e.scene));
    const used = new Set<string>();
    const inTapestry = new Set<string>();
    for (const s of project.scenes) {
      for (const id of [...(s.video?.videos ?? []), ...(s.videoEffects ?? [])]) {
        used.add(id);
        if (scenesOn.has(s.id)) inTapestry.add(id);
      }
    }
    const cutoff = Date.now() - 30 * 24 * 3600 * 1000;
    return findVideos(null, null, search).filter((v) => {
      switch (filter) {
        case "favourites":
          return !!v.favourite;
        case "recent":
          return !!v.lastUsed && Date.parse(v.lastUsed) >= cutoff;
        case "tapestry":
          return inTapestry.has(v.id);
        case "unused":
          return !used.has(v.id);
        default:
          return true;
      }
    });
  });
  /** One kind's matching videos grouped by folder, like `columns` does for sounds. */
  function videoColumn(kind: VideoKind): { folder: string; videos: Video[] }[] {
    const byFolder = new Map<string, Video[]>();
    for (const folder of ["", ...snapshot.videoFolders[kind]]) byFolder.set(folder, []);
    for (const v of videoMatches) {
      if (kindOf(v) !== kind) continue;
      const f = folderOfVideo(v);
      byFolder.set(f, [...(byFolder.get(f) ?? []), v]);
    }
    const filtering = filter !== "all" || search.trim() !== "";
    return [...byFolder.entries()]
      .map(([folder, videos]) => ({ folder, videos }))
      .filter((g) => (g.folder === "" ? g.videos.length > 0 : !filtering || g.videos.length > 0));
  }
  function videoDragStart(e: DragEvent, id: string) {
    ui.drag = { kind: "video", id };
    e.dataTransfer?.setData("text/plain", id);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
  }
  const quickResults = $derived(search.trim() ? findSounds(project, snapshot.missing, { filter: "all", search }).slice(0, 8) : []);
  /** The closed drawer's quick search finds videos too. */
  const quickVideos = $derived(showVideos && search.trim() ? findVideos(null, null, search).slice(0, 4) : []);

  function setOpen(open: boolean) {
    ui.drawerOpen = open;
    remember("drawerOpen", open);
  }

  // Resizing: drag the top edge of the open drawer. The height is kept between a minimum
  // that still shows a few rows and most of the window, and remembered on this computer.
  const MIN_HEIGHT = 160;
  const maxHeight = () => Math.round(window.innerHeight * 0.75);
  // `$state`, because the drawer's class depends on it (no height animation while dragging).
  let resizing = $state<{ startY: number; startHeight: number } | null>(null);

  function resizeStart(e: PointerEvent) {
    if (e.button !== 0) return;
    const drawer = (e.currentTarget as HTMLElement).parentElement!;
    resizing = { startY: e.clientY, startHeight: drawer.getBoundingClientRect().height };
    // Pointer capture keeps the moves coming to the handle even when the pointer leaves it.
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function resizeMove(e: PointerEvent) {
    if (!resizing) return;
    // Dragging up (smaller clientY) makes the drawer taller.
    const height = resizing.startHeight + (resizing.startY - e.clientY);
    ui.drawerHeight = Math.round(Math.min(maxHeight(), Math.max(MIN_HEIGHT, height)));
  }
  function resizeEnd() {
    if (!resizing) return;
    resizing = null;
    remember("drawerHeight", ui.drawerHeight);
  }
  function resetHeight() {
    ui.drawerHeight = null;
    remember("drawerHeight", null);
  }

  /** A category's matching sounds, grouped: the category folder first, then each folder. */
  function columns(category: Category): { folder: string; sounds: Sound[] }[] {
    const inCategory = matches.filter((s) => s.category === category);
    const byFolder = new Map<string, Sound[]>();
    for (const folder of ["", ...snapshot.folders[category]]) byFolder.set(folder, []);
    for (const s of inCategory) {
      const f = folderOf(s);
      byFolder.set(f, [...(byFolder.get(f) ?? []), s]);
    }
    const filtering = filter !== "all" || search.trim() !== "";
    return [...byFolder.entries()]
      .map(([folder, sounds]) => ({ folder, sounds }))
      .filter((g) => g.folder === "" ? g.sounds.length > 0 : !filtering || g.sounds.length > 0);
  }

  function folded(category: Shelf, folder: string) {
    return ui.collapsed.includes(`lib:${category}:${folder}`);
  }

  /** True when a folder above this one is folded, so this one isn't shown at all. */
  function insideFolded(category: Shelf, folder: string) {
    const parts = folder.split("/");
    for (let i = 1; i < parts.length; i++) {
      if (folded(category, parts.slice(0, i).join("/"))) return true;
    }
    return false;
  }

  function toggleFolder(category: Shelf, folder: string) {
    const key = `lib:${category}:${folder}`;
    ui.collapsed = ui.collapsed.includes(key) ? ui.collapsed.filter((k) => k !== key) : [...ui.collapsed, key];
    remember("collapsed", ui.collapsed);
  }

  /** Folds (or unfolds) every folder of one shelf, or of every shelf of the open tab. */
  function foldAll(fold: boolean, category?: Shelf) {
    const cats: Shelf[] = category ? [category] : videosTab ? VIDEO_SHELVES.map((s) => s.id) : CATEGORIES.map((c) => c.id);
    const prefixes = cats.map((c) => `lib:${c}:`);
    const keys = cats.flatMap((c) => foldersOf(c).map((f) => `lib:${c}:${f}`));
    const others = ui.collapsed.filter((k) => !prefixes.some((p) => k.startsWith(p)));
    ui.collapsed = fold ? [...others, ...keys] : others;
    remember("collapsed", ui.collapsed);
  }

  function folderLabel(folder: string) {
    const parts = folder.split("/");
    return { name: parts[parts.length - 1], depth: parts.length - 1 };
  }
</script>

{#snippet searchBox(wide: boolean)}
  <label class="search" class:wide>
    <Search size={14} />
    <input
      data-library-search
      bind:value={search}
      placeholder="Search name or #tag"
      onfocus={() => (searchFocused = true)}
      onblur={() => setTimeout(() => (searchFocused = false), 150)}
      onkeydown={(e) => e.key === "Escape" && ((search = ""), (e.currentTarget as HTMLInputElement).blur())}
    />
    <kbd>/</kbd>
  </label>
{/snippet}

{#snippet tools()}
  {#if ui.drawerOpen}
    <button class="icon" title="Unfold all folders" onclick={() => foldAll(false)}><ChevronsUpDown size={16} /></button>
    <button class="icon" title="Fold all folders" onclick={() => foldAll(true)}><ChevronsDownUp size={16} /></button>
  {/if}
  <button class="icon" title="From a URL…" onclick={() => (ui.editing = { kind: "addUrl" })}><Link size={16} /></button>
  <button class="icon" title="Open the audio folder in the file manager" onclick={() => run(api.openAudioFolder(null, null))}><FolderOpen size={16} /></button>
  <button class="icon" title="Open the Library workspace" onclick={() => showView("library")}><Maximize2 size={16} /></button>
{/snippet}

<section
  class="drawer"
  data-tour="drawer"
  class:open={ui.drawerOpen}
  class:resizing={resizing !== null}
  style:height={ui.drawerOpen && ui.drawerHeight ? `min(${ui.drawerHeight}px, 75vh)` : null}
>
  {#if ui.drawerOpen}
    <div
      class="resize"
      role="separator"
      aria-orientation="horizontal"
      aria-label="Resize the Library"
      title="Drag to resize · double-click for the default size"
      onpointerdown={resizeStart}
      onpointermove={resizeMove}
      onpointerup={resizeEnd}
      onpointercancel={resizeEnd}
      ondblclick={resetHeight}
    ></div>
  {/if}
  <div class="bar">
    <button class="icon toggle" title={ui.drawerOpen ? "Hide the Library" : "Show the Library"} onclick={() => setOpen(!ui.drawerOpen)}>
      {#if ui.drawerOpen}<ChevronDown size={16} />{:else}<ChevronUp size={16} />{/if}
    </button>
    <h2 class="display">Library</h2>
    {#if showVideos}
      <div class="tabs" role="tablist">
        <button role="tab" class:on={!videosTab} aria-selected={!videosTab} onclick={() => setTab("sounds")}>
          <AudioLines size={13} />Sounds<span class="n">{project.sounds.length}</span>
        </button>
        <button role="tab" class:on={videosTab} aria-selected={videosTab} onclick={() => setTab("videos")}>
          <Film size={13} />Videos<span class="n">{project.videos?.length ?? 0}</span>
        </button>
      </div>
    {:else}
      <span class="count">{project.sounds.length} sounds</span>
    {/if}
    {@render searchBox(!ui.drawerOpen)}
    {#if ui.drawerOpen}
      <FilterButton active={filter !== "all" || tags.some(tagged)} items={filterMenu} heading="Show" />
    {:else}
      <span class="hint">Drag a result onto a scene or the tapestry</span>
    {/if}
    <span class="spacer"></span>
    {@render tools()}

    {#if !ui.drawerOpen && (searchFocused || overQuick || draggingQuick) && quickResults.length + quickVideos.length > 0}
      {@const n = quickResults.length + quickVideos.length}
      <!-- dragstart and dragend bubble up from the row. While dragging, WebKit sends no
           pointer events, so `overQuick` may be stale once the drop is elsewhere: reset it. -->
      <div
        class="quick"
        role="list"
        transition:pop
        onpointerenter={() => (overQuick = true)}
        onpointerleave={() => (overQuick = false)}
        ondragstart={() => (draggingQuick = true)}
        ondragend={() => ((draggingQuick = false), (overQuick = false))}
      >
        <span class="caps muted">{n} result{n === 1 ? "" : "s"} · drag onto a scene or the tapestry, or double-click to add to the top one</span>
        {#each quickResults as s (s.id)}
          <SoundRow sound={s} detail={`${CATEGORIES.find((c) => c.id === s.category)?.label}${folderOf(s) ? ` › ${folderOf(s)}` : ""}`} />
        {/each}
        {#each quickVideos as v (v.id)}
          <div class="video-row quick-video" role="listitem" draggable="true" ondragstart={(e) => videoDragStart(e, v.id)} ondragend={() => (ui.drag = null)} ondblclick={() => addToTargetScene("video", v.id)} oncontextmenu={(e) => openMenu(e, [{ label: "Edit in the Library", icon: Pencil, action: () => openVideoInLibrary(v.id) }], v.name)}>
            <Film size={14} /><span class="vname">{v.name}</span>
            <span class="muted small">{kindOf(v) === "effect" ? "Video effect" : "Ambience video"}</span>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  {#if ui.drawerOpen}
    <div class="columns" class:two={videosTab}>
      {#if videosTab}
        <!-- Videos tab: ambience videos and video effects (decision 0039). -->
        {#snippet videoRow(v: Video)}
          <div
            class="video-row"
            role="listitem"
            draggable="true"
            title="Drag onto a scene · double-click to add it to the top scene of the tapestry"
            ondragstart={(e) => videoDragStart(e, v.id)}
            ondragend={() => (ui.drag = null)}
            ondblclick={() => addToTargetScene("video", v.id)}
            oncontextmenu={(e) => openMenu(e, [{ label: "Edit in the Library", icon: Pencil, action: () => openVideoInLibrary(v.id) }], v.name)}
          >
            <span class="vthumb"
              >{#if snapshot.missing.includes(v.id)}{:else if isImage(v)}<img src={mediaUrl(v)} alt="" loading="lazy" />{:else}<video
                  use:videoSource={{ video: v, at: 3 }}
                  muted
                  tabindex="-1"
                ></video>{/if}</span
            >
            <span class="vname">{v.name}</span>
          </div>
        {/snippet}
        {#each VIDEO_SHELVES as c (c.id)}
          {@const Icon = ICONS[c.id]}
          {@const groups = videoColumn(c.kind)}
          <div class="column" class:drop={ui.fileDropTarget === `${c.id}:`} role="list" data-drop-category={c.id} data-drop-folder="">
            <div class="col-head">
              <Icon size={14} />
              <span class="caps">{c.label}</span>
              <span class="spacer"></span>
              <span class="count">{videoMatches.filter((v) => kindOf(v) === c.kind).length}</span>
              {#if snapshot.videoFolders[c.kind].length > 0}
                <button class="icon" title={`Unfold all ${c.label.toLowerCase()} folders`} onclick={() => foldAll(false, c.id)}><ChevronsUpDown size={14} /></button>
                <button class="icon" title={`Fold all ${c.label.toLowerCase()} folders`} onclick={() => foldAll(true, c.id)}><ChevronsDownUp size={14} /></button>
              {/if}
              <button class="icon" title={`Add ${c.label.toLowerCase()}…`} onclick={() => addVideoFiles(c.kind)}><FilePlus size={14} /></button>
            </div>
            <div class="col-body">
              {#each groups as g (g.folder)}
                {#if g.folder === ""}
                  {#each g.videos as v (v.id)}{@render videoRow(v)}{/each}
                {:else if !insideFolded(c.id, g.folder)}
                  {@const label = folderLabel(g.folder)}
                  {@const isFolded = folded(c.id, g.folder)}
                  <div class="group" class:drop={ui.fileDropTarget === `${c.id}:${g.folder}`} data-drop-category={c.id} data-drop-folder={g.folder}>
                    <button class="folder" style:padding-left="{label.depth * 0.9}rem" onclick={() => toggleFolder(c.id, g.folder)}>
                      {#if isFolded}<ChevronRight size={13} />{:else}<ChevronDown size={13} />{/if}
                      {#if isFolded}<Folder size={13} />{:else}<FolderOpen size={13} />{/if}
                      <span class="fname">{label.name}</span>
                      <span class="count">{g.videos.length}</span>
                    </button>
                    {#if !isFolded}
                      <div class="nested" transition:fold style:padding-left="{label.depth * 0.9 + 1.2}rem">
                        {#each g.videos as v (v.id)}{@render videoRow(v)}{/each}
                      </div>
                    {/if}
                  </div>
                {/if}
              {/each}
              {#if groups.length === 0}
                <p class="empty">
                  {#if search || filter !== "all"}Nothing matches.{:else}No {c.label.toLowerCase()} yet.
                    <button class="link" onclick={() => addVideoFiles(c.kind)}><Plus size={12} />Add files</button>{/if}
                </p>
              {/if}
            </div>
          </div>
        {/each}
      {:else}
      {#each CATEGORIES as c (c.id)}
        {@const Icon = ICONS[c.id]}
        {@const groups = columns(c.id)}
        <div class="column" class:drop={ui.fileDropTarget === `${c.id}:`} role="list" data-drop-category={c.id} data-drop-folder="">
          <div class="col-head">
            <Icon size={14} />
            <span class="caps">{c.label}</span>
            <span class="spacer"></span>
            <span class="count">{matches.filter((s) => s.category === c.id).length}</span>
            {#if snapshot.folders[c.id].length > 0}
              <button class="icon" title={`Unfold all ${c.label.toLowerCase()} folders`} onclick={() => foldAll(false, c.id)}><ChevronsUpDown size={14} /></button>
              <button class="icon" title={`Fold all ${c.label.toLowerCase()} folders`} onclick={() => foldAll(true, c.id)}><ChevronsDownUp size={14} /></button>
            {/if}
            <button class="icon" title={`Add ${c.label.toLowerCase()} files…`} onclick={() => addSoundFiles(c.id)}><FilePlus size={14} /></button>
          </div>
          <div class="col-body">
            {#each groups as g (g.folder)}
              {#if g.folder === ""}
                {#each g.sounds as s (s.id)}<SoundRow sound={s} />{/each}
              {:else if !insideFolded(c.id, g.folder)}
                {@const label = folderLabel(g.folder)}
                {@const isFolded = folded(c.id, g.folder)}
                <!-- One box per folder (heading and sounds), so files dropped anywhere on it go there. -->
                <div class="group" class:drop={ui.fileDropTarget === `${c.id}:${g.folder}`} data-drop-category={c.id} data-drop-folder={g.folder}>
                  <button class="folder" style:padding-left="{label.depth * 0.9}rem" onclick={() => toggleFolder(c.id, g.folder)}>
                    {#if isFolded}<ChevronRight size={13} />{:else}<ChevronDown size={13} />{/if}
                    {#if isFolded}<Folder size={13} />{:else}<FolderOpen size={13} />{/if}
                    <span class="fname">{label.name}</span>
                    <span class="count">{g.sounds.length}</span>
                  </button>
                  {#if !isFolded}
                    <div class="nested" transition:fold style:padding-left="{label.depth * 0.9 + 1.2}rem">
                      {#each g.sounds as s (s.id)}<SoundRow sound={s} />{/each}
                    </div>
                  {/if}
                </div>
              {/if}
            {/each}
            {#if groups.length === 0}
              <p class="empty">
                {#if search || filter !== "all"}Nothing matches.{:else}No {c.label.toLowerCase()} yet.
                  <button class="link" onclick={() => addSoundFiles(c.id)}><Plus size={12} />Add files</button>{/if}
              </p>
            {/if}
          </div>
        </div>
      {/each}
      {/if}
    </div>
  {/if}
</section>

<style>
  .drawer {
    flex: none;
    background: var(--fx-bg);
    border-top: 1px solid var(--rule);
    display: flex;
    flex-direction: column;
    height: 3.6rem;
    /* Opening and closing slide the drawer up and down. */
    transition: height 200ms ease;
  }
  .drawer.resizing {
    transition: none;
  }
  @media (prefers-reduced-motion: reduce) {
    .drawer {
      transition: none;
    }
  }
  .drawer.open {
    height: clamp(14rem, 32vh, 22rem);
    position: relative;
    /* While it grows, the columns stay inside it. (Closed, the search pop-up must overflow.) */
    overflow: hidden;
  }
  /* A strip along the top border; taller than it looks, so it's easy to grab. */
  .resize {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 8px;
    cursor: ns-resize;
    z-index: 5;
    touch-action: none;
  }
  .resize:hover {
    background: linear-gradient(var(--accent) 2px, transparent 2px);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0 1.2rem;
    height: 3.6rem;
    flex: none;
    position: relative;
  }
  .toggle {
    border: 1px solid var(--rule) !important;
  }
  h2 {
    font-size: 1.6rem;
  }
  .count {
    font-size: 0.75rem;
    color: var(--muted);
  }
  .search {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    background: var(--surface);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    padding: 0 0.55rem;
    color: var(--muted);
    width: 15rem;
  }
  .search.wide {
    width: 22rem;
  }
  .search:focus-within {
    border-color: var(--accent);
  }
  .search input {
    flex: 1;
    border: none;
    background: transparent;
    padding: 0.4rem 0;
    outline: none;
  }
  .hint {
    font-size: 0.75rem;
    color: var(--muted);
  }
  .spacer {
    flex: 1;
  }
  .quick {
    position: absolute;
    bottom: calc(100% + 0.4rem);
    left: 12rem;
    width: 26rem;
    background: var(--surface);
    border: 1px solid var(--rule);
    border-radius: 6px;
    box-shadow: var(--shadow);
    padding: 0.5rem;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    z-index: 30;
  }
  .quick .caps {
    font-size: 0.58rem;
    padding: 0.1rem 0.3rem 0.35rem;
  }
  .columns {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1.8rem;
    padding: 0 1.2rem 0.6rem;
  }
  /* The Videos tab: two wider columns. */
  .columns.two {
    grid-template-columns: repeat(2, 1fr);
  }
  .tabs {
    display: flex;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .tabs button {
    border: none;
    border-radius: 0;
    gap: 0.35rem;
    padding: 0.3rem 0.7rem;
    font-size: 0.62rem;
  }
  .tabs button.on {
    background: var(--accent);
    color: var(--accent-text);
  }
  .tabs .n {
    opacity: 0.75;
  }
  .quick-video {
    padding: 0.35rem 0.5rem;
  }
  .small {
    font-size: 0.72rem;
  }
  .video-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.25rem 0.3rem;
    border-radius: var(--radius);
    cursor: grab;
    font-size: 0.85rem;
  }
  .video-row:hover {
    background: color-mix(in srgb, var(--text) 6%, transparent);
  }
  .vthumb {
    width: 2.6rem;
    height: 1.45rem;
    flex: none;
    border-radius: 2px;
    background: #2a2220;
    overflow: hidden;
  }
  .vthumb video,
  .vthumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }
  .vname {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .column {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    border-radius: var(--radius);
  }
  /* Files from outside dragged over a column or a folder (FileDropImport.svelte). */
  .column.drop,
  .group.drop {
    outline: 2px dashed var(--accent);
    outline-offset: -2px;
    border-radius: var(--radius);
  }
  .col-head {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    color: var(--accent);
    padding-bottom: 0.3rem;
    border-bottom: 1px solid var(--rule);
  }
  .col-head .caps {
    font-size: 0.66rem;
  }
  .col-head .icon {
    color: var(--muted);
    padding: 0.15rem;
  }
  .col-body {
    flex: 1;
    overflow: auto;
    padding-top: 0.25rem;
    /* WebKitGTK draws overlay scrollbars on top of the content, which hid the folder counts
       at the right edge; keep that strip clear. */
    padding-right: 0.7rem;
  }
  .folder {
    width: 100%;
    border: none;
    justify-content: flex-start;
    gap: 0.4rem;
    padding: 0.3rem 0.2rem;
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text);
  }
  .folder :global(svg) {
    color: var(--muted);
    flex: none;
  }
  .fname {
    flex: 1;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .empty {
    color: var(--muted);
    font-size: 0.8rem;
  }
  .link {
    border: none;
    padding: 0 0.2rem;
    color: var(--accent);
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.8rem;
  }
</style>
