<script lang="ts">
  // A scene's page in the centre panel (decision 0017), for scenes that aren't in the tapestry
  // too: a new scene, one opened from the Scenes list, a preset or a sound. It shows the same
  // details as an expanded tapestry entry (SceneDetails.svelte), and like there every change
  // applies at once (decision 0075). While this page is open, double-clicking a sound or video
  // in the Library adds it here (actions.ts, addToTargetScene).
  import { ArrowUpToLine, MousePointerClick, Plus } from "@lucide/svelte";
  import { onDestroy } from "svelte";
  import { api } from "../lib/api";
  import { addSceneOnTop, stopPreviewOnLeave } from "../lib/actions";
  import { project, run, sceneById, ui } from "../lib/store.svelte";
  import Capital from "./Capital.svelte";
  import SceneDetails from "./SceneDetails.svelte";
  import Watermark from "./Watermark.svelte";

  let { id }: { id: string } = $props();
  // Sounds previewed from this page stop when it closes.
  onDestroy(() => stopPreviewOnLeave());

  const scene = $derived(sceneById(id));
  const p = $derived(project()!);
  const usedIn = $derived.by(() => {
    const inStack = p.stack.some((e) => e.scene === id);
    const presets = p.stackPresets.filter((pr) => pr.stack.some((e) => e.scene === id)).length;
    const parts = [];
    if (inStack) parts.push("in the tapestry");
    if (presets) parts.push(`in ${presets} preset${presets === 1 ? "" : "s"}`);
    return parts.length ? `Used ${parts.join(" and ")}` : "Not used yet";
  });

  function rename(value: string) {
    const current = sceneById(id);
    const name = value.trim();
    if (!current || !name || name === current.name) return;
    run(api.updateScene({ ...$state.snapshot(current), name }));
  }

  let dropOver = $state(false);
</script>

{#if scene}
  <div
    class="editor"
    class:drop-over={dropOver}
    role="region"
    aria-label="Scene editor"
    ondragover={(e) => {
      if (ui.drag?.kind !== "sound" && ui.drag?.kind !== "video") return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
      dropOver = true;
    }}
    ondragleave={(e) => {
      // WebKitGTK gives no relatedTarget: check whether the pointer really left.
      const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
      if (e.clientX <= r.left || e.clientX >= r.right || e.clientY <= r.top || e.clientY >= r.bottom) dropOver = false;
    }}
    ondrop={(e) => {
      const drag = ui.drag;
      if (drag?.kind !== "sound" && drag?.kind !== "video") return;
      e.preventDefault();
      // Rust puts it where its category (or a video's kind) goes.
      run(drag.kind === "video" ? api.addVideoToScene(id, drag.id) : api.addSoundToScene(id, drag.id));
      ui.drag = null;
      dropOver = false;
    }}
  >
    <Watermark />
    <div class="head">
      <Capital name={scene.name} size={68} live />
      <div class="title">
        <input
          class="name display"
          value={scene.name}
          aria-label="Scene name"
          onchange={(e) => rename(e.currentTarget.value)}
          onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
        />
        <span class="caps muted">Scene{scene.group ? ` · ${scene.group}` : ""} · {usedIn}</span>
      </div>
      <button onclick={() => addSceneOnTop(id)} title="Add this scene on top of the tapestry"><ArrowUpToLine size={14} />Add on top</button>
    </div>
    {#if dropOver}
      <div class="banner drop"><Plus size={14} />Drop to add it to {scene.name}</div>
    {:else}
      <div class="banner"><MousePointerClick size={14} />Double-click a sound or video in the Library to add it here, or drag it in. Changes apply at once.</div>
    {/if}
    <SceneDetails sceneId={id} page />
  </div>
{/if}

<style>
  .editor {
    flex: 1;
    overflow: auto;
    padding: 1.5rem 2.4rem 2rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    position: relative;
  }
  .editor > :not(:global(.watermark)) {
    position: relative;
    z-index: 1;
  }
  .editor.drop-over {
    outline: 2px dashed var(--accent);
    outline-offset: -8px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 1.1rem;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .name {
    font-size: 2.6rem;
    background: transparent;
    border: 1px solid transparent;
    padding: 0 0.2rem;
    margin-left: -0.25rem;
    color: var(--text);
  }
  .name:hover,
  .name:focus {
    border-color: var(--rule);
  }
  .title .caps {
    font-size: 0.62rem;
  }
  .banner {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--muted);
    font-size: 0.82rem;
    padding: 0.45rem 0;
  }
  .banner.drop {
    background: var(--accent);
    color: var(--accent-text);
    padding: 0.45rem 0.8rem;
    border-radius: var(--radius);
    font-weight: 600;
  }
</style>
