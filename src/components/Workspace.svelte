<script lang="ts">
  // The main screen for an open project (designs D–G in pencil/comilito.pen):
  //
  //   header
  //   context bar (breadcrumbs, while editing something or in the Library)
  //   Scenes/Presets | Tapestry or an in-place editor | Effects     ← "tapestry" view
  //   …or the full-screen Library workspace                        ← "library" view
  //   Library drawer (tapestry view only)
  //   mixer bar
  //
  // …or the mini player (decision 0049): when turned on, or when the window is too narrow for
  // the columns above.
  import { Download, Info, Library, MonitorPlay, PictureInPicture2, Settings2, SlidersHorizontal, X } from "@lucide/svelte";
  import { videoEnabled } from "../lib/video";
  import { api } from "../lib/api";
  import { exportProject, relinkFromFolder } from "../lib/actions";
  import { askText, confirmAction, run, setMiniPlayer, showView, ui } from "../lib/store.svelte";
  import ContextBar from "./ContextBar.svelte";
  import EffectsPad from "./EffectsPad.svelte";
  import LeftPanel from "./LeftPanel.svelte";
  import LibraryDrawer from "./LibraryDrawer.svelte";
  import LibraryWorkspace from "./LibraryWorkspace.svelte";
  import MixerBar from "./MixerBar.svelte";
  import PresetEditor from "./PresetEditor.svelte";
  import PresetOutline from "./PresetOutline.svelte";
  import SceneEditor from "./SceneEditor.svelte";
  import TapestryPanel from "./TapestryPanel.svelte";
  import MiniPlayer from "./MiniPlayer.svelte";
  import { untrack } from "svelte";

  /** Narrower than this (CSS pixels, so the interface scale counts), the three columns don't
   *  fit: the mini player turns on. Widened again, it turns off. */
  const NARROW = 860;
  let width = $state(window.innerWidth);
  const narrow = $derived(width < NARROW);
  /** `narrow` when the effect below last ran; undefined before its first run. */
  let wasNarrow: boolean | undefined;
  $effect(() => {
    // Only the window's width (and an editor closing) drives this, not the mini player's own
    // state: the buttons turn it on before the window has shrunk, and reacting to that would
    // turn it straight back off. `untrack` reads `ui.mini.on` without re-running on its changes.
    const isNarrow = narrow;
    const crossed = isNarrow !== wasNarrow;
    wasNarrow = isNarrow;
    // Not while editing something in place or in the Library workspace: the mini player has
    // neither, and switching would throw away unsaved edits. Those stay until they're closed.
    const free = !ui.focus && ui.view === "tapestry";
    untrack(() => {
      if (isNarrow && free && !ui.mini.on) setMiniPlayer(true, false);
      else if (!isNarrow && crossed && ui.mini.on) setMiniPlayer(false, false);
    });
  });
  const mini = $derived(ui.mini.on);

  const snapshot = $derived(ui.snapshot!);
  const project = $derived(snapshot.project!);
  const missingCount = $derived(snapshot.missing.length);
  const running = $derived(ui.downloads.filter((d) => d.status === "running" || d.status === "queued").length);
  const convertingIds = $derived(ui.conversions.filter((c) => c.status === "running" || c.status === "queued").map((c) => c.id));
  const converting = $derived(convertingIds.length);
  const onlyTrims = $derived(ui.conversions.filter((c) => convertingIds.includes(c.id)).every((c) => c.trimming));

  async function removeMissing() {
    const ok = await confirmAction(
      "Remove sounds with missing files?",
      `${missingCount} sound(s) or video(s) will be removed from the library and from every scene.`,
      "Remove",
      true,
    );
    if (ok) run(api.removeMissingSounds());
  }

  async function rename() {
    const name = await askText("Rename project", "Name", project.name);
    if (name) run(api.renameProject(name));
  }

  async function closeProject() {
    if (ui.view === "library") await showView("tapestry");
    run(api.closeProject());
  }
</script>

<svelte:window bind:innerWidth={width} />

{#if mini}
  <MiniPlayer />
{:else}
<div class="workspace">
  <header>
    <button class="title display" onclick={rename} title="Rename project">{project.name}</button>
    <span class="spacer"></span>
    {#if running > 0}
      <span class="status">Downloading {running}…</span>
    {/if}
    {#if converting > 0}
      <button class="status link" onclick={() => (ui.convertOffer = { ids: convertingIds, origin: "library" })}>
        {onlyTrims ? "Trimming" : "Converting"} {converting} video{converting === 1 ? "" : "s"}…
      </button>
    {/if}
    {#if snapshot.analyzingRemaining > 0}
      <span class="status" title="Measuring loudness for normalization">Measuring loudness · {snapshot.analyzingRemaining} left</span>
    {:else if snapshot.hashingRemaining > 0}
      <span class="status" title="Fingerprinting audio files to find them again if they go missing">
        Fingerprinting · {snapshot.hashingRemaining} left
      </span>
    {/if}
    <nav>
      {#if videoEnabled()}
        <!-- Decision 0035: opens or closes the video window (for a TV or projector). -->
        <button class="video-toggle" class:on={snapshot.videoWindowOpen} title={snapshot.videoWindowOpen ? "Close the video window" : "Open the video window"} onclick={() => run(api.toggleVideoWindow())}>
          <MonitorPlay size={17} />Video
        </button>
      {/if}
      <button class="icon" title={ui.mini.canStayOnTop ? "Mini player: a small window that stays on top" : "Mini player: a small window"} onclick={() => setMiniPlayer(true)}>
        <PictureInPicture2 size={18} />
      </button>
      <button class="icon" class:on={ui.view === "library"} title="Library workspace" onclick={() => showView(ui.view === "library" ? "tapestry" : "library")}>
        <Library size={18} />
      </button>
      <button class="icon" title="Export…" onclick={exportProject}><Download size={18} /></button>
      <button class="icon" title="Project settings" onclick={() => (ui.editing = { kind: "projectSettings" })}><Settings2 size={18} /></button>
      <button class="icon" title="Preferences" onclick={() => (ui.editing = { kind: "preferences" })}><SlidersHorizontal size={18} /></button>
      <button class="icon" title="About" onclick={() => (ui.editing = { kind: "about" })}><Info size={18} /></button>
      <button class="icon" title="Close project" onclick={closeProject}><X size={18} /></button>
    </nav>
  </header>

  {#if snapshot.changedOnDisk}
    <div class="banner">
      <span>comilito.json was changed by another program (a sync tool?).</span>
      <button onclick={() => run(api.reloadProject())}>Reload from disk</button>
      <button onclick={() => run(api.keepMyVersion())}>Keep mine</button>
    </div>
  {/if}
  {#if missingCount > 0}
    <div class="banner">
      <span>
        {missingCount} file{missingCount === 1 ? "" : "s"} can't be found (missing sounds are listed under Missing
        files in the Library, missing videos are marked in its Video shelf).
      </span>
      <button onclick={relinkFromFolder}>Find in a folder…</button>
      <button class="danger" onclick={removeMissing}>Remove them</button>
    </div>
  {/if}

  {#if ui.focus || ui.view === "library"}
    <ContextBar />
  {/if}

  {#if ui.view === "library"}
    <main class="library">
      <LibraryWorkspace />
    </main>
  {:else}
    <main>
      <LeftPanel />
      <section class="centre">
        {#if ui.focus?.kind === "scene"}
          {#key ui.focus.id}<SceneEditor id={ui.focus.id} />{/key}
        {:else if ui.focus?.kind === "preset"}
          {#key ui.focus.id}<PresetEditor id={ui.focus.id} />{/key}
        {:else}
          <TapestryPanel />
        {/if}
      </section>
      {#if ui.focus?.kind === "preset" || (ui.focus?.kind === "scene" && ui.focus.from)}
        <PresetOutline />
      {:else}
        <EffectsPad />
      {/if}
    </main>
    <LibraryDrawer />
  {/if}

  <MixerBar />
</div>
{/if}

<style>
  .workspace {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0 1rem 0 1.4rem;
    height: 3.6rem;
    flex: none;
    background: var(--header-bg);
    color: var(--header-text);
  }
  .title {
    border: none;
    padding: 0;
    font-size: 1.9rem;
    text-transform: none;
    letter-spacing: 0;
    font-weight: 400;
  }
  .title:hover:not(:disabled) {
    background: none;
    text-decoration: underline;
    text-decoration-thickness: 1px;
  }
  .spacer {
    flex: 1;
  }
  .status {
    font-size: 0.78rem;
    opacity: 0.8;
  }
  button.status {
    background: none;
    border: none;
    color: inherit;
    padding: 0;
    text-transform: none;
    letter-spacing: 0;
    text-decoration: underline dotted;
  }
  nav {
    display: flex;
    gap: 0.15rem;
    align-items: center;
  }
  .video-toggle {
    color: inherit;
    border-color: transparent;
    padding: 0.3rem 0.6rem;
    margin-right: 0.3rem;
    font-size: 0.66rem;
  }
  .video-toggle.on {
    border-color: currentColor;
    background: color-mix(in srgb, currentColor 18%, transparent);
  }
  nav .on {
    background: color-mix(in srgb, currentColor 18%, transparent);
  }
  .banner {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.45rem 1rem;
    background: color-mix(in srgb, var(--warn) 18%, var(--bg));
    border-bottom: 1px solid var(--rule);
    font-size: 0.85rem;
  }
  .banner span {
    flex: 1;
  }
  .banner button {
    padding: 0.3rem 0.6rem;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(15rem, 19rem) 1fr minmax(13rem, 17rem);
  }
  /* Under 1100 px the side columns take their narrow size, leaving the Tapestry the room. */
  @media (max-width: 1100px) {
    main {
      grid-template-columns: 14rem 1fr 12rem;
    }
  }
  main.library {
    display: flex;
  }
  .centre {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    position: relative;
  }
</style>
