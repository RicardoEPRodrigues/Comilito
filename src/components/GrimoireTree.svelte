<script lang="ts">
  // The Grimoire's tree (decision 0080): folders, then presets, then scenes, at every level.
  //
  // - At the default width it's the whole Grimoire: drag a scene or preset into the Tapestry,
  //   drop sounds and videos on a scene, double-click a scene to add it on top or a preset to
  //   load it. A click selects; a preset is edited from its menu (Edit). Clicking a folder
  //   opens or folds it, and makes it the open folder for "Ignore folders" in the filter menu.
  //   A search, or "Ignore folders", lists items in one list instead.
  // - When the Grimoire is wider, `foldersOnly` turns it into the folder column: clicking a
  //   folder shows what's in it on the right (GrimoireCards.svelte).
  //
  // Dropping a scene, preset or folder on a folder (or on anything in it) moves it there.
  import { ArrowUp, ChevronDown, ChevronRight, Ellipsis, Folder, FolderOpen, Layers, Library } from "@lucide/svelte";
  import { addSceneOnTop, loadPreset } from "../lib/actions";
  import { api } from "../lib/api";
  import {
    dropOnFolder,
    filtering,
    findNode,
    flatten,
    folderAccepts,
    folderLabel,
    parentOf,
    searching,
    folderMenu,
    isFolded,
    presetMenu,
    sceneMenu,
    startDrag,
    toggleFold,
    type FolderNode,
  } from "../lib/grimoire";
  import { project, run, ui } from "../lib/store.svelte";
  import type { Scene, StackPreset } from "../lib/types";
  import { openMenu } from "./ContextMenu.svelte";
  import SceneContents from "./SceneContents.svelte";

  let { root, foldersOnly = false }: { root: FolderNode; foldersOnly?: boolean } = $props();

  const p = $derived(project()!);
  /** Scenes in the tapestry (highlighted), and those of them turned on (a filled dot; turned
   *  off, an open one). */
  const inTapestry = $derived(new Set(p.stack.map((e) => e.scene)));
  const enabled = $derived(new Set(p.stack.filter((e) => e.enabled).map((e) => e.scene)));
  const open = (path: string) => !isFolded(path);
  /** One list instead of the tree: search results (from the whole Grimoire), or everything in
   *  the open folder and below ("Ignore folders"). Only at the default width; when wider,
   *  the cards do this (GrimoireCards.svelte). */
  const list = $derived.by(() => {
    if (foldersOnly) return null;
    if (searching()) return { title: "Found", up: null, ...flatten(root) };
    if (!ui.grimoire.flat) return null;
    const node = findNode(root, ui.grimoire.folder) ?? root;
    return { title: node.path ? `All in ${node.name}` : "All in the Grimoire", up: node.path ? parentOf(node.path) : null, ...flatten(node) };
  });

  /** The folder a drop would go to, highlighted. */
  let over = $state<string | null>(null);
  /** The scene a dragged sound or video is over. */
  let soundTarget = $state<string | null>(null);
  $effect(() => {
    if (!ui.drag) {
      over = null;
      soundTarget = null;
    }
  });

  /** dragover for anything that stands for folder `path` (the folder, or an item in it). */
  function overFolder(e: DragEvent, path: string): boolean {
    if (!folderAccepts(p, path)) return false;
    e.preventDefault();
    e.stopPropagation();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    over = path;
    return true;
  }

  function dropFolder(e: DragEvent, path: string): boolean {
    if (!folderAccepts(p, path)) return false;
    e.preventDefault();
    e.stopPropagation();
    over = null;
    dropOnFolder(p, path);
    return true;
  }

  function sceneDragOver(e: DragEvent, scene: Scene) {
    if (overFolder(e, scene.group ?? "")) return;
    if (ui.drag?.kind !== "sound" && ui.drag?.kind !== "video") return;
    e.preventDefault();
    e.stopPropagation();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
    soundTarget = scene.id;
  }

  function sceneDrop(e: DragEvent, scene: Scene) {
    if (dropFolder(e, scene.group ?? "")) return;
    const drag = ui.drag;
    if (drag?.kind !== "sound" && drag?.kind !== "video") return;
    e.preventDefault();
    e.stopPropagation();
    soundTarget = null;
    ui.drag = null;
    // A video joins the scene's video playlist; a sound goes where its category goes.
    run(drag.kind === "video" ? api.addVideoToScene(scene.id, drag.id) : api.addSoundToScene(scene.id, drag.id));
  }

  function clickFolder(node: FolderNode) {
    ui.grimoire.folder = node.path;
    if (!foldersOnly) toggleFold(node.path);
  }

  const editing = (kind: "scene" | "preset", id: string) => ui.focus?.kind === kind && ui.focus.id === id;
</script>

{#snippet folderRow(node: FolderNode, depth: number)}
  {@const isOpen = open(node.path)}
  <div
    class="row folder"
    class:over={over === node.path}
    class:current={foldersOnly && ui.grimoire.folder === node.path}
    class:open-folder={!foldersOnly && ui.grimoire.flat && ui.grimoire.folder === node.path}
    style:padding-left="{0.3 + depth * 1.05}rem"
    role="treeitem"
    aria-expanded={isOpen}
    aria-selected={foldersOnly && ui.grimoire.folder === node.path}
    tabindex="0"
    draggable="true"
    ondragstart={(e) => startDrag(e, { kind: "grimoireFolder", path: node.path })}
    ondragend={() => (ui.drag = null)}
    ondragover={(e) => overFolder(e, node.path)}
    ondragleave={() => over === node.path && (over = null)}
    ondrop={(e) => dropFolder(e, node.path)}
    onclick={() => clickFolder(node)}
    onkeydown={(e) => e.key === "Enter" && clickFolder(node)}
    oncontextmenu={(e) => openMenu(e, folderMenu(node.path), node.name)}
  >
    <button
      class="chevron"
      class:none={foldersOnly && !node.folders.length}
      tabindex="-1"
      title={isOpen ? "Fold" : "Unfold"}
      onclick={(e) => {
        e.stopPropagation();
        toggleFold(node.path);
      }}
    >
      {#if isOpen && (node.folders.length || !foldersOnly)}<ChevronDown size={13} />{:else}<ChevronRight size={13} />{/if}
    </button>
    {#if isOpen}<FolderOpen size={15} />{:else}<Folder size={15} />{/if}
    <span class="name">{node.name}</span>
    <span class="count">{node.count}</span>
    <button class="icon more" title="Folder options" onclick={(e) => openMenu(e, folderMenu(node.path), node.name)}><Ellipsis size={15} /></button>
  </div>
{/snippet}

{#snippet presetRow(preset: StackPreset, depth: number, where: string | null = null)}
  {@const loaded = p.stackOrigin === preset.id}
  <div
    class="row preset"
    data-item={preset.id}
    class:live={loaded}
    class:editing={editing("preset", preset.id)}
    class:selected={ui.grimoire.selected === preset.id}
    style:padding-left="{0.55 + depth * 1.05}rem"
    role="treeitem"
    aria-selected={ui.grimoire.selected === preset.id}
    tabindex="0"
    draggable="true"
    title={`Preset${loaded ? " · loaded in the tapestry" : ""}\nDouble-click to load · drag into the tapestry to add its scenes · right-click to edit`}
    ondragstart={(e) => startDrag(e, { kind: "preset", id: preset.id })}
    ondragend={() => (ui.drag = null)}
    ondragover={(e) => overFolder(e, preset.group ?? "")}
    ondrop={(e) => dropFolder(e, preset.group ?? "")}
    onclick={() => (ui.grimoire.selected = preset.id)}
    ondblclick={() => loadPreset(preset.id)}
    onkeydown={(e) => e.key === "Enter" && loadPreset(preset.id)}
    oncontextmenu={(e) => openMenu(e, presetMenu(p, preset), preset.name)}
  >
    <span class="mark" class:loaded><Layers size={13} /></span>
    <span class="name">{preset.name}{#if where}<span class="where">{where}</span>{/if}</span>
    <span class="count">{preset.stack.length} scene{preset.stack.length === 1 ? "" : "s"}</span>
    <button class="icon more" title="Preset options" onclick={(e) => openMenu(e, presetMenu(p, preset), preset.name)}><Ellipsis size={15} /></button>
  </div>
{/snippet}

{#snippet sceneRow(scene: Scene, depth: number, where: string | null = null)}
  <div
    class="row scene"
    data-item={scene.id}
    class:live={inTapestry.has(scene.id)}
    class:target={soundTarget === scene.id}
    class:editing={editing("scene", scene.id)}
    class:selected={ui.grimoire.selected === scene.id}
    style:padding-left="{0.55 + depth * 1.05}rem"
    role="treeitem"
    aria-selected={ui.grimoire.selected === scene.id}
    tabindex="0"
    draggable="true"
    title={`${scene.name}\nDrag into the tapestry · double-click to add on top`}
    ondragstart={(e) => startDrag(e, { kind: "scene", id: scene.id })}
    ondragend={() => (ui.drag = null)}
    ondragover={(e) => sceneDragOver(e, scene)}
    ondragleave={() => soundTarget === scene.id && (soundTarget = null)}
    ondrop={(e) => sceneDrop(e, scene)}
    onclick={() => (ui.grimoire.selected = scene.id)}
    ondblclick={() => addSceneOnTop(scene.id)}
    onkeydown={(e) => e.key === "Enter" && addSceneOnTop(scene.id)}
    oncontextmenu={(e) => openMenu(e, sceneMenu(scene), scene.name)}
  >
    <span
      class="dot"
      class:in={inTapestry.has(scene.id)}
      class:on={enabled.has(scene.id)}
      title={enabled.has(scene.id) ? "In the tapestry" : inTapestry.has(scene.id) ? "In the tapestry, turned off" : ""}
    ></span>
    <span class="name-line">
      <span class="name">{scene.name}{#if where}<span class="where">{where}</span>{/if}</span>
      <span class="contents"><SceneContents {scene} size={11} /></span>
    </span>
    {#if scene.hotkey}<kbd>{scene.hotkey}</kbd>{/if}
    <button class="icon more" title="Scene options" onclick={(e) => openMenu(e, sceneMenu(scene), scene.name)}><Ellipsis size={15} /></button>
  </div>
{/snippet}

{#snippet level(node: FolderNode, depth: number)}
  {#each node.folders as folder (folder.path)}
    {@render folderRow(folder, depth)}
    {#if open(folder.path)}{@render level(folder, depth + 1)}{/if}
  {/each}
  {#if !foldersOnly}
    {#each node.presets as preset (preset.id)}{@render presetRow(preset, depth)}{/each}
    {#each node.scenes as scene (scene.id)}{@render sceneRow(scene, depth)}{/each}
  {/if}
{/snippet}

<div
  class="tree"
  class:over-top={over === ""}
  role="tree"
  tabindex="-1"
  ondragover={(e) => overFolder(e, "")}
  ondragleave={(e) => {
    // Only when leaving the tree itself (WebKitGTK gives no relatedTarget to check).
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    if (e.clientX <= r.left || e.clientX >= r.right || e.clientY <= r.top || e.clientY >= r.bottom) over = null;
  }}
  ondrop={(e) => dropFolder(e, "")}
>
  {#if list}
    <div class="list-head">
      {#if list.up !== null}
        <button class="icon" title="Up a level" onclick={() => (ui.grimoire.folder = list.up ?? "")}><ArrowUp size={14} /></button>
      {/if}
      <span class="list-title">{list.title}</span>
      <span class="count">{list.presets.length + list.scenes.length}</span>
    </div>
    {#each list.presets as preset (preset.id)}{@render presetRow(preset, 0, folderLabel(preset.group))}{/each}
    {#each list.scenes as scene (scene.id)}{@render sceneRow(scene, 0, folderLabel(scene.group))}{/each}
    {#if !list.presets.length && !list.scenes.length}<p class="empty">Nothing matches.</p>{/if}
  {:else if foldersOnly}
    <!-- The top level, for what isn't in a folder (and to move things out of one). -->
    <div
      class="row folder top"
      class:over={over === ""}
      class:current={ui.grimoire.folder === ""}
      role="treeitem"
      aria-selected={ui.grimoire.folder === ""}
      tabindex="0"
      onclick={() => (ui.grimoire.folder = "")}
      onkeydown={(e) => e.key === "Enter" && (ui.grimoire.folder = "")}
    >
      <Library size={15} />
      <span class="name">Top level</span>
      <span class="count">{root.presets.length + root.scenes.length}</span>
      <!-- Takes the room of the other rows' ⋯ button, so the counts line up. -->
      <button class="icon more spacer" tabindex="-1" aria-hidden="true"><Ellipsis size={15} /></button>
    </div>
  {/if}
  {#if !list}{@render level(root, 0)}{/if}
  {#if !list && !foldersOnly && root.count === 0}
    <p class="empty">
      {#if filtering()}Nothing matches.{:else}No scenes yet. Create one, then drag sounds from the Library into it.{/if}
    </p>
  {/if}
</div>

<style>
  .tree {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 0.1rem 0.7rem 0.8rem;
    border-radius: var(--radius);
  }
  .tree.over-top {
    outline: 1.5px dashed color-mix(in srgb, var(--accent) 70%, transparent);
    outline-offset: -2px;
  }
  .row {
    flex: none;
    display: flex;
    align-items: center;
    gap: 0.45rem;
    min-height: 1.75rem;
    padding: 0.15rem 0.3rem;
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--side-text);
    font-size: 0.86rem;
    cursor: grab;
    user-select: none;
  }
  .row:hover {
    background: color-mix(in srgb, var(--side-text) 7%, transparent);
  }
  .row:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .row.selected {
    background: color-mix(in srgb, var(--side-text) 10%, transparent);
  }
  .row.editing {
    border-color: var(--side-text);
  }
  .row.over,
  .row.target {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .folder {
    font-weight: 600;
    cursor: pointer;
  }
  .folder.current {
    background: var(--accent);
    color: var(--accent-text);
  }
  .folder.current .count,
  .folder.current .chevron,
  .folder.current .more {
    color: inherit;
  }
  .folder.top {
    padding-left: 1.6rem;
  }
  .folder.open-folder {
    border-color: color-mix(in srgb, var(--side-text) 40%, transparent);
  }
  .more.spacer {
    visibility: hidden;
  }
  .where {
    margin-left: 0.5rem;
    font-size: 0.7rem;
    font-style: normal;
    font-weight: 400;
    color: var(--side-muted);
  }
  .list-head {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.1rem 0.3rem 0.3rem;
    color: var(--side-muted);
  }
  .list-head .icon {
    padding: 0.1rem;
    color: inherit;
  }
  .list-title {
    flex: 1;
    font-size: 0.72rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .chevron {
    border: none;
    background: none !important;
    padding: 0;
    color: var(--side-muted);
    display: inline-grid;
    place-items: center;
  }
  .chevron.none {
    visibility: hidden;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .preset .name {
    font-style: italic;
  }
  .count {
    flex: none;
    font-size: 0.72rem;
    color: var(--side-muted);
    font-weight: 400;
  }
  .mark {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: 0.75rem;
    color: var(--side-text);
  }
  .mark.loaded {
    color: var(--accent);
  }
  /* In the tapestry (a scene) or loaded in it (a preset): the accent colour, what's live. */
  .row.live .name {
    color: var(--accent);
  }
  .dot {
    flex: none;
    width: 0.4rem;
    height: 0.4rem;
    margin: 0 0.18rem;
    border-radius: 50%;
    border: 1px solid var(--side-muted);
  }
  .dot.in {
    border-color: var(--accent);
  }
  .dot.on {
    background: var(--accent);
  }
  .contents {
    flex: none;
    color: var(--side-muted);
  }
  .contents :global(.contents) {
    flex-wrap: nowrap;
    gap: 0.4rem;
    font-size: 0.66rem;
  }
  kbd {
    flex: none;
    color: var(--side-muted);
    font-size: 0.66rem;
  }
  .more {
    flex: none;
    padding: 0.1rem;
    color: var(--side-muted);
    opacity: 0;
  }
  .row:hover .more,
  .row:focus-within .more {
    opacity: 1;
  }
  /* No hover on touch screens: the menu is a long press away, but keep the button visible. */
  @media (hover: none) {
    .more {
      opacity: 1;
    }
  }
  .empty {
    margin: 0.4rem 0.3rem;
    color: var(--side-muted);
    font-size: 0.85rem;
    line-height: 1.45;
  }
</style>
