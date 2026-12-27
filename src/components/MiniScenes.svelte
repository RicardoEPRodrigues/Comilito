<script lang="ts">
  // The mini player's drawer with the Grimoire (decisions 0049 and 0080), under its Tapestry:
  // the same folders, each holding presets and scenes.
  // Made to be used fast: a single click adds a scene on top of the tapestry, or loads a preset
  // (the full layout needs a double-click, because a click there selects). Both can also be
  // dragged into the tapestry above. The chevron folds the drawer down to its header.
  // Editing scenes and presets needs the full window, so there are no menus for that here.
  import { ChevronDown, ChevronRight, ChevronUp, Folder, FolderOpen, Layers, Search, X } from "@lucide/svelte";
  import { addSceneOnTop, loadPreset } from "../lib/actions";
  import { buildTree, filtering, filterMenu, filterOn, flatten, isFolded, searching as isSearching, toggleFold, type Filter, type FolderNode } from "../lib/grimoire";
  import { project, remember, ui } from "../lib/store.svelte";
  import type { Scene, StackPreset } from "../lib/types";
  import FilterButton from "./FilterButton.svelte";
  import SceneContents from "./SceneContents.svelte";

  const p = $derived(project()!);
  /** Scenes in the tapestry (highlighted), and those of them turned on (a filled dot; turned
   *  off, an open one). */
  const inTapestry = $derived(new Set(p.stack.map((e) => e.scene)));
  const enabled = $derived(new Set(p.stack.filter((e) => e.enabled).map((e) => e.scene)));

  let searching = $state(false);
  /** The mini player's own search and filter, apart from the full window's (decision 0081).
   *  "Ignore folders" lists the whole Grimoire in one list: there's no open folder here. */
  const filter = $state<Filter>({ search: "", show: "all", only: null, flat: false, sort: "name" });
  const root = $derived(buildTree(p, ui.snapshot?.grimoireFolders ?? [], filter));
  const flat = $derived(filter.flat || isSearching(filter) ? flatten(root, filter) : null);
  const menu = $derived(filterMenu(filter));
  /** While filtering, every folder shows what it has left. */
  const open = (path: string) => filtering(filter) || !isFolded(path);

  function toggleOpen() {
    ui.miniDrawerOpen = !ui.miniDrawerOpen;
    remember("miniDrawerOpen", ui.miniDrawerOpen);
  }

  function toggleSearch() {
    searching = !searching;
    if (!searching) filter.search = "";
    // Searching needs the list to be visible.
    if (searching && !ui.miniDrawerOpen) toggleOpen();
  }

  // Resizing: drag the drawer's top edge, as with the Library drawer in the full window. Its
  // height stays between a header and one row, and leaving the tapestry above some room.
  const MIN_HEIGHT = 90;
  const TAPESTRY_ROOM = 80;
  // `$state`, because the grip's class depends on it.
  let resizing = $state<{ startY: number; startHeight: number; max: number } | null>(null);

  function resizeStart(e: PointerEvent) {
    if (e.button !== 0) return;
    const drawer = (e.currentTarget as HTMLElement).parentElement!;
    const room = drawer.parentElement!.getBoundingClientRect().height;
    resizing = { startY: e.clientY, startHeight: drawer.getBoundingClientRect().height, max: room - TAPESTRY_ROOM };
    // Pointer capture keeps the moves coming to the grip even when the pointer leaves it.
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function resizeMove(e: PointerEvent) {
    if (!resizing) return;
    // Dragging up (smaller clientY) makes the drawer taller.
    const height = resizing.startHeight + (resizing.startY - e.clientY);
    ui.miniDrawerHeight = Math.round(Math.max(MIN_HEIGHT, Math.min(resizing.max, height)));
  }
  function resizeEnd() {
    if (!resizing) return;
    resizing = null;
    remember("miniDrawerHeight", ui.miniDrawerHeight);
  }
  function resetHeight() {
    ui.miniDrawerHeight = null;
    remember("miniDrawerHeight", null);
  }

  function startDrag(e: DragEvent, kind: "scene" | "preset", id: string) {
    ui.drag = { kind, id };
    e.dataTransfer?.setData("text/plain", id);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
  }
</script>

{#snippet sceneRow(scene: Scene)}
  <button
    class="row"
    draggable="true"
    title={`${scene.name}\nClick to add on top of the tapestry · or drag it there`}
    ondragstart={(e) => startDrag(e, "scene", scene.id)}
    ondragend={() => (ui.drag = null)}
    onclick={() => addSceneOnTop(scene.id)}
  >
    <span class="dot" class:in={inTapestry.has(scene.id)} class:on={enabled.has(scene.id)}></span>
    <span class="name-line">
      <span class="name" class:live={inTapestry.has(scene.id)}>{scene.name}</span>
      <span class="contents"><SceneContents {scene} size={11} /></span>
    </span>
    {#if scene.hotkey}<kbd>{scene.hotkey}</kbd>{/if}
  </button>
{/snippet}

{#snippet folderRow(node: FolderNode, depth: number)}
  <button class="folder" style:padding-left="{0.2 + depth * 0.9}rem" onclick={() => toggleFold(node.path)} aria-expanded={open(node.path)}>
    {#if open(node.path)}<ChevronDown size={13} /><FolderOpen size={14} />{:else}<ChevronRight size={13} /><Folder size={14} />{/if}
    <span class="name">{node.name}</span>
    <span class="count">{node.count}</span>
  </button>
{/snippet}

{#snippet level(node: FolderNode, depth: number)}
  {#each node.folders as folder (folder.path)}
    {@render folderRow(folder, depth)}
    {#if open(folder.path)}
      <div class="inside" style:margin-left="{0.5 + depth * 0.9}rem">{@render level(folder, depth + 1)}</div>
    {/if}
  {/each}
  {#each node.presets as preset (preset.id)}{@render presetRow(preset)}{/each}
  {#each node.scenes as scene (scene.id)}{@render sceneRow(scene)}{/each}
{/snippet}

{#snippet presetRow(preset: StackPreset)}
  <button
    class="row"
    class:origin={p.stackOrigin === preset.id}
    draggable="true"
    title="Click to load (replaces the tapestry) · or drag it into the tapestry"
    ondragstart={(e) => startDrag(e, "preset", preset.id)}
    ondragend={() => (ui.drag = null)}
    onclick={() => loadPreset(preset.id)}
  >
    <span class="mark" class:live={p.stackOrigin === preset.id}><Layers size={13} /></span>
    <span class="name preset-name" class:live={p.stackOrigin === preset.id}>{preset.name}</span>
    {#if p.stackOrigin === preset.id}<span class="loaded">loaded</span>{/if}
  </button>
{/snippet}

<section
  class="drawer"
  class:open={ui.miniDrawerOpen}
  style:flex-basis={ui.miniDrawerOpen && ui.miniDrawerHeight ? `${ui.miniDrawerHeight}px` : null}
>
  {#if ui.miniDrawerOpen}
    <div
      class="resize"
      class:active={resizing !== null}
      role="separator"
      aria-orientation="horizontal"
      aria-label="Resize the Grimoire"
      title="Drag to resize · double-click for the default size"
      onpointerdown={resizeStart}
      onpointermove={resizeMove}
      onpointerup={resizeEnd}
      onpointercancel={resizeEnd}
      ondblclick={resetHeight}
    ></div>
  {/if}
  <div class="head">
    <button class="icon fold" title={ui.miniDrawerOpen ? "Hide the Grimoire" : "Show the Grimoire"} onclick={toggleOpen}>
      {#if ui.miniDrawerOpen}<ChevronDown size={16} />{:else}<ChevronUp size={16} />{/if}
    </button>
    <button class="title display" onclick={toggleOpen}>Grimoire</button>
    <span class="spacer"></span>
    {#if ui.miniDrawerOpen}<FilterButton active={filterOn(filter)} items={menu} size={14} />{/if}
    <button class="icon" class:on={searching} title={searching ? "Stop searching" : "Search"} onclick={toggleSearch}>
      {#if searching}<X size={14} />{:else}<Search size={14} />{/if}
    </button>
  </div>
  {#if ui.miniDrawerOpen}
    {#if searching}
      <!-- svelte-ignore a11y_autofocus -->
      <input class="search" type="search" placeholder="Find a scene, preset or sound" bind:value={filter.search} autofocus />
    {/if}
    <div class="list">
      {#if !p.scenes.length && !p.stackPresets.length}
        <p class="empty">No scenes yet. Make them in the full window.</p>
      {:else if root.count === 0}
        <p class="empty">Nothing matches.</p>
      {/if}
      {#if flat}
        {#each flat.presets as preset (preset.id)}{@render presetRow(preset)}{/each}
        {#each flat.scenes as scene (scene.id)}{@render sceneRow(scene)}{/each}
      {:else}
        {@render level(root, 0)}
      {/if}
    </div>
  {/if}
</section>

<style>
  .drawer {
    flex: none;
    display: flex;
    flex-direction: column;
    background: var(--side-bg);
    color: var(--side-text);
    border-top: 1px solid var(--side-muted);
    min-height: 0;
    position: relative;
  }
  /* Open, it takes half the room (or the height it was dragged to, set as its flex-basis);
     it gives way first when the window gets shorter, and the tapestry above keeps some room. */
  .drawer.open {
    flex: 0 1 50%;
    max-height: calc(100% - 5rem);
  }
  /* The grip along its top edge. */
  .resize {
    position: absolute;
    top: -4px;
    left: 0;
    right: 0;
    height: 8px;
    cursor: ns-resize;
    z-index: 5;
    touch-action: none;
  }
  .resize:hover,
  .resize.active {
    background: linear-gradient(transparent 3px, var(--accent) 3px, var(--accent) 5px, transparent 5px);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.6rem 0;
    border-bottom: 1px solid color-mix(in srgb, var(--side-muted) 60%, transparent);
  }
  .drawer:not(.open) .head {
    border-bottom-color: transparent;
  }
  .head .icon {
    color: var(--side-muted);
    padding: 0.2rem;
    margin-bottom: 0.25rem;
  }
  .head .icon:hover,
  .head .icon.on {
    color: var(--side-text);
  }
  .title {
    border: none;
    background: none !important;
    padding: 0.15rem 0 0.35rem;
    font-size: 1.05rem;
    font-weight: 400;
    text-transform: none;
    letter-spacing: 0;
    color: var(--side-text);
  }
  .folder {
    flex: none;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.3rem 0.4rem;
    border: none;
    background: none;
    color: var(--side-text);
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.85rem;
    font-weight: 600;
    text-align: left;
  }
  .folder:hover {
    background: color-mix(in srgb, var(--side-text) 6%, transparent) !important;
  }
  .count {
    font-size: 0.7rem;
    font-weight: 400;
    color: var(--side-muted);
  }
  .inside {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .preset-name {
    font-style: italic;
  }
  .spacer {
    flex: 1;
  }
  .search {
    margin: 0.5rem 0.6rem 0;
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    padding: 0.4rem 0.6rem 0.7rem;
  }
  .empty {
    margin: 0.3rem 0;
    color: var(--side-muted);
    font-size: 0.8rem;
  }
  .row {
    flex: none;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 0.55rem;
    padding: 0.4rem 0.45rem 0.4rem 0.6rem;
    border: 1px solid color-mix(in srgb, var(--side-muted) 70%, transparent);
    border-radius: var(--radius);
    background: none;
    color: var(--side-text);
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.85rem;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .row:hover {
    background: color-mix(in srgb, var(--side-text) 6%, transparent) !important;
  }
  .row.origin {
    border-color: var(--accent);
  }
  /* In the tapestry, or the loaded preset: the accent colour, what's live. */
  .live {
    color: var(--accent);
  }
  .mark {
    display: inline-flex;
  }
  .dot {
    flex: none;
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 50%;
    border: 1px solid var(--side-muted);
  }
  .dot.in {
    border-color: var(--accent);
  }
  .dot.on {
    background: var(--accent);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .contents {
    flex: none;
    color: var(--side-muted);
    font-weight: 400;
  }
  .contents :global(.contents) {
    flex-wrap: nowrap;
    gap: 0.45rem;
    font-size: 0.66rem;
  }
  kbd,
  .loaded {
    color: var(--side-muted);
    font-weight: 400;
  }
  .loaded {
    font-size: 0.7rem;
  }
</style>
