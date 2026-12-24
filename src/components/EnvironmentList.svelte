<script lang="ts">
  // The middle column of the Library's Environments tab (decision 0089): the project's
  // environments by name, each with a button to hear the "Listen with" sound through it.
  import { Play, Square } from "@lucide/svelte";
  import { isListening, scenesUsingEnvironment, summary, toggleListen } from "../lib/environments";
  import { ui } from "../lib/store.svelte";
  import type { Environment } from "../lib/types";

  const snapshot = $derived(ui.snapshot!);
  const project = $derived(snapshot.project!);
  const envs = ui.environments;

  const TITLES = { all: "Environments", used: "In scenes", unused: "Unused" };

  const list = $derived.by(() => {
    const search = envs.search.trim().toLowerCase();
    return [...(project.environments ?? [])]
      .filter((env) => !search || env.name.toLowerCase().includes(search))
      .filter((env) => {
        if (envs.show === "all") return true;
        const used = scenesUsingEnvironment(project, env.id).length > 0;
        return envs.show === "used" ? used : !used;
      })
      .sort((a, b) => a.name.localeCompare(b.name));
  });

  /** Environments something is playing in now, marked like sounds in the tapestry. */
  const live = $derived.by(() => {
    const mix = snapshot.mix;
    const ids = new Set<string>();
    if (mix.environment) ids.add(mix.environment);
    for (const rooms of [mix.musicRooms, ...Object.values(mix.rooms ?? {})]) {
      if (rooms?.own) ids.add(rooms.own);
      for (const id of rooms?.outside ?? []) ids.add(id);
    }
    return ids;
  });

  /** Opening another environment asks about unsaved changes in the one being edited. */
  async function select(env: Environment) {
    if (envs.selected === env.id) return;
    if (ui.guard && !(await ui.guard())) return;
    envs.selected = env.id;
  }
</script>

<section class="list">
  <div class="head">
    <h2 class="display">{TITLES[envs.show]}</h2>
    <span class="caps muted">
      {list.length} environment{list.length === 1 ? "" : "s"}{envs.search ? ` matching “${envs.search}”` : ""}
    </span>
  </div>
  <div class="rows" role="listbox">
    {#each list as env (env.id)}
      {@const used = scenesUsingEnvironment(project, env.id).length}
      {@const listening = isListening(project, env.id)}
      <div
        class="row"
        class:selected={envs.selected === env.id}
        role="option"
        aria-selected={envs.selected === env.id}
        tabindex="0"
        onclick={() => select(env)}
        onkeydown={(e) => e.key === "Enter" && select(env)}
      >
        <button
          class="play"
          title={listening ? "Stop" : "Listen through it"}
          onclick={(e) => {
            e.stopPropagation();
            toggleListen(project, env);
          }}
        >
          {#if listening}<Square size={11} />{:else}<Play size={11} />{/if}
        </button>
        <div class="text">
          <span class="name">
            {env.name}
            {#if live.has(env.id)}<i class="live" title="Something in the tapestry plays in it"></i>{/if}
          </span>
          <span class="meta">{summary(env)}</span>
        </div>
        {#if used}<span class="used">{used} scene{used === 1 ? "" : "s"}</span>{/if}
      </div>
    {/each}
    {#if list.length === 0}
      <p class="empty">{envs.search || envs.show !== "all" ? "Nothing here matches." : "No environments yet. Create one, or restore the built-in ones."}</p>
    {/if}
  </div>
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
    flex-direction: column;
    gap: 0.1rem;
    padding: 1.1rem 1rem 0.7rem;
    border-bottom: 1px solid var(--rule);
  }
  h2 {
    font-size: 1.9rem;
  }
  .head .caps {
    font-size: 0.58rem;
  }
  .rows {
    flex: 1;
    overflow: auto;
  }
  .row {
    height: 54px;
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0 1rem;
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
  .play {
    width: 1.6rem;
    height: 1.6rem;
    border-radius: 50%;
    padding: 0;
    justify-content: center;
    border-color: var(--rule);
    flex: none;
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
    display: flex;
    align-items: center;
    gap: 0.35rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .live {
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 50%;
    background: var(--accent);
    flex: none;
  }
  .meta {
    font-size: 0.7rem;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .used {
    font-size: 0.68rem;
    color: var(--muted);
    flex: none;
  }
  .empty {
    padding: 1rem;
    color: var(--muted);
    font-size: 0.85rem;
  }
</style>
