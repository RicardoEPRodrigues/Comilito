<script lang="ts">
  // The main screen for an open project (designs D–G in pencil/comilito.pen):
  //
  //   header
  //   context bar (breadcrumbs, while editing something or in the Library)
  //   Grimoire | Tapestry or an in-place editor | Effects            ← "tapestry" view
  //   (wider Grimoire, decision 0080: Grimoire | Tapestry, no Effects)
  //   …or the full-screen Library workspace                        ← "library" view
  //   Library drawer (tapestry view only)
  //   mixer bar
  //
  // …or the mini player (decision 0049): when turned on, or when the window is too narrow for
  // the columns above.
  import { Download, Info, Library, Menu, MonitorPlay, PictureInPicture2, Redo2, Settings2, SlidersHorizontal, Undo2, X } from "@lucide/svelte";
  import { videoEnabled } from "../lib/video";
  import { api } from "../lib/api";
  import { exportProject, relinkFromFolder, undoOrRedo } from "../lib/actions";
  import { openMenu, type MenuItem } from "./ContextMenu.svelte";
  import { askText, confirmAction, run, setEffectsWidth, setGrimoireShare, setMiniPlayer, showView, ui, type GrimoireMode } from "../lib/store.svelte";
  import ContextBar from "./ContextBar.svelte";
  import EffectsPad from "./EffectsPad.svelte";
  import Grimoire from "./Grimoire.svelte";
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

  // ---- The Grimoire's width (decision 0080) ----
  // Its edge is a divider that can be dragged to any width (double-click: back to the
  // default). The rest of the window adapts to the room it leaves:
  //   - the Grimoire shows folders and cards once it's wide enough for both (SPLIT_AT);
  //   - the Effects pad shows while the Tapestry keeps enough room beside it (EFFECTS_ROOM);
  //   - the Tapestry becomes a list, without opening scenes, when it gets narrow (LIST_BELOW).
  const SPLIT_AT = 520;
  const EFFECTS_ROOM = 800;
  const LIST_BELOW = 440;
  /** The Tapestry keeps at least this much room when the divider is dragged. */
  const TAPESTRY_MIN = 280;
  let mainWidth = $state(0);
  let grimoireWidth = $state(0);
  /** The Grimoire's width in px while the divider is dragged. */
  let dragWidth = $state<number | null>(null);

  const share = $derived(ui.grimoireShare);
  const custom = $derived(dragWidth !== null || share !== null);
  // ---- The Effects column's width (decision 0083) ----
  // Its left edge is a divider too. It can't squeeze the Tapestry under LIST_BELOW, and a
  // width remembered from a bigger window shrinks to fit a smaller one.
  const EFFECTS_MIN = 160;
  /** The Effects column's width in px while its divider is dragged. */
  let effectsDrag = $state<number | null>(null);
  const effectsMax = $derived(Math.max(EFFECTS_MIN, mainWidth - grimoireWidth - LIST_BELOW));
  const effectsPx = $derived.by(() => {
    const w = effectsDrag ?? ui.effectsWidth;
    return w === null ? null : Math.round(Math.max(EFFECTS_MIN, Math.min(effectsMax, w)));
  });
  // The default Effects column is between 13 and 17rem; 15rem is near enough to decide on.
  const effectsRoom = $derived(effectsPx ?? 240);
  const showEffects = $derived(!custom || mainWidth - grimoireWidth >= EFFECTS_ROOM - 240 + effectsRoom);
  const centreWidth = $derived(mainWidth - grimoireWidth - (showEffects ? effectsRoom : 0));
  const mode = $derived<GrimoireMode>(grimoireWidth < SPLIT_AT ? "default" : centreWidth < LIST_BELOW ? "wide" : "half");
  $effect(() => {
    ui.grimoireMode = mode;
  });

  /** The Grimoire's column; undefined: the stylesheet's default. */
  const grimoireColumn = $derived.by(() => {
    if (!custom) return undefined;
    const px = dragWidth ?? Math.max(200, Math.min(mainWidth - TAPESTRY_MIN, share! * mainWidth));
    return `${Math.round(px)}px`;
  });

  function effectsDividerMove(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    if (!el.hasPointerCapture(e.pointerId)) return;
    effectsDrag = el.parentElement!.getBoundingClientRect().right - e.clientX;
  }
  function effectsDividerUp() {
    if (effectsDrag === null) return;
    setEffectsWidth(effectsPx);
    effectsDrag = null;
  }

  function dividerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function dividerMove(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    if (!el.hasPointerCapture(e.pointerId)) return;
    const left = el.parentElement!.getBoundingClientRect().left;
    dragWidth = Math.max(200, Math.min(mainWidth - TAPESTRY_MIN, e.clientX - left));
  }
  function dividerUp() {
    if (dragWidth === null || !mainWidth) return;
    const px = dragWidth;
    dragWidth = null;
    setGrimoireShare(px / mainWidth);
  }

  // Editing a scene or preset needs an editable Tapestry: a Grimoire so wide that the Tapestry
  // is only a list steps back to half the window.
  $effect(() => {
    if (ui.focus && mode === "wide") untrack(() => setGrimoireShare(0.5));
  });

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

  /** What's used outside a session, in one menu where the close button was. */
  const appMenu = (): MenuItem[] => [
    { label: "Export…", icon: Download, action: exportProject },
    { label: "Project settings", icon: Settings2, action: () => (ui.editing = { kind: "projectSettings" }) },
    { label: "Preferences", icon: SlidersHorizontal, action: () => (ui.editing = { kind: "preferences" }) },
    { label: "About", icon: Info, action: () => (ui.editing = { kind: "about" }) },
    "separator",
    { label: "Close project", icon: X, action: closeProject },
  ];

  // The tooltips name the step, as in "Undo: delete “Storm” (Ctrl+Z)".
  const undoTitle = $derived(snapshot.undo ? `Undo: ${snapshot.undo} (Ctrl+Z)` : "Nothing to undo");
  const redoTitle = $derived(snapshot.redo ? `Redo: ${snapshot.redo} (Ctrl+Shift+Z)` : "Nothing to redo");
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
      <button class="icon" title={undoTitle} aria-label="Undo" disabled={!snapshot.undo} onclick={() => undoOrRedo()}><Undo2 size={18} /></button>
      <button class="icon" title={redoTitle} aria-label="Redo" disabled={!snapshot.redo} onclick={() => undoOrRedo(true)}><Redo2 size={18} /></button>
      <span class="nav-rule" aria-hidden="true"></span>
      {#if videoEnabled()}
        <!-- Decision 0035: opens or closes the video window (for a TV or projector). -->
        <button class="video-toggle" data-tour="video" class:on={snapshot.videoWindowOpen} title={snapshot.videoWindowOpen ? "Close the video window" : "Open the video window"} onclick={() => run(api.toggleVideoWindow())}>
          <MonitorPlay size={17} />Video
        </button>
      {/if}
      <button class="icon" title={ui.mini.canStayOnTop ? "Mini player: a small window that stays on top" : "Mini player: a small window"} onclick={() => setMiniPlayer(true)}>
        <PictureInPicture2 size={18} />
      </button>
      <button class="icon" data-tour="library-button" class:on={ui.view === "library"} title="Library workspace" onclick={() => showView(ui.view === "library" ? "tapestry" : "library")}>
        <Library size={18} />
      </button>
      <button class="icon" title="Export, settings, about, close" aria-label="Menu" onclick={(e) => openMenu(e, appMenu())}><Menu size={18} /></button>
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
    <main
      bind:clientWidth={mainWidth}
      class:dragging={dragWidth !== null || effectsDrag !== null}
      style:--grimoire-column={grimoireColumn}
      style:--effects-column={!showEffects ? "0px" : effectsPx !== null ? `${effectsPx}px` : undefined}
    >
      <div class="grimoire-slot" data-tour="grimoire" bind:clientWidth={grimoireWidth}><Grimoire split={mode !== "default"} /></div>
      <div
        class="divider"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize the Grimoire"
        title="Drag to resize the Grimoire · double-click for its default width"
        onpointerdown={dividerDown}
        onpointermove={dividerMove}
        onpointerup={dividerUp}
        onpointercancel={dividerUp}
        ondblclick={() => setGrimoireShare(null)}
      ></div>
      <section class="centre">
        {#if ui.focus?.kind === "scene"}
          {#key ui.focus.id}<SceneEditor id={ui.focus.id} />{/key}
        {:else if ui.focus?.kind === "preset"}
          {#key ui.focus.id}<PresetEditor id={ui.focus.id} />{/key}
        {:else}
          <TapestryPanel compact={mode === "wide"} />
        {/if}
      </section>
      {#if showEffects}
        <div
          class="divider"
          role="separator"
          aria-orientation="vertical"
          aria-label="Resize the Effects"
          title="Drag to resize the Effects · double-click for their default width"
          onpointerdown={dividerDown}
          onpointermove={effectsDividerMove}
          onpointerup={effectsDividerUp}
          onpointercancel={effectsDividerUp}
          ondblclick={() => setEffectsWidth(null)}
        ></div>
        {#if ui.focus?.kind === "preset" || (ui.focus?.kind === "scene" && ui.focus.from)}
          <PresetOutline />
        {:else}
          <EffectsPad />
        {/if}
      {/if}
      <!-- Without room for the Effects column beside a wide Grimoire, it's back when narrowed. -->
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
  .nav-rule {
    width: 1px;
    height: 1.25rem;
    margin: 0 0.45rem;
    background: currentColor;
    opacity: 0.35;
  }
  nav button:disabled {
    opacity: 0.4;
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
    /* Grimoire, divider, centre, divider, Effects; the dividers have no width of their own.
       A dragged width replaces a side column's default through its variable. */
    grid-template-columns:
      var(--grimoire-column, minmax(15rem, 19rem)) 0 1fr 0
      var(--effects-column, minmax(13rem, 17rem));
  }
  /* Under 1100 px the side columns take their narrow size, leaving the Tapestry the room. */
  @media (max-width: 1100px) {
    main {
      grid-template-columns: var(--grimoire-column, 14rem) 0 1fr 0 var(--effects-column, 12rem);
    }
  }
  .grimoire-slot {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .grimoire-slot > :global(*) {
    flex: 1;
  }
  /* col-resize: the "size handle" cursor for a column's edge, kept while dragging. */
  main.dragging {
    cursor: col-resize;
    user-select: none;
  }
  /* A divider takes no room: its grip straddles the edge of the Grimoire (or the Effects). */
  .divider {
    position: relative;
    z-index: 6;
  }
  .divider::before {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: -5px;
    width: 10px;
    cursor: col-resize;
    touch-action: none;
  }
  .divider:hover::before,
  main.dragging .divider::before {
    background: linear-gradient(90deg, transparent 4px, var(--accent) 4px, var(--accent) 6px, transparent 6px);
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
