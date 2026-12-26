<script lang="ts">
  // Right panel: buttons for the effects of every enabled scene, top scene first. Its width is
  // dragged at its left edge (Workspace.svelte), and the buttons take one to four columns.
  // Clicking an effect plays it; clicking it again while it plays stops it. Below them, the
  // video effects (decision 0035), which share the column.
  // `compact` is the mini player's Effects tab (decision 0049): its tab names it, and video
  // effects are left to the full window.
  import { fitText } from "../lib/fit";
  import { Film, Image as ImageIcon, Pencil, Zap } from "@lucide/svelte";
  import { openVideoInLibrary } from "../lib/actions";
  import { openMenu } from "./ContextMenu.svelte";
  import { isImage, videoById, videoEnabled } from "../lib/video";
  import { api } from "../lib/api";
  import { openSoundInLibrary, run, sceneById, soundById, ui } from "../lib/store.svelte";

  let { compact = false }: { compact?: boolean } = $props();
  /** A key as shown on its button: letters in capitals, like a keyboard's keys. */
  const keyLabel = (key: string) => (key.length === 1 ? key.toUpperCase() : key);

  const snapshot = $derived(ui.snapshot!);
  const playing = $derived(new Set(snapshot.playback.playingEffects));
  const missing = $derived(new Set(snapshot.missing));
  /** Names of the enabled scenes the effects come from, top first. */
  const sources = $derived(
    [...snapshot.project!.stack]
      .reverse()
      .filter((e) => e.enabled)
      .map((e) => sceneById(e.scene))
      .filter((s) => s && s.effects.length > 0)
      .map((s) => s!.name),
  );
</script>

<aside class:compact data-tour="effects">
  <!-- Sound effects take the room the video effects leave, and scroll in it. -->
  <div class="area sounds">
    {#if !compact}<h2 class="display" use:fitText>Effects</h2>{/if}
    {#if sources.length}<span class="caps source">From {[...new Set(sources)].join(" · ")}</span>{/if}
    {#if snapshot.mix.effects.length === 0}
      <p class="muted">The effects of the scenes in the tapestry appear here.</p>
    {/if}
    <div class="pad">
      {#each snapshot.mix.effects as id (id)}
        {@const sound = soundById(id)}
        {#if sound}
          <button
            class:active={playing.has(id)}
            disabled={missing.has(id)}
            onclick={() => run(api.toggleEffect(id))}
            oncontextmenu={(e) => openMenu(e, [{ label: "Edit in the Library (hotkey…)", icon: Pencil, action: () => openSoundInLibrary(id) }], sound.name)}
            title={(playing.has(id) ? "Click to stop" : "Play") + (sound.hotkey ? ` · key ${keyLabel(sound.hotkey)}` : "")}
          >
            <Zap size={13} />
            <span class="name">{sound.name}</span>
            {#if sound.hotkey}<kbd>{keyLabel(sound.hotkey)}</kbd>{/if}
          </button>
        {/if}
      {/each}
    </div>
  </div>
  {#if !compact && videoEnabled() && snapshot.mix.videoEffects.length > 0}
    <!-- Video effects (decision 0035): as tall as they need, up to half the column. -->
    <div class="area videos">
      <h2 class="display" use:fitText>Video effects</h2>
      <span class="caps source">Replaces the scene's video until it ends (an image: for a few seconds)</span>
      <div class="pad">
        {#each snapshot.mix.videoEffects as id (id)}
          {@const video = videoById(id)}
          {#if video}
            {@const on = snapshot.videoEffect === id}
            <button
              class:active={on}
              disabled={missing.has(id)}
              onclick={() => run(api.playVideoEffect(id))}
              oncontextmenu={(e) => openMenu(e, [{ label: "Edit in the Library (hotkey…)", icon: Pencil, action: () => openVideoInLibrary(id) }], video.name)}
              title={(on ? "Click to stop it" : "Play it in the video window") + (video.hotkey ? ` · key ${keyLabel(video.hotkey)}` : "")}
            >
              {#if isImage(video)}<ImageIcon size={13} />{:else}<Film size={13} />{/if}
              <span class="name">{video.name}</span>
              {#if video.hotkey}<kbd>{keyLabel(video.hotkey)}</kbd>{/if}
            </button>
          {/if}
        {/each}
      </div>
    </div>
  {/if}
</aside>

<style>
  aside {
    background: var(--fx-bg);
    border-left: 1px solid var(--rule);
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }
  aside.compact {
    flex: 1;
    background: none;
    border-left: none;
  }
  aside.compact .area {
    padding: 0.8rem 0.75rem;
    gap: 0.5rem;
  }
  .area {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
    padding: 1.4rem 1.1rem;
    min-height: 0;
    overflow: auto;
  }
  /* Basis 0: the sound effects get only the room left over, never pushing the videos out. */
  .area.sounds {
    flex: 1 1 0;
  }
  .area.videos {
    flex: 0 0 auto;
    max-height: 50%;
    padding-top: 1rem;
    border-top: 1px solid var(--rule);
  }
  h2 {
    font-size: 1.9rem;
  }
  .source {
    color: var(--muted);
    font-size: 0.6rem;
    line-height: 1.6;
  }
  p {
    margin: 0;
    font-size: 0.85rem;
    line-height: 1.45;
  }
  /* As many columns as fit at 8.5rem each, from one (each button full width, in a narrow
     column) up to four (decision 0083): the % term stops a fifth column. */
  .pad {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(max(8.5rem, calc((100% - 3 * 0.55rem) / 4)), 1fr));
    gap: 0.55rem;
  }
  /* One line: the icon, the name (wrapping when long), the hotkey at the end (decision 0077). */
  .pad button {
    min-height: 2.6rem;
    padding: 0.45rem 0.6rem;
    flex-direction: row;
    align-items: center;
    justify-content: flex-start;
    gap: 0.45rem;
    background: var(--surface);
    border-color: var(--rule);
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.85rem;
    font-weight: 600;
    white-space: normal;
    text-align: left;
    color: var(--text);
  }
  /* A long name (or one long word) wraps inside the button instead of running out of it. */
  .pad button {
    min-width: 0;
    overflow: hidden;
  }
  .pad button .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .pad button :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .pad button kbd {
    flex: none;
  }
  .pad button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .pad button.active :global(svg) {
    color: var(--accent-text);
  }
  .pad button.active kbd {
    color: var(--accent-text);
    border-color: var(--accent-text);
  }
</style>
