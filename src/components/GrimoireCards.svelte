<script lang="ts">
  // The right side of the wider Grimoire (decision 0080): what's in the open folder as cards,
  // its folders first, then presets, then scenes. A grid that gets more columns as it widens
  // (one or two at half the window, more when wider). A search lists what it finds in the whole
  // Grimoire instead, and "Ignore folders" (filter menu) everything in the open folder and
  // below; each card then says which folder it's in.
  //
  // Nothing is edited here (scenes only ever in the Tapestry): click selects, double-click adds
  // a scene on top or loads a preset, drag into the Tapestry or onto a folder. A preset is
  // edited from its menu (Edit), in the Tapestry's place.
  import { ArrowUp, Ellipsis, Folder, Layers } from "@lucide/svelte";
  import { addSceneOnTop, leafOf, loadPreset } from "../lib/actions";
  import { api } from "../lib/api";
  import {
    dropOnFolder,
    findNode,
    flatten,
    folderAccepts,
    folderLabel,
    folderMenu,
    parentOf,
    presetMenu,
    sceneMenu,
    searching,
    startDrag,
    type FolderNode,
  } from "../lib/grimoire";
  import { project, run, sceneById, ui } from "../lib/store.svelte";
  import type { Scene, StackPreset } from "../lib/types";
  import Capital from "./Capital.svelte";
  import { openMenu } from "./ContextMenu.svelte";
  import SceneContents from "./SceneContents.svelte";

  let { root }: { root: FolderNode } = $props();

  const p = $derived(project()!);
  /** Scenes in the tapestry (highlighted), and those of them turned on (a filled dot; turned
   *  off, an open one). */
  const inTapestry = $derived(new Set(p.stack.map((e) => e.scene)));
  const enabled = $derived(new Set(p.stack.filter((e) => e.enabled).map((e) => e.scene)));
  const found = $derived(searching());
  /** One list without folders: search results, or "Ignore folders" for the open folder. */
  const results = $derived(found || ui.grimoire.flat);
  /** The open folder; back to the top level if it's gone (renamed, deleted, filtered out). */
  const node = $derived(findNode(root, ui.grimoire.folder) ?? root);
  const shown = $derived(
    found
      ? { folders: [], ...flatten(root) }
      : ui.grimoire.flat
        ? { folders: [], ...flatten(node) }
        : { folders: node.folders, presets: node.presets, scenes: node.scenes },
  );

  let over = $state<string | null>(null);
  let soundTarget = $state<string | null>(null);
  $effect(() => {
    if (!ui.drag) {
      over = null;
      soundTarget = null;
    }
  });

  function plural(n: number, one: string) {
    return `${n} ${one}${n === 1 ? "" : "s"}`;
  }

  const summary = $derived(
    [
      shown.scenes.length ? plural(shown.scenes.length, "scene") : "",
      shown.presets.length ? plural(shown.presets.length, "preset") : "",
      shown.folders.length ? plural(shown.folders.length, "folder") : "",
    ]
      .filter(Boolean)
      .join(" · ") || "Empty",
  );

  function overFolder(e: DragEvent, path: string): boolean {
    if (!folderAccepts(p, path)) return false;
    e.preventDefault();
    e.stopPropagation();
    over = path;
    return true;
  }

  function dropFolder(e: DragEvent, path: string): boolean {
    if (!folderAccepts(p, path)) return false;
    e.preventDefault();
    e.stopPropagation();
    dropOnFolder(p, path);
    return true;
  }

  function sceneDragOver(e: DragEvent, scene: Scene) {
    if (overFolder(e, scene.group ?? "")) return;
    if (ui.drag?.kind !== "sound" && ui.drag?.kind !== "video") return;
    e.preventDefault();
    e.stopPropagation();
    soundTarget = scene.id;
  }

  function sceneDrop(e: DragEvent, scene: Scene) {
    if (dropFolder(e, scene.group ?? "")) return;
    const drag = ui.drag;
    if (drag?.kind !== "sound" && drag?.kind !== "video") return;
    e.preventDefault();
    e.stopPropagation();
    ui.drag = null;
    run(drag.kind === "video" ? api.addVideoToScene(scene.id, drag.id) : api.addSoundToScene(scene.id, drag.id));
  }

  /** "Village of Barovia · Church · Mad Mary’s", top of the preset first. */
  function sceneNames(preset: StackPreset): string {
    const names = [...preset.stack].reverse().map((e) => sceneById(e.scene)?.name ?? "?");
    return names.length ? names.join(" · ") : "No scenes yet";
  }

  const where = folderLabel;
  const editing = (kind: "scene" | "preset", id: string) => ui.focus?.kind === kind && ui.focus.id === id;
</script>

<section
  class="cards"
  class:over-here={over === node.path && !found}
  aria-label="Folder contents"
  ondragover={(e) => !found && overFolder(e, node.path)}
  ondragleave={(e) => {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    if (e.clientX <= r.left || e.clientX >= r.right || e.clientY <= r.top || e.clientY >= r.bottom) over = null;
  }}
  ondrop={(e) => !found && dropFolder(e, node.path)}
>
  <div class="head">
    {#if !found && node.path}
      <button class="icon up" title="Up to {parentOf(node.path) ? leafOf(parentOf(node.path)) : 'the top level'}" onclick={() => (ui.grimoire.folder = parentOf(node.path))}>
        <ArrowUp size={15} />
      </button>
    {/if}
    <h3 class="display">{found ? "Found" : node.path ? node.name : "Top level"}</h3>
    {#if !found && ui.grimoire.flat}<span class="summary">and the folders inside ·</span>{/if}
    <span class="summary">{summary}</span>
  </div>

  <div class="grid">
    {#each shown.folders as folder (folder.path)}
      <div
        class="card folder"
        class:over={over === folder.path}
        role="button"
        tabindex="0"
        draggable="true"
        title="Open · drop scenes, presets or folders here to move them in"
        ondragstart={(e) => startDrag(e, { kind: "grimoireFolder", path: folder.path })}
        ondragend={() => (ui.drag = null)}
        ondragover={(e) => overFolder(e, folder.path)}
        ondragleave={() => over === folder.path && (over = null)}
        ondrop={(e) => dropFolder(e, folder.path)}
        onclick={() => (ui.grimoire.folder = folder.path)}
        onkeydown={(e) => e.key === "Enter" && (ui.grimoire.folder = folder.path)}
        oncontextmenu={(e) => openMenu(e, folderMenu(folder.path), folder.name)}
      >
        <Folder size={18} />
        <span class="name">{folder.name}</span>
        <span class="meta">{folder.count}</span>
      </div>
    {/each}

    {#each shown.presets as preset (preset.id)}
      {@const loaded = p.stackOrigin === preset.id}
      <div
        class="stacked"
        role="button"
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
        <span class="edge" aria-hidden="true"></span>
        <span class="card preset" class:editing={editing("preset", preset.id)} class:selected={ui.grimoire.selected === preset.id}>
          <span class="tile" class:loaded><Layers size={16} /></span>
          <span class="text">
            <span class="name" class:live={loaded}>{preset.name}</span>
            <span class="meta">{results ? `${where(preset.group)} · ` : ""}{sceneNames(preset)}</span>
          </span>
          <button class="icon more" title="Preset options" onclick={(e) => openMenu(e, presetMenu(p, preset), preset.name)}><Ellipsis size={15} /></button>
        </span>
      </div>
    {/each}

    {#each shown.scenes as scene (scene.id)}
      <div
        class="card scene"
        class:target={soundTarget === scene.id}
        class:editing={editing("scene", scene.id)}
        class:selected={ui.grimoire.selected === scene.id}
        role="button"
        tabindex="0"
        draggable="true"
        title="Drag into the tapestry · double-click to add on top"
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
        <Capital name={scene.name} size={34} live={inTapestry.has(scene.id)} />
        <span class="text">
          <span class="name" class:live={inTapestry.has(scene.id)}>
            {scene.name}
            {#if inTapestry.has(scene.id)}
              <i class="dot" class:off={!enabled.has(scene.id)} title={enabled.has(scene.id) ? "In the tapestry" : "In the tapestry, turned off"}></i>
            {/if}
          </span>
          {#if results}<span class="meta">{where(scene.group)}</span>{/if}
          <span class="meta"><SceneContents {scene} size={11} /></span>
        </span>
        {#if scene.hotkey}<kbd>{scene.hotkey}</kbd>{/if}
        <button class="icon more" title="Scene options" onclick={(e) => openMenu(e, sceneMenu(scene), scene.name)}><Ellipsis size={15} /></button>
      </div>
    {/each}
  </div>
  {#if !shown.folders.length && !shown.presets.length && !shown.scenes.length}
    <p class="empty">{results ? "Nothing matches." : "Nothing here yet. Drag scenes or presets onto this folder to move them in."}</p>
  {/if}
</section>

<style>
  .cards {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: auto;
    padding: 0 0.9rem 0.9rem 0.8rem;
    border-radius: var(--radius);
    container-type: inline-size;
  }
  .cards.over-here {
    outline: 1.5px dashed color-mix(in srgb, var(--accent) 70%, transparent);
    outline-offset: -2px;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    padding: 0.15rem 0 0.6rem;
  }
  .up {
    align-self: center;
    color: var(--side-muted);
    padding: 0.15rem;
  }
  h3 {
    margin: 0;
    font-size: 1.35rem;
    font-weight: 400;
    color: var(--side-text);
  }
  .summary {
    font-size: 0.75rem;
    color: var(--side-muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: 0.45rem;
    align-items: start;
  }
  .card {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-height: 3.1rem;
    padding: 0.4rem 0.45rem 0.4rem 0.5rem;
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    cursor: grab;
    user-select: none;
  }
  .card:hover {
    border-color: color-mix(in srgb, var(--text) 45%, var(--rule));
  }
  .card.selected {
    border-color: var(--text);
  }
  .card.editing {
    border: 2px solid var(--accent);
  }
  .card.over,
  .card.target {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, var(--surface));
  }
  .card.folder {
    background: color-mix(in srgb, var(--side-text) 6%, transparent);
    color: var(--side-text);
    border-color: color-mix(in srgb, var(--side-muted) 60%, transparent);
    cursor: pointer;
    font-weight: 600;
  }
  .card.folder .name {
    flex: 1;
  }
  /* A preset is a small stack of cards: one edge peeks out above it. */
  .stacked {
    display: flex;
    flex-direction: column;
    cursor: grab;
  }
  .edge {
    height: 4px;
    margin: 0 0.4rem;
    border: 1px solid var(--rule);
    border-bottom: none;
    border-radius: var(--radius) var(--radius) 0 0;
    background: color-mix(in srgb, var(--surface) 70%, var(--rule));
  }
  .card.preset {
    min-height: calc(3.1rem - 4px);
  }
  .tile {
    flex: none;
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--gold);
    border-radius: 2px;
  }
  .tile.loaded {
    color: var(--accent);
    border-color: var(--accent);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.12rem;
  }
  .name {
    font-weight: 600;
    font-size: 0.88rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .preset .name {
    font-style: italic;
  }
  .meta {
    font-size: 0.72rem;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .folder .meta {
    color: var(--side-muted);
    font-weight: 400;
  }
  .meta :global(.contents) {
    flex-wrap: nowrap;
    gap: 0.4rem;
  }
  /* In the tapestry, or the loaded preset: the accent colour, what's live. */
  .name.live {
    color: var(--accent);
  }
  .dot {
    display: inline-block;
    width: 0.38rem;
    height: 0.38rem;
    margin-left: 0.25rem;
    border-radius: 50%;
    background: var(--accent);
    vertical-align: middle;
  }
  .dot.off {
    background: none;
    border: 1px solid var(--accent);
  }
  kbd {
    flex: none;
    color: var(--muted);
    font-size: 0.66rem;
  }
  .more {
    flex: none;
    padding: 0.1rem;
    color: var(--muted);
    opacity: 0;
  }
  .card:hover .more,
  .card:focus-within .more {
    opacity: 1;
  }
  @media (hover: none) {
    .more {
      opacity: 1;
    }
  }
  .empty {
    color: var(--side-muted);
    font-size: 0.85rem;
  }
</style>
