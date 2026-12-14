<script lang="ts">
  // One video in the Library workspace (decision 0035, design screen 6): a muted preview, name,
  // folder, tags, a video effect's sound (decision 0086), format, where it's used, its file and
  // source. Unlike the sound editor there
  // is no draft: each change is saved straight away, since there are no levels to try out.
  // An image (decision 0074) gets the same page without the player bar and trimming, and with
  // its own settings: slow pan and zoom, and how long it shows as a video effect.
  import { CircleCheck, Copy, ExternalLink, FileVideo, FolderOpen, FolderSearch, Play, RefreshCw, Scissors, Scroll, Star, Trash2, TriangleAlert, X } from "@lucide/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api } from "../lib/api";
  import { askText, formatBytes, formatDuration, run, ui } from "../lib/store.svelte";
  import type { OthersWhileSound, Video, VideoKind } from "../lib/types";
  import {
    DEFAULT_IMAGE_EFFECT_SECONDS,
    describeVideo,
    duplicateVideo,
    folderOfVideo,
    isImage,
    kindOf,
    moveVideos,
    relinkVideo,
    removeVideo,
    scenesUsingVideo,
    shelfOfKind,
    videoById,
  } from "../lib/video";
  import { mediaUrl, videoSource } from "../lib/videoSource";
  import { hotkeyUsers } from "../lib/hotkeys";
  import KeyInput from "./KeyInput.svelte";
  import TimeInput from "./TimeInput.svelte";
  import VideoPlayerBar from "./VideoPlayerBar.svelte";

  let { id }: { id: string } = $props();

  const video = $derived(videoById(id));
  const image = $derived(!!video && isImage(video));
  const missing = $derived(ui.snapshot!.missing.includes(id));
  const folders = $derived(video && kindOf(video) === "effect" ? ui.snapshot!.videoFolders.effect : ui.snapshot!.videoFolders.ambience);
  const usedIn = $derived(scenesUsingVideo(id));
  const conversion = $derived(ui.conversions.find((c) => c.id === id));
  const busy = $derived(!!conversion && (conversion.status === "running" || conversion.status === "queued"));

  // ---- Trimming: keep only a part, re-encoded in the background so the cut is exact ----
  let playerEl = $state<HTMLVideoElement>();
  let playerBar = $state<VideoPlayerBar>();
  let trimming = $state(false);
  let trimStart = $state(0);
  let trimEnd = $state(0);
  let trimAsCopy = $state(true);
  let trimError = $state("");
  /** Playing the selection from the panel: stop at its end. */
  let previewingTrim = false;
  /** The length the <video> reports once it has loaded (NaN before), for videos whose info
   *  isn't known yet. Kept in state: reading `playerEl.duration` directly isn't reactive. */
  let loadedLengthMs = $state(0);
  const lengthMs = $derived(video?.info?.durationMs ?? loadedLengthMs);
  const here = () => Math.round((playerEl?.currentTime ?? 0) * 1000);

  // The preview's sound: only for a video effect that plays its sound (decision 0086).
  $effect(() => {
    if (!playerEl || !video) return;
    const on = kindOf(video) === "effect" && !!video.sound;
    playerEl.muted = !on;
    playerEl.volume = on ? Math.min(1, Math.max(0, ui.snapshot?.project?.masterVolume ?? 1)) : 0;
  });

  function openTrim() {
    trimStart = 0;
    trimEnd = Math.round(lengthMs);
    trimError = "";
    trimming = true;
  }

  function previewTrim() {
    if (!playerEl) return;
    playerEl.currentTime = trimStart / 1000;
    previewingTrim = true;
    playerEl.play().catch(() => {});
  }

  function stopAtTrimEnd() {
    if (previewingTrim && playerEl && playerEl.currentTime * 1000 >= trimEnd) {
      playerEl.pause();
      previewingTrim = false;
    }
  }

  async function trim() {
    trimError = "";
    try {
      await api.trimVideo(id, trimStart, trimEnd, trimAsCopy);
      trimming = false;
    } catch (e) {
      trimError = String(e) === "TOOLS_MISSING" ? "Trimming needs ffmpeg: install the download tools in Preferences › Projects & storage." : String(e);
    }
  }
  let newTag = $state("");

  function save(change: Partial<Video>) {
    if (video) run(api.updateVideos([{ ...$state.snapshot(video), ...change }]));
  }

  function rename(e: Event) {
    const value = (e.currentTarget as HTMLInputElement).value.trim();
    if (video && value && value !== video.name) save({ name: value });
  }

  function addTag() {
    const t = newTag.trim().replace(/^#/, "").toLowerCase();
    newTag = "";
    if (video && t && !(video.tags ?? []).includes(t)) save({ tags: [...(video.tags ?? []), t] });
  }

  async function changeFolder(value: string) {
    if (!video) return;
    if (value === "__new__") {
      const name = await askText("New folder", "Name");
      if (!name) return;
      await run(api.createFolder(shelfOfKind(kindOf(video)), name));
      value = name;
    }
    await moveVideos([id], kindOf(video), value);
  }

  /** Ambience video ↔ video effect: the file moves to the other kind's folder (top level). */
  async function changeKind(kind: VideoKind) {
    if (video && kind !== kindOf(video)) await moveVideos([id], kind, "");
  }
</script>

{#if video}
  <div class="page">
    <div class="head">
      <input class="name display" value={video.name} onchange={rename} onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()} aria-label="Video name" />
      <button class="icon" title={video.favourite ? "Remove from favourites" : "Add to favourites"} onclick={() => save({ favourite: !video.favourite })}>
        <Star size={18} class={video.favourite ? "fav on" : "fav"} fill={video.favourite ? "currentColor" : "none"} />
      </button>
      <button class="icon" title="Duplicate: a copy of the file with the same settings, in no scene" disabled={missing || busy} onclick={() => duplicateVideo(id)}><Copy size={17} /></button>
      <button class="icon danger" title="Remove from the project…" onclick={() => removeVideo(id)}><Trash2 size={17} /></button>
    </div>

    <div class="player">
      {#if !missing && image}
        <img
          src={mediaUrl(video)}
          alt={video.name}
          class:pan-zoom={video.panZoom ?? true}
          style:aspect-ratio={video.info?.width && video.info.height ? `${video.info.width} / ${video.info.height}` : undefined}
        />
      {:else if !missing}
        <!-- Muted, unless it's a video effect that plays its sound (decision 0086): then heard
             at the master volume, as the video window would at full Ambience volume. -->
        <!-- svelte-ignore a11y_media_has_caption -->
        <!-- Sized by its own proportions (known from the file before it loads), within the
             page's width and 42% of the window's height. No `controls`: the bar below is ours
             (VideoPlayerBar.svelte says why). A click on the picture plays or pauses. -->
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
        <video
          bind:this={playerEl}
          use:videoSource={{ video }}
          ontimeupdate={stopAtTrimEnd}
          onpause={() => (previewingTrim = false)}
          onclick={() => playerBar?.toggle()}
          ondurationchange={(e) => {
            const d = e.currentTarget.duration;
            loadedLengthMs = Number.isFinite(d) ? d * 1000 : 0;
          }}
          muted
          style:aspect-ratio={video.info ? `${video.info.width} / ${video.info.height}` : "16 / 9"}
        ></video>
      {:else}
        <div class="no-preview muted">
          <TriangleAlert size={20} />
          {missing ? "The file is missing." : "No preview."}
        </div>
      {/if}
    </div>

    {#if !missing && !image}
      <VideoPlayerBar bind:this={playerBar} player={playerEl} {lengthMs} kept={trimming ? { start: trimStart, end: trimEnd } : null} />
      <div class="trim-bar">
        {#if trimming}
          <div class="trim">
            <div class="trim-times">
              <span class="caps">Keep from</span>
              <TimeInput label="Start" value={trimStart} onchange={(ms) => (trimStart = ms)} />
              <button class="small" title="Take the preview's position" onclick={() => (trimStart = here())}>Set to the preview's position</button>
              <span class="caps">to</span>
              <TimeInput label="End" value={trimEnd} onchange={(ms) => (trimEnd = ms)} />
              <button class="small" title="Take the preview's position" onclick={() => (trimEnd = here())}>Set to the preview's position</button>
            </div>
            <div class="trim-times">
              <span class="muted">Keeps {formatDuration(Math.max(0, trimEnd - trimStart))}</span>
              <button class="small" onclick={previewTrim} disabled={trimEnd <= trimStart}><Play size={12} />Preview the part</button>
              <span class="grow"></span>
              <label class="radio"><input type="radio" checked={trimAsCopy} onchange={() => (trimAsCopy = true)} />Save as a copy</label>
              <label class="radio"><input type="radio" checked={!trimAsCopy} onchange={() => (trimAsCopy = false)} />Replace the original (it goes to the trash)</label>
            </div>
            {#if trimError}<p class="error">{trimError}</p>{/if}
            <div class="trim-times">
              <span class="muted small grow">Re-encoded in the background (as WebM), so the cut is exact; a short part is quick.</span>
              <button class="ghost" onclick={() => (trimming = false)}>Cancel</button>
              <button class="primary" onclick={trim} disabled={trimEnd <= trimStart + 100}><Scissors size={13} />Trim</button>
            </div>
          </div>
        {:else if busy && conversion}
          <span class="muted">{conversion.trimming ? "Trimming" : "Converting"} · {Math.round(conversion.progress * 100)}%</span>
          <button class="ghost small" onclick={() => run(api.cancelConversion(id))}>Cancel</button>
        {:else}
          <button onclick={openTrim} disabled={!lengthMs}><Scissors size={13} />Trim…</button>
        {/if}
      </div>
    {/if}
    <section>
      <div class="grid">
        <label class="field">
          <span class="caps">Type</span>
          <select value={kindOf(video)} onchange={(e) => changeKind(e.currentTarget.value as VideoKind)} disabled={missing}>
            <option value="ambience">Ambience video</option>
            <option value="effect">Video effect</option>
          </select>
        </label>
        <label class="field">
          <span class="caps">Folder</span>
          <select value={folderOfVideo(video)} onchange={(e) => changeFolder(e.currentTarget.value)} disabled={missing}>
            <option value="">({kindOf(video) === "effect" ? "Video effects" : "Ambience videos"} folder)</option>
            {#each folders as f (f)}<option value={f}>{f}</option>{/each}
            <option value="__new__">+ New folder…</option>
          </select>
        </label>
        <div class="field">
          <span class="caps">Tags</span>
          <div class="tags">
            {#each video.tags ?? [] as t (t)}
              <span class="chip">#{t}<button class="icon x" title="Remove" onclick={() => save({ tags: (video.tags ?? []).filter((x) => x !== t) })}><X size={11} /></button></span>
            {/each}
            <input
              class="tag-input"
              bind:value={newTag}
              placeholder="+ tag"
              onkeydown={(e) => (e.key === "Enter" || e.key === ",") && (e.preventDefault(), addTag())}
              onblur={addTag}
            />
          </div>
        </div>
      </div>
      {#if kindOf(video) === "effect"}
        {@const taken = hotkeyUsers(video.hotkey, id)}
        <div class="hotkey-row">
          <span class="caps">Hotkey</span>
          <KeyInput value={video.hotkey ?? ""} onchange={(k) => save({ hotkey: k || undefined })} />
          {#if taken.length}<span class="warn small">Also used by {taken.join(", ")}</span>{/if}
          <span class="muted small">Plays it while it's on the video effects pad, like clicking its button.</span>
        </div>
      {/if}
      {#if image}
        <label class="switch loop">
          <input type="checkbox" checked={video.panZoom ?? true} onchange={(e) => save({ panZoom: e.currentTarget.checked ? undefined : false })} />
          <span>Slow pan and zoom, so the picture doesn't look frozen</span>
        </label>
        {#if kindOf(video) === "effect"}
          <label class="field effect-time">
            <span class="caps">Shows for</span>
            <span class="seconds">
              <input
                type="number"
                min="0.5"
                step="0.5"
                value={video.effectSeconds ?? DEFAULT_IMAGE_EFFECT_SECONDS}
                onchange={(e) => {
                  const s = e.currentTarget.valueAsNumber;
                  if (Number.isFinite(s) && s > 0) save({ effectSeconds: s === DEFAULT_IMAGE_EFFECT_SECONDS ? undefined : s });
                }}
              />
              seconds, when played from the effects pad
            </span>
          </label>
        {/if}
      {:else if kindOf(video) === "ambience"}
        <!-- Most videos aren't made to loop, so jumping from the end to the start would show
             as a cut; the video window crossfades those (VideoWindow.svelte). -->
        <label class="switch loop">
          <input type="checkbox" checked={video.seamlessLoop ?? false} onchange={(e) => save({ seamlessLoop: e.currentTarget.checked || undefined })} />
          <span>Loops seamlessly (its end runs straight into its start). Off: it crossfades back to the start.</span>
        </label>
      {/if}
    </section>

    {#if kindOf(video) === "effect" && !image}
      <!-- A video effect's own sound (decision 0086): played by the video window at the scene's
           Ambience volume, and it can duck the music or silence everything else meanwhile. -->
      <section>
        <div class="section-head"><span class="caps">Sound</span></div>
        <label class="switch">
          <input type="checkbox" checked={video.sound ?? false} onchange={(e) => save({ sound: e.currentTarget.checked || undefined })} />
          <span>Play its sound, at the Ambience volume of its scene</span>
        </label>
        {#if video.sound}
          {#if video.info?.hasAudio === false}
            <span class="warn small"><TriangleAlert size={13} />This file has no sound track (a conversion or trim without sound removes it). Add or download it again with sound.</span>
          {:else if video.info && video.info.hasAudio === undefined}
            <span class="muted small">Checking for a sound track…</span>
          {:else if video.info?.audioCodec && !["opus", "vorbis"].includes(video.info.audioCodec)}
            <span class="muted small">Its sound is {video.info.audioCodec.toUpperCase()}, which may not play on every computer. Converting to WebM keeps it, as Opus.</span>
          {/if}
          <div class="while-sound">
            <label class="field">
              <span class="caps">While it plays</span>
              <select
                value={video.whileSound ?? "duckMusic"}
                onchange={(e) => save({ whileSound: e.currentTarget.value === "duckMusic" ? undefined : (e.currentTarget.value as OthersWhileSound) })}
              >
                <option value="nothing">Everything else keeps playing</option>
                <option value="duckMusic">Duck the music</option>
                <option value="muteAll">Silence all other sound</option>
              </select>
            </label>
            {#if (video.whileSound ?? "duckMusic") === "duckMusic"}
              {@const level = video.soundDuckLevel ?? ui.snapshot!.project!.defaults.duckLevel}
              <label class="field grow">
                <span class="caps">Music at {Math.round(level * 100)}%</span>
                <input
                  type="range"
                  min="0"
                  max="1"
                  step="0.05"
                  value={level}
                  onchange={(e) => save({ soundDuckLevel: e.currentTarget.valueAsNumber })}
                />
              </label>
            {/if}
          </div>
        {/if}
      </section>
    {/if}

    <section>
      <div class="section-head"><span class="caps">Format</span></div>
      <div class="line">
        {#if video.info}
          {#if video.info.playsEverywhere}
            <span class="ok"><CircleCheck size={15} />{describeVideo(video, formatDuration)} · {formatBytes(video.file.size)} · {image ? "shows" : "plays"} here</span>
          {:else}
            <span class="warn"><TriangleAlert size={15} />{describeVideo(video, formatDuration)} · {formatBytes(video.file.size)} · may not play on every computer</span>
            {#if busy && conversion}
              <span class="muted">{conversion.trimming ? "trimming" : "converting"} · {Math.round(conversion.progress * 100)}%</span>
            {:else}
              <button onclick={() => (ui.convertOffer = { ids: [id], origin: "library" })}><RefreshCw size={13} />Convert…</button>
            {/if}
          {/if}
        {:else}
          <span class="muted">{missing ? "Can't be looked at while the file is missing." : `${formatBytes(video.file.size)} · not looked at yet; it happens in the background.`}</span>
        {/if}
      </div>
    </section>

    <section>
      <div class="section-head"><span class="caps">Used in</span></div>
      <div class="line wrap">
        {#each usedIn as s (s.id)}
          <span class="chip"><Scroll size={12} />{s.name}{s.videoEffects?.includes(id) && !s.video?.videos.includes(id) ? " (video effect)" : ""}</span>
        {:else}
          <span class="muted">No scene shows it yet. Add it in a scene's Video section.</span>
        {/each}
      </div>
    </section>

    <section>
      <div class="section-head"><span class="caps">File</span></div>
      <div class="line">
        <FileVideo size={16} />
        <code class="grow">{video.file.path}</code>
        <button onclick={() => run(api.revealVideo(id))} disabled={missing}><FolderSearch size={13} />Show in folder</button>
        <button onclick={() => relinkVideo(id)}><FolderOpen size={13} />Replace file…</button>
      </div>
    </section>

    {#if video.source}
      {@const source = video.source}
      <section>
        <div class="section-head"><span class="caps">Source</span></div>
        <div class="line">
          <span class="grow"><strong>“{source.title ?? video.name}”</strong> <span class="muted">· {source.site ?? ""} · downloaded {new Date(source.downloadedAt).toLocaleDateString()}</span></span>
          <button onclick={() => openUrl(source.url)}><ExternalLink size={13} />Open page</button>
          <button
            onclick={() =>
              (ui.editing = {
                kind: "addUrl",
                prefill: { url: source.url, name: video.name, category: shelfOfKind(kindOf(video)), folder: folderOfVideo(video), range: source.range ?? null, replace: id },
              })}
          >
            <RefreshCw size={13} />Download again
          </button>
        </div>
      </section>
    {/if}
  </div>
{/if}

<style>
  /* The effect's hotkey (decision 0077). */
  .hotkey-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.4rem 0.8rem;
    margin-top: 0.8rem;
  }
  .hotkey-row .warn {
    color: var(--warn);
  }
  .trim-bar {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    flex: none;
  }
  .trim {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    padding: 0.8rem;
    background: var(--surface);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
  }
  .trim-times {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .trim .small {
    font-size: 0.62rem;
  }
  .trim .radio {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.8rem;
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
  .muted.small {
    font-size: 0.75rem;
  }
  .page {
    flex: 1;
    overflow: auto;
    padding: 1.3rem 2rem 2rem;
    display: flex;
    flex-direction: column;
    gap: 1.15rem;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  .name {
    flex: 1;
    min-width: 0;
    font-size: 2.3rem;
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
  .head :global(.fav) {
    color: var(--rule);
  }
  .head :global(.fav.on) {
    color: var(--accent);
  }
  /* The box follows the video: no fixed proportions of its own, so the picture is never
     stretched or cropped. */
  .player {
    background: #000;
    border-radius: var(--radius);
    overflow: hidden;
    display: flex;
    justify-content: center;
    /* Not "stretch": the video's height comes from its own proportions. */
    align-items: flex-start;
    min-height: 6rem;
    /* The page is a scrolling column: without this, a long page squeezes the player (and
       crops the video) instead of scrolling. */
    flex: none;
  }
  /* Width and height both auto, with only maximums: the browser keeps the video's own
     proportions (its file's, or `aspect-ratio` until it loads) while fitting both limits. */
  .player img {
    display: block;
    max-width: 100%;
    max-height: 42vh;
  }
  .effect-time {
    margin-top: 0.8rem;
  }
  .effect-time .seconds {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
  }
  .effect-time input {
    width: 5rem;
  }
  .player video {
    display: block;
    cursor: pointer;
    width: auto;
    height: auto;
    max-width: 100%;
    max-height: 42vh;
  }
  .no-preview {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: #bbb;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }
  .while-sound {
    display: flex;
    gap: 1rem;
    align-items: flex-end;
    flex-wrap: wrap;
  }
  .while-sound .grow {
    flex: 1;
    min-width: 10rem;
  }
  .loop {
    margin-top: 0.8rem;
    font-size: 0.85rem;
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr 1.4fr;
    gap: 0.8rem;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    align-items: center;
    min-height: 2.3rem;
  }
  .x {
    padding: 0.05rem;
  }
  .tag-input {
    width: 6rem;
    padding: 0.25rem 0.5rem;
    border-radius: 999px;
    border-style: dashed;
    font-size: 0.8rem;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 0.7rem;
  }
  .line.wrap {
    flex-wrap: wrap;
  }
  .ok,
  .warn {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
  }
  .ok {
    color: var(--ok);
  }
  .warn {
    color: var(--warn);
  }
  code {
    font-size: 0.8rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
</style>
