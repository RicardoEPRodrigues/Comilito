<script lang="ts">
  // The Grimoire (decision 0080): every scene and preset in one tree of folders, in the left
  // column. It replaced the Scenes and Presets tabs.
  //
  //   Grimoire  50 scenes · 9 presets                 [▌▌]   ← width toggle
  //   [Search scenes, presets or sounds      ] [filter]
  //   tree (default width), or folders | cards (half, wide)
  //   [+ New scene] [New preset] [New folder]
  //
  // Its width is dragged at its edge, or toggled between the default and half the window with
  // the button at the top; Workspace.svelte works out what it makes of the window
  // (`ui.grimoireMode`), and `split` says whether there's room for folders and cards.
  import { BookmarkPlus, FolderPlus, Plus, Search } from "@lucide/svelte";
  import { newGrimoireFolder, newScene, saveTapestryAsPreset } from "../lib/actions";
  import { buildTree, filterMenu, filterOn } from "../lib/grimoire";
  import { project, remember, toggleGrimoireWidth, ui } from "../lib/store.svelte";
  import FilterButton from "./FilterButton.svelte";
  import GrimoireCards from "./GrimoireCards.svelte";
  import GrimoireTree from "./GrimoireTree.svelte";

  let { split }: { split: boolean } = $props();

  const p = $derived(project()!);
  const g = ui.grimoire;
  const root = $derived(buildTree(p, ui.snapshot?.grimoireFolders ?? []));
  const counts = $derived(`${plural(p.scenes.length, "scene")} · ${plural(p.stackPresets.length, "preset")}`);
  /** Where New scene and New folder put things: the open folder when it's showing. */
  const here = $derived(split ? g.folder || null : null);

  // The open folder is remembered, like the width.
  $effect(() => remember("grimoireFolder", g.folder));

  /** The toggle's picture: how much of the window the Grimoire takes now. */
  const glyph = $derived({ default: 28, half: 52, wide: 76 }[ui.grimoireMode]);
  const toggleTitle = $derived(
    ui.grimoireMode === "default"
      ? "Widen the Grimoire to half the window (or drag its edge)"
      : "Back to the Grimoire's default width (or drag its edge)",
  );

  function plural(n: number, one: string) {
    return `${n} ${one}${n === 1 ? "" : "s"}`;
  }

  const menu = $derived(filterMenu(g, g.folder));
</script>

<aside class="grimoire" class:split>
  <div class="top">
    <h2 class="display">Grimoire</h2>
    <span class="counts" title={counts}>{counts}</span>
    <span class="spacer"></span>
    <button class="icon width-toggle" data-tour="grimoire-width" class:wider={ui.grimoireMode !== "default"} title={toggleTitle} onclick={toggleGrimoireWidth}>
      <span class="glyph"><span style:width="{glyph}%"></span></span>
    </button>
  </div>

  <div class="find">
    <label class="search">
      <Search size={14} />
      <input type="search" placeholder="Search scenes, presets or sounds" bind:value={g.search} />
    </label>
    <FilterButton active={filterOn(g)} items={menu} />
  </div>

  {#if split}
    <div class="columns">
      <nav class="folders" aria-label="Folders"><GrimoireTree {root} foldersOnly /></nav>
      <GrimoireCards {root} />
    </div>
  {:else}
    <GrimoireTree {root} />
  {/if}

  <div class="foot">
    <button class="new-scene" onclick={() => newScene(here)}><Plus size={14} />New scene</button>
    <button
      class="icon boxed"
      title={p.stack.length ? "New preset: save the tapestry as a preset" : "New preset: build a tapestry first, then save it as a preset"}
      disabled={p.stack.length === 0}
      onclick={() => saveTapestryAsPreset()}
    >
      <BookmarkPlus size={15} />
    </button>
    <button class="icon boxed" title={here ? "New folder inside this one" : "New folder"} onclick={() => newGrimoireFolder(here)}>
      <FolderPlus size={15} />
    </button>
  </div>
</aside>

<style>
  .grimoire {
    background: var(--side-bg);
    color: var(--side-text);
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    margin: 0.85rem 0.9rem 0.5rem 1rem;
    padding-bottom: 0.45rem;
    border-bottom: 1px solid color-mix(in srgb, var(--side-muted) 60%, transparent);
  }
  h2 {
    margin: 0;
    font-size: 1.45rem;
    font-weight: 400;
    line-height: 1;
  }
  .counts {
    font-size: 0.72rem;
    color: var(--side-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .spacer {
    flex: 1;
  }
  .width-toggle {
    flex: none;
    padding: 0.3rem;
    color: var(--side-muted);
  }
  .width-toggle:hover,
  .width-toggle.wider {
    color: var(--side-text);
  }
  /* A tiny window: the filled part is how much of it the Grimoire takes. */
  .glyph {
    display: block;
    width: 15px;
    height: 11px;
    border: 1.2px solid currentColor;
    border-radius: 1.5px;
  }
  .glyph span {
    display: block;
    height: 100%;
    background: currentColor;
  }
  .find {
    display: flex;
    gap: 0.4rem;
    margin: 0 0.9rem 0.5rem 1rem;
  }
  .search {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0 0.5rem;
    background: var(--surface);
    color: var(--muted);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: none;
    background: none;
    padding: 0.35rem 0;
    color: var(--text);
    outline: none;
  }
  .columns {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 0.2rem;
  }
  .folders {
    flex: 0 0 clamp(11rem, 32%, 15rem);
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-right: 1px solid color-mix(in srgb, var(--side-muted) 55%, transparent);
  }
  .foot {
    display: flex;
    gap: 0.4rem;
    padding: 0.6rem 0.9rem 0.9rem 1rem;
  }
  .new-scene {
    flex: 1;
    justify-content: center;
    border-color: var(--side-text);
  }
  .split .new-scene {
    flex: 0 1 14rem;
  }
  .boxed {
    flex: none;
    border: 1px solid var(--side-text);
    color: var(--side-text);
    padding: 0.35rem;
  }
</style>
