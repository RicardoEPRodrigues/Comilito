<script lang="ts">
  // Everything a scene holds and how it behaves, edited in place: an expanded tapestry entry
  // and the scene editor page both show this (decision 0075). Each change goes to Rust at once
  // (`update_scene`), so there's no draft and no Save.
  //
  //   ▸ ♪ MUSIC 8   ▶ Tavern fiddle · next: Drinking song        [shuffle]
  //   ▾ ≋ AMBIENCE 7
  //       Crowd murmur   ━━━━━━○──  70%  ✕
  //   ▸ ⛰ AMBIENCE VIDEO 4   ▶ Tavern interior · every 10 min
  //   ▸ ⚡ EFFECTS 19   Door creak, Bar fight, …
  //   TRANSITION 3 s  HOTKEY 3  FOLDER Barovia │ BELOW [mute] to 30%
  //
  // A section folds to one line that says what matters (sceneSections.svelte.ts remembers which
  // are open). Music and videos have no volume, so they're chips that wrap, not rows.
  import type { Snippet } from "svelte";
  import { AudioLines, ChevronDown, ChevronRight, ChevronsDown, DoorOpen, Film, Music, Pause, Pencil, Play, X, Zap } from "@lucide/svelte";
  import { openVideoInLibrary } from "../lib/actions";
  import { api } from "../lib/api";
  import { hotkeyUsers } from "../lib/hotkeys";
  import { fold } from "../lib/motion";
  import { isOpen, setOpen, type Section } from "../lib/sceneSections.svelte";
  import { formatDuration, openSoundInLibrary, percent, project, run, sceneById, soundById, ui } from "../lib/store.svelte";
  import { openMenu } from "./ContextMenu.svelte";
  import type { Scene, VideoKind } from "../lib/types";
  import { isImage, kindOf, videoById, videoEnabled } from "../lib/video";
  import { wheelStep } from "../lib/wheel";

  interface Props {
    sceneId: string;
    /** The tapestry entry showing it: its live (ducked) volumes and what it plays. */
    entryId?: string;
    /** On the editor page: empty sections are shown too, so it's clear where things go. */
    page?: boolean;
  }
  let { sceneId, entryId, page = false }: Props = $props();

  const scene = $derived(sceneById(sceneId));
  const p = $derived(project()!);
  const snapshot = $derived(ui.snapshot!);
  const entry = $derived(entryId ? p.stack.find((e) => e.id === entryId) : undefined);

  const tracks = $derived(scene?.music?.tracks ?? []);
  const videos = $derived(videoEnabled() ? (scene?.video?.videos ?? []) : []);
  const videoEffects = $derived(videoEnabled() ? (scene?.videoEffects ?? []) : []);
  const effectCount = $derived((scene?.effects.length ?? 0) + videoEffects.length);
  const counts = $derived<Record<Section, number>>({
    music: tracks.length,
    ambience: scene?.ambience.length ?? 0,
    video: videos.length,
    effects: effectCount,
  });
  const empty = $derived(Object.values(counts).every((c) => c === 0));
  /** Sections shown: all of them on the page; in the tapestry, only those with something in. */
  const shows = (section: Section) => page || counts[section] > 0;

  /**
   * Changes a copy of the scene and sends it whole, as the editor's Save used to. `$state.snapshot`
   * gives a plain object (not Svelte's reactive proxy) that `structuredClone` can deep-copy.
   */
  function edit(change: (s: Scene) => void) {
    const current = sceneById(sceneId);
    if (!current) return;
    const copy = structuredClone($state.snapshot(current)) as Scene;
    change(copy);
    run(api.updateScene(copy));
  }
  /** An override equal to the default is no override: the scene goes back to following it. */
  function orInherit<T>(value: T, inherited: T): T | undefined {
    return value === inherited ? undefined : value;
  }
  function remove(itemId: string) {
    run(api.removeSoundFromScene(sceneId, itemId));
  }

  // ---- Opening an item in the Library ----
  // Double-click a sound or video of the scene, or right-click it, to edit it in the Library.
  function openInLibrary(itemId: string, isVideo: boolean) {
    if (isVideo) {
      if (videoById(itemId)) openVideoInLibrary(itemId);
    } else if (soundById(itemId)) {
      openSoundInLibrary(itemId);
    }
  }
  function itemMenu(e: MouseEvent, itemId: string, isVideo: boolean, name: string) {
    openMenu(
      e,
      [
        { label: "Edit in the Library", icon: Pencil, action: () => openInLibrary(itemId, isVideo) },
        "separator",
        { label: "Remove from this scene", icon: X, danger: true, action: () => remove(itemId) },
      ],
      name,
    );
  }

  // ---- Sections opening and closing ----
  // A section opens by itself when something lands in it (dropped, or double-clicked in the
  // Library), so you see it arrive. `seen` is a plain variable, not $state: it only remembers
  // the counts between runs of the effect and shouldn't make anything re-render.
  let seen: Record<Section, number> | null = null;
  $effect(() => {
    const now = counts;
    if (seen) {
      for (const section of Object.keys(now) as Section[]) {
        if (now[section] > seen[section]) setOpen(sceneId, section, true);
      }
    }
    seen = now;
  });
  const open = (section: Section) => isOpen(sceneId, section, counts[section]);
  const toggle = (section: Section) => setOpen(sceneId, section, !open(section));

  // ---- What's playing ----
  /** Whether the music or video slot is this scene's: its entry's, or (on the page) any entry of it. */
  function owns(slotEntry: string | null | undefined): boolean {
    if (!slotEntry) return false;
    if (entryId) return slotEntry === entryId;
    return p.stack.find((e) => e.id === slotEntry)?.scene === sceneId;
  }
  const playingTrack = $derived(owns(snapshot.mix.musicEntry) ? snapshot.playback.musicSound : null);
  const paused = $derived(snapshot.playback.transport !== "playing");
  const showingVideo = $derived(owns(snapshot.mix.video?.entryId) ? (ui.videoStatus?.videoId ?? null) : null);

  // ---- Music ----
  const musicShuffleDefault = $derived(p.defaults.categories.music.shuffle ?? false);
  const musicShuffle = $derived(scene?.music?.shuffle ?? musicShuffleDefault);
  const musicSummary = $derived.by(() => {
    if (!tracks.length) return { first: "", rest: "" };
    const at = playingTrack ? tracks.indexOf(playingTrack) : -1;
    const first = soundById(tracks[Math.max(at, 0)])?.name ?? "?";
    const rest: string[] = [];
    if (tracks.length > 1 && !musicShuffle) rest.push(`next: ${soundById(tracks[(Math.max(at, 0) + 1) % tracks.length])?.name ?? "?"}`);
    if (tracks.length > 1 && musicShuffle) rest.push("shuffle");
    return { first: at >= 0 ? first : `first: ${first}`, rest: rest.join(" · ") };
  });

  // ---- Videos (decision 0035) ----
  const videoDefaults = $derived(p.defaults.video ?? { shuffle: false, switchMinutes: 10, resume: true });
  const videoShuffle = $derived(scene?.video?.shuffle ?? videoDefaults.shuffle);
  const switchMinutes = $derived(scene?.video?.switchMinutes ?? videoDefaults.switchMinutes);
  const resume = $derived(scene?.video?.resume ?? videoDefaults.resume);
  const videoSummary = $derived.by(() => {
    if (!videos.length) return { first: "", rest: "" };
    const name = videoById(showingVideo ?? videos[0])?.name ?? "?";
    const rest: string[] = [];
    if (videos.length > 1) rest.push(switchMinutes > 0 ? `every ${switchMinutes} min` : "each to its end");
    if (videos.length > 1 && videoShuffle) rest.push("shuffle");
    return { first: showingVideo ? name : `first: ${name}`, rest: rest.join(" · ") };
  });
  /** A video in the slot of the other kind (an older project's videos all became ambience
   *  videos): kept, but marked, until its type is changed in the Library (decision 0039). */
  function wrongKind(videoId: string, slot: VideoKind) {
    const v = videoById(videoId);
    return !!v && kindOf(v) !== slot;
  }
  function videoLength(videoId: string) {
    const v = videoById(videoId);
    if (v && isImage(v)) return "image";
    const ms = v?.info?.durationMs;
    return ms ? formatDuration(ms) : "";
  }

  // ---- Effects ----
  const effectSummary = $derived.by(() => {
    const names = [...(scene?.effects ?? []).map((id) => soundById(id)?.name), ...videoEffects.map((id) => videoById(id)?.name)];
    const shown = names.slice(0, 4).map((n) => n ?? "?");
    return shown.join(", ") + (names.length > 4 ? ", …" : "");
  });

  // ---- Reordering chips by dragging ----
  // A drag inside one list, kept here rather than in `ui.drag`: nothing outside this list
  // should react to it (`ui.drag` is for sounds, scenes and entries travelling between panels).
  type List = "music" | "video" | "effects" | "videoEffects";
  let dragging = $state<{ list: List; from: number } | null>(null);
  let over = $state<{ list: List; at: number } | null>(null);
  function listOf(s: Scene, list: List): string[] | undefined {
    if (list === "music") return s.music?.tracks;
    if (list === "video") return s.video?.videos;
    if (list === "effects") return s.effects;
    return s.videoEffects;
  }
  function chipDragStart(e: DragEvent, list: List, index: number, itemId: string) {
    // Stop here: the tapestry entry around this would otherwise take it for its own drag.
    e.stopPropagation();
    dragging = { list, from: index };
    e.dataTransfer?.setData("text/plain", itemId);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }
  function chipDragOver(e: DragEvent, list: List, index: number) {
    if (dragging?.list !== list) return;
    e.preventDefault();
    e.stopPropagation();
    over = { list, at: index };
  }
  function chipDrop(e: DragEvent, list: List, index: number) {
    if (dragging?.list !== list) return;
    e.preventDefault();
    e.stopPropagation();
    const from = dragging.from;
    dragging = null;
    over = null;
    if (from === index) return;
    edit((s) => {
      const items = listOf(s, list);
      if (!items) return;
      const [moved] = items.splice(from, 1);
      items.splice(index, 0, moved);
    });
  }
  function chipDragEnd() {
    dragging = null;
    over = null;
  }

  // ---- Settings ----
  function captureHotkey(e: KeyboardEvent) {
    if (e.key === "Tab") return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Backspace" || e.key === "Delete") {
      edit((s) => (s.hotkey = undefined));
      return;
    }
    // Space, Esc and / are app keys; modifier keys alone aren't useful.
    if ([" ", "Escape", "/", "Shift", "Control", "Alt", "Meta", "Enter"].includes(e.key)) return;
    const key = e.key.length === 1 ? e.key.toUpperCase() : e.key;
    edit((s) => (s.hotkey = key));
  }
  /** Scenes, effects and Preferences shortcuts on the same key (decision 0077). */
  const hotkeyTakenBy = $derived(hotkeyUsers(scene?.hotkey, sceneId));
  /** A number field that falls back to the project default when emptied. */
  function numberOr(e: Event & { currentTarget: HTMLInputElement }): number | undefined {
    const v = e.currentTarget.valueAsNumber;
    return Number.isNaN(v) ? undefined : Math.max(0, v);
  }
</script>

{#snippet head(section: Section, label: string, Icon: typeof Music, summary: Snippet | null, options: Snippet | null)}
  <div class="head">
    <button class="fold-btn" onclick={() => toggle(section)} aria-expanded={open(section)}>
      {#if open(section)}<ChevronDown size={14} />{:else}<ChevronRight size={14} />{/if}
      <span class="kind"><Icon size={13} /></span>
      <span class="caps label">{label}</span>
      <span class="count">{counts[section] || ""}</span>
      {#if summary && !open(section)}<span class="summary">{@render summary()}</span>{/if}
    </button>
    {#if options}<span class="options">{@render options()}</span>{/if}
  </div>
{/snippet}

{#snippet chip(list: List, index: number, itemId: string, label: string, opts: { mark?: string; markIcon?: "play" | "pause" | "film"; live?: boolean; wrong?: boolean; title?: string })}
  <div
    class="chip-item"
    class:live={opts.live}
    class:wrong={opts.wrong}
    class:dragging={dragging?.list === list && dragging.from === index}
    class:drop-before={over?.list === list && over.at === index && dragging && dragging.from > index}
    class:drop-after={over?.list === list && over.at === index && dragging && dragging.from < index}
    role="listitem"
    draggable="true"
    title={opts.title ? `${opts.title} · double-click to edit in the Library` : "Double-click to edit in the Library"}
    ondblclick={() => openInLibrary(itemId, list === "video" || list === "videoEffects")}
    oncontextmenu={(e) => itemMenu(e, itemId, list === "video" || list === "videoEffects", label)}
    ondragstart={(e) => chipDragStart(e, list, index, itemId)}
    ondragover={(e) => chipDragOver(e, list, index)}
    ondrop={(e) => chipDrop(e, list, index)}
    ondragend={chipDragEnd}
  >
    {#if opts.markIcon === "play"}<Play size={10} />{:else if opts.markIcon === "pause"}<Pause size={10} />{:else if opts.markIcon === "film"}<Film size={11} />{:else if opts.mark}<span class="num">{opts.mark}</span>{/if}
    <span class="chip-name">{label}</span>
    <button class="icon x" title="Remove from this scene" onclick={() => remove(itemId)}><X size={11} /></button>
  </div>
{/snippet}

{#if scene}
  <div class="scene-details" class:page>
    {#if empty && !page}
      <span class="muted hint">This scene has no sounds yet. Drag some here from the Library.</span>
    {/if}

    {#if shows("music")}
      <section>
        {#snippet musicSummaryView()}<b>{#if playingTrack}{#if paused}<Pause size={10} />{:else}<Play size={10} />{/if}{/if}{musicSummary.first}</b>{#if musicSummary.rest}<span> · {musicSummary.rest}</span>{/if}{/snippet}
        {#snippet musicOptions()}
          {#if tracks.length > 1}
            <label class="switch mini" title={`Shuffle the playlist (the project default is ${musicShuffleDefault ? "on" : "off"})`}>
              <input
                type="checkbox"
                checked={musicShuffle}
                onchange={(e) => {
                  const on = e.currentTarget.checked;
                  edit((s) => s.music && (s.music.shuffle = orInherit(on, musicShuffleDefault)));
                }}
              />Shuffle
            </label>
          {/if}
        {/snippet}
        {@render head("music", "Music", Music, tracks.length ? musicSummaryView : null, musicOptions)}
        {#if open("music")}
          <div class="body" transition:fold>
            {#if tracks.length}
              <div class="chips" role="list">
                {#each tracks as trackId, i (trackId)}
                  {@const live = trackId === playingTrack}
                  {@render chip("music", i, trackId, soundById(trackId)?.name ?? "?", {
                    mark: String(i + 1),
                    markIcon: live ? (paused ? "pause" : "play") : undefined,
                    live,
                    title: "Drag to reorder",
                  })}
                {/each}
              </div>
            {:else}
              <span class="muted hint">No music: the music below plays on. Drag tracks here, or double-click them in the Library.</span>
            {/if}
          </div>
        {/if}
      </section>
    {/if}

    {#if shows("ambience")}
      <section>
        {@render head("ambience", "Ambience", AudioLines, null, null)}
        {#if open("ambience")}
          <div class="body" transition:fold>
            {#each scene.ambience as layer, i (i)}
              {@const sound = soundById(layer.sound)}
              {@const base = layer.volume ?? sound?.volume ?? p.defaults.soundVolume}
              <!-- In the tapestry, what's heard after ducking; on the page, the scene's own volume. -->
              {@const effective = entry ? (entry.enabled ? (snapshot.mix.layerVolumes[entry.id]?.[i] ?? 0) : 0) : base}
              <div class="layer" role="listitem" oncontextmenu={(e) => itemMenu(e, layer.sound, false, sound?.name ?? "?")}>
                <span class="sname" role="presentation" title={`${sound?.name ?? "?"} · double-click to edit in the Library`} ondblclick={() => openInLibrary(layer.sound, false)}>{sound?.name ?? "?"}</span>
                <span class="bars" title={entry ? "Gold: volume in this scene · colour: what's heard after ducking" : "Volume in this scene"}>
                  <span class="base" style:width="{base * 100}%"></span>
                  <span class="eff" style:width="{effective * 100}%"></span>
                  <input
                    type="range"
                    min="0"
                    max="100"
                    value={Math.round(base * 100)}
                    use:wheelStep
                    oninput={(e) => run(api.setLayerVolume(sceneId, i, e.currentTarget.valueAsNumber / 100))}
                    aria-label="Volume in this scene"
                  />
                </span>
                <span class="vol">{entry && !entry.enabled ? "—" : percent(effective)}</span>
                {#if entry?.enabled && effective < base - 0.005}
                  <!-- The same icon as the entry's ducking, with the level it came down from on hover. -->
                  <span class="note" title={`Ducked from ${percent(base)} by a scene above`}><ChevronsDown size={14} /></span>
                {/if}
                <button class="icon x end" title="Remove from this scene" onclick={() => remove(layer.sound)}><X size={13} /></button>
              </div>
            {:else}
              <span class="muted hint">No ambience. Drag layers here, or double-click them in the Library.</span>
            {/each}
          </div>
        {/if}
      </section>
    {/if}

    {#if videoEnabled() && shows("video")}
      <section>
        {#snippet videoSummaryView()}<b>{#if showingVideo}<Play size={10} />{/if}{videoSummary.first}</b>{#if videoSummary.rest}<span> · {videoSummary.rest}</span>{/if}{/snippet}
        {#snippet videoOptions()}
          {#if videos.length > 1}
            <label class="switch mini" title={`Shuffle the videos (the project default is ${videoDefaults.shuffle ? "on" : "off"})`}>
              <input
                type="checkbox"
                checked={videoShuffle}
                onchange={(e) => {
                  const on = e.currentTarget.checked;
                  edit((s) => s.video && (s.video.shuffle = orInherit(on, videoDefaults.shuffle)));
                }}
              />Shuffle
            </label>
            <label class="setting" title="Minutes before switching to the next video; 0 plays each to its end">
              every
              <input
                class="num"
                type="number"
                min="0"
                max="240"
                step="1"
                value={switchMinutes}
                use:wheelStep
                onchange={(e) => {
                  const m = numberOr(e);
                  edit((s) => s.video && (s.video.switchMinutes = m === undefined ? undefined : orInherit(Math.round(m), videoDefaults.switchMinutes)));
                }}
              />min
            </label>
          {/if}
          {#if videos.length}
            <select
              class="tag"
              title="Coming back to a video"
              value={resume ? "resume" : "over"}
              onchange={(e) => {
                const r = e.currentTarget.value === "resume";
                edit((s) => s.video && (s.video.resume = orInherit(r, videoDefaults.resume)));
              }}
            >
              <option value="resume">Resume</option>
              <option value="over">Start over</option>
            </select>
          {/if}
        {/snippet}
        {@render head("video", "Ambience video", Film, videos.length ? videoSummaryView : null, videoOptions)}
        {#if open("video")}
          <div class="body" transition:fold>
            {#if videos.length}
              <div class="chips" role="list">
                {#each videos as videoId, i (videoId)}
                  {@const live = videoId === showingVideo}
                  {@const wrong = wrongKind(videoId, "ambience")}
                  {@render chip("video", i, videoId, videoById(videoId)?.name ?? "?", {
                    mark: String(i + 1),
                    markIcon: live ? "play" : undefined,
                    live,
                    wrong,
                    title: wrong
                      ? "Not an ambience video: change its type in the Library, or remove it here"
                      : `${videoLength(videoId)} · drag to reorder`,
                  })}
                {/each}
              </div>
            {:else}
              <span class="muted hint">No video: the video below keeps showing. Drag ambience videos here, or double-click them in the Library.</span>
            {/if}
          </div>
        {/if}
      </section>
    {/if}

    {#if shows("effects")}
      <section>
        {#snippet effectsSummaryView()}<span>{effectSummary}</span>{/snippet}
        {@render head("effects", "Effects", Zap, effectCount ? effectsSummaryView : null, null)}
        {#if open("effects")}
          <div class="body" transition:fold>
            {#if effectCount}
              <div class="chips" role="list">
                {#each scene.effects as effectId, i (effectId)}
                  {@render chip("effects", i, effectId, soundById(effectId)?.name ?? "?", { title: "On the effects pad · drag to reorder" })}
                {/each}
                {#each videoEffects as videoId, i (videoId)}
                  {@const wrong = wrongKind(videoId, "effect")}
                  {@render chip("videoEffects", i, videoId, videoById(videoId)?.name ?? "?", {
                    markIcon: "film",
                    wrong,
                    title: wrong ? "Not a video effect: change its type in the Library (it still plays meanwhile)" : "On the video effects pad · drag to reorder",
                  })}
                {/each}
              </div>
            {:else}
              <span class="muted hint">No effects. Drag effects{videoEnabled() ? " or video effects" : ""} here, or double-click them in the Library.</span>
            {/if}
          </div>
        {/if}
      </section>
    {/if}

    <div class="footer">
      <!-- Where the scene is heard (decisions 0087, 0088). -->
      <div class="row">
        <label class="setting" title="While this is the top scene, the room its sounds and the pad's effects play in. None: no room.">
          <span class="caps">Environment</span>
          <span class="room"><DoorOpen size={12} /></span>
          <select
            value={scene.environment ?? ""}
            onchange={(e) => {
              const env = e.currentTarget.value;
              edit((s) => (s.environment = env || undefined));
            }}
          >
            <option value="">none</option>
            {#each p.environments ?? [] as env (env.id)}<option value={env.id}>{env.name}</option>{/each}
          </select>
        </label>
        <span class="dot" aria-hidden="true">·</span>
        <label class="setting" title="The room the music and ambience of the scenes below it are heard through, after their own scene's room: church bells heard from a side room, say. Scenes higher up that set one add to it (a wall, then a door). Keep: adds nothing. Effects always play in the top scene's room.">
          scenes below heard
          <span class="room"><DoorOpen size={12} /></span>
          <select
            value={scene.outsideEnvironment ?? ""}
            onchange={(e) => {
              const env = e.currentTarget.value;
              edit((s) => (s.outsideEnvironment = env || undefined));
            }}
          >
            <option value="">keep</option>
            {#each p.environments ?? [] as env (env.id)}<option value={env.id}>{env.name}</option>{/each}
          </select>
        </label>
      </div>

      <!-- What it does to the scenes below. -->
      <div class="row">
        <span class="caps">Below</span>
        <!-- A scene with ambience always ducks the ambience below (decision 0076); one without
             can be asked to. -->
        {#if !scene.ambience.length}
          <label
            class="switch mini"
            class:covered={scene.mutesBelow}
            title={scene.mutesBelow ? "Covered by Mute" : "Duck the ambience below, though this scene has none of its own"}
          >
            <input
              type="checkbox"
              checked={(scene.ducksAll || scene.mutesBelow) ?? false}
              disabled={scene.mutesBelow}
              onchange={(e) => {
                const on = e.currentTarget.checked;
                edit((s) => (s.ducksAll = on || undefined));
              }}
            />Duck ambience
          </label>
        {/if}
        <label class="setting plain" class:covered={scene.mutesBelow} title={`The volume this scene leaves the ambience below at (the project default is ${percent(p.defaults.duckLevel)})`}>
          {scene.ambience.length ? "Ducks to" : "to"}
          <input
            class="num"
            type="number"
            min="0"
            max="100"
            step="5"
            disabled={scene.mutesBelow}
            class:inherited={scene.duckLevel === undefined}
            value={Math.round((scene.duckLevel ?? p.defaults.duckLevel) * 100)}
            onchange={(e) => {
              const v = numberOr(e);
              // Emptied: back to the default, shown again even if the scene already had it.
              if (v === undefined) e.currentTarget.value = String(Math.round(p.defaults.duckLevel * 100));
              edit((s) => (s.duckLevel = v === undefined ? undefined : orInherit(Math.min(100, v) / 100, p.defaults.duckLevel)));
            }}
          />%
        </label>
        <span class="dot" aria-hidden="true">·</span>
        <label class="switch mini" title="Mute everything below: the music and ambience of the scenes below go silent (their effects and video stay)">
          <input type="checkbox" checked={scene.mutesBelow ?? false} onchange={(e) => {
            const on = e.currentTarget.checked;
            edit((s) => (s.mutesBelow = on || undefined));
          }} />Mute
        </label>
        {#if !tracks.length}
          <span class="dot" aria-hidden="true">·</span>
          <label class="switch mini" class:covered={scene.mutesBelow} title={scene.mutesBelow ? "Covered by Mute" : "Silence the music of the scenes below (a tense silence)"}>
            <input
              type="checkbox"
              checked={(scene.blocksMusic || scene.mutesBelow) ?? false}
              disabled={scene.mutesBelow}
              onchange={(e) => {
                const on = e.currentTarget.checked;
                edit((s) => (s.blocksMusic = on || undefined));
              }}
            />Silence music
          </label>
        {/if}
        {#if videoEnabled() && !videos.length}
          <span class="dot" aria-hidden="true">·</span>
          <label class="switch mini" title="Hide the video of the scenes below (a black screen)">
            <input type="checkbox" checked={scene.hidesVideo ?? false} onchange={(e) => {
              const on = e.currentTarget.checked;
              edit((s) => (s.hidesVideo = on || undefined));
            }} />Hide video
          </label>
        {/if}
      </div>

      <!-- The scene itself. Its Grimoire folder is set in the Grimoire (decision 0080). -->
      <div class="row">
        <label class="setting" title={`Fade time when this scene is added, removed or turned on or off (the project default is ${p.defaults.transitionMs / 1000} s)`}>
          <span class="caps">Transition</span>
          <input
            class="num"
            type="number"
            min="0"
            max="60"
            step="0.1"
            class:inherited={scene.transitionMs === undefined}
            value={(scene.transitionMs ?? p.defaults.transitionMs) / 1000}
            onchange={(e) => {
              const sec = numberOr(e);
              if (sec === undefined) e.currentTarget.value = String(p.defaults.transitionMs / 1000);
              edit((s) => (s.transitionMs = sec === undefined ? undefined : orInherit(Math.round(sec * 1000), p.defaults.transitionMs)));
            }}
          />s
        </label>
        <span class="dot" aria-hidden="true">·</span>
        <label class="setting" title="Press a key: in the tapestry it turns the scene on or off, otherwise adds it on top. Backspace clears it.">
          <span class="caps">Hotkey</span>
          <input class="key" readonly value={scene.hotkey ?? ""} placeholder="none" onkeydown={captureHotkey} />
          {#if hotkeyTakenBy.length}<span class="warn" title={`Also used by ${hotkeyTakenBy.join(", ")}`}>also {hotkeyTakenBy.join(", ")}</span>{/if}
        </label>
      </div>
    </div>
  </div>
{/if}

<style>
  .scene-details {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    font-size: 0.85rem;
  }
  section {
    border-bottom: 1px solid var(--rule);
    padding: 0.3rem 0;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-height: 1.7rem;
  }
  .fold-btn {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.45rem;
    background: none;
    border: none;
    padding: 0.15rem 0;
    color: var(--text);
    text-transform: none;
    letter-spacing: 0;
    font-weight: normal;
    text-align: left;
    cursor: pointer;
  }
  .kind {
    display: inline-flex;
    color: var(--accent);
  }
  .label {
    color: var(--text);
  }
  .count {
    font-size: 0.7rem;
    font-weight: 600;
    color: var(--muted);
  }
  .summary {
    min-width: 0;
    margin-left: 0.4rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font-size: 0.8rem;
  }
  .summary b {
    color: var(--accent);
    font-weight: 600;
  }
  .summary :global(svg) {
    margin-right: 0.25rem;
  }
  .options {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    flex: none;
  }
  .body {
    padding: 0.35rem 0 0.4rem 1.4rem;
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }
  .hint {
    font-size: 0.78rem;
  }

  /* ---- Chips (music, videos, effects) ---- */
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }
  .chip-item {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.18rem 0.3rem 0.18rem 0.55rem;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--surface);
    font-size: 0.8rem;
    cursor: grab;
    max-width: 16rem;
  }
  .chip-item:hover {
    border-color: var(--text);
  }
  .chip-item .num {
    font-size: 0.62rem;
    font-weight: 700;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .chip-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chip-item.live {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }
  .chip-item.wrong {
    border-color: var(--warn);
    color: var(--warn);
  }
  .chip-item.dragging {
    opacity: 0.4;
  }
  .chip-item.drop-before {
    box-shadow: -3px 0 0 var(--accent);
  }
  .chip-item.drop-after {
    box-shadow: 3px 0 0 var(--accent);
  }
  /* The ✕ shows on hover, so a long playlist reads as a list of names. */
  .chip-item .x {
    padding: 0.05rem;
    opacity: 0;
    color: inherit;
  }
  .chip-item:hover .x,
  .chip-item .x:focus-visible {
    opacity: 1;
  }

  /* ---- Ambience layers ---- */
  .layer {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    color: var(--muted);
  }
  .sname {
    flex: 0 1 11rem;
    min-width: 4rem;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    font-size: 0.6rem;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    border: 1px solid var(--rule);
    border-radius: 999px;
    padding: 0.1rem 0.5rem;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    width: auto;
    max-width: 100%;
    /* No native arrow: it's drawn as a pill. */
    appearance: none;
    -webkit-appearance: none;
    text-align: center;
  }
  .tag:hover {
    border-color: var(--accent);
  }
  .bars {
    flex: 0 1 12rem;
    min-width: 4rem;
    position: relative;
    height: 6px;
    background: var(--track);
    border-radius: 3px;
  }
  .bars .base,
  .bars .eff {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    border-radius: 3px;
  }
  .bars .base {
    background: var(--gold);
  }
  .bars .eff {
    background: var(--accent);
  }
  .bars input {
    position: absolute;
    inset: -8px 0;
    width: 100%;
    opacity: 0;
    cursor: pointer;
  }
  .vol {
    flex: none;
    width: 2.6rem;
    color: var(--text);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .note {
    display: inline-flex;
    flex: none;
    color: var(--accent);
  }
  .x {
    padding: 0.15rem;
  }
  .end {
    margin-left: auto;
    flex: none;
  }

  /* ---- Footer: where it's heard, what it does below, then the scene's own settings ---- */
  .footer {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
    padding-top: 0.55rem;
    font-size: 0.8rem;
  }
  .footer .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem 0.6rem;
  }
  .footer .row > .caps {
    margin-right: 0.2rem;
  }
  .dot {
    color: var(--muted);
  }
  /* Words that read as part of the sentence, not a label. */
  .setting.plain {
    color: var(--text);
  }
  .room {
    display: inline-flex;
    color: var(--accent);
  }
  .setting select {
    width: auto;
    padding: 0.1rem 0.3rem;
    font-size: 0.8rem;
    font-weight: 600;
  }
  .setting {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--muted);
  }
  .setting .caps {
    margin-right: 0.1rem;
  }
  .setting input {
    width: auto;
    padding: 0.1rem 0.3rem;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--text);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius);
  }
  .setting input:hover,
  .setting input:focus {
    border-color: var(--rule);
    background: var(--bg);
  }
  /* The project default shows as a grey number rather than an empty field: an empty number
     field would make the arrows count from 0 again. */
  .setting input.inherited {
    color: var(--muted);
    font-weight: normal;
  }
  .setting input::placeholder {
    color: var(--muted);
    font-weight: normal;
  }
  /* Scoped to the inputs: a bare .num also matched the chips' number and pushed the name away. */
  .setting input.num {
    width: 3.2rem;
  }
  .setting input.key {
    width: 3.6rem;
    cursor: pointer;
  }
  .switch.mini {
    gap: 0.4rem;
    font-size: 0.8rem;
  }
  .switch.mini input {
    width: 1.7rem;
    height: 1rem;
  }
  .switch.mini input::after {
    width: 0.7rem;
    height: 0.7rem;
  }
  .switch.mini input:checked::after {
    transform: translateX(0.7rem);
  }
  /* Something "Mute" already covers. */
  .covered {
    opacity: 0.55;
  }
  .covered,
  .covered input {
    cursor: default;
  }
  .warn {
    color: var(--warn);
    font-size: 0.75rem;
  }

  /* The editor page has room: a little more air. */
  .page {
    font-size: 0.9rem;
    gap: 0.4rem;
  }
  .page section {
    padding: 0.55rem 0;
  }

  @container (max-width: 560px) {
    .body {
      padding-left: 0.4rem;
    }
  }
</style>
