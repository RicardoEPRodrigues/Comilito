<script lang="ts">
  // Bottom bar: play/pause and stop, previous and next music track, the project's master volume, and the category volumes
  // of the top-most enabled scene (decision 0028). While a sound is previewed, a chip names it
  // and stops it, wherever it was started from. In a narrower window (1100 px or less) the
  // keyboard hint goes and the sliders share what room there is (design J2); narrower still,
  // the window shows the mini player instead (decision 0049).
  import { Film, Headphones, Pause, Play, Square } from "@lucide/svelte";
  import { isImage, videoById, videoEnabled } from "../lib/video";
  import { formatDuration } from "../lib/store.svelte";
  import { api } from "../lib/api";
  import { run, sceneById, soundById, ui } from "../lib/store.svelte";
  import { CATEGORIES } from "../lib/types";
  import MusicSkip from "./MusicSkip.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  const project = $derived(ui.snapshot!.project!);
  const mix = $derived(ui.snapshot!.mix);
  const transport = $derived(ui.snapshot!.playback.transport);
  const topScene = $derived(mix.volumesScene ? sceneById(mix.volumesScene) : undefined);
  const previewing = $derived(ui.snapshot!.playback.preview ? soundById(ui.snapshot!.playback.preview) : undefined);

  // The video window's report (about once a second): the video, or the video effect, showing.
  const status = $derived(ui.videoStatus);
  const nowVideo = $derived(status?.effect ? videoById(status.effect) : status?.videoId ? videoById(status.videoId) : undefined);
  const nowMeta = $derived.by(() => {
    if (!status) return "";
    if (status.effect) return "Video effect";
    const scene = status.sceneId ? ui.snapshot?.project?.scenes.find((s) => s.id === status.sceneId)?.name : null;
    const image = nowVideo && isImage(nowVideo);
    const parts = [image ? "Image" : "Video", scene, image ? null : formatDuration(status.positionMs)];
    if (status.switchInMs !== null) parts.push(`switches in ${formatDuration(status.switchInMs)}`);
    return parts.filter(Boolean).join(" · ");
  });
</script>

<footer data-tour="mixer">
  <button class="play" onclick={() => run(api.togglePlay())} title="Play / pause (Space)" aria-label="Play or pause">
    {#if transport === "playing"}<Pause size={20} />{:else}<Play size={20} />{/if}
  </button>
  <button class="stop" onclick={() => run(api.stopAll())} title="Stop all (Esc)" aria-label="Stop all"><Square size={13} /></button>
  <div class="skips"><MusicSkip size={16} /></div>
  <span class="divider"></span>
  <!-- An empty line where the scene sliders have their owner's name, so all four line up. -->
  <div class="master">
    <span class="owner caps" aria-hidden="true">&nbsp;</span>
    <VolumeSlider label="Master" value={project.masterVolume} onchange={(v) => run(api.setMasterVolume(v))} />
  </div>
  <span class="divider"></span>
  <div
    class="scene-levels"
    title={topScene
      ? `Volumes of ${topScene.name}, the top scene of the tapestry${topScene.volumes ? "" : " (project volumes until changed)"}`
      : "Project volumes, used by scenes that have none of their own"}
  >
    <span class="owner caps">{topScene ? topScene.name : "Project volumes"}</span>
    <div class="sliders">
      {#each CATEGORIES as c (c.id)}
        <VolumeSlider
          label={c.label}
          value={mix.volumes[c.id]}
          glideMs={ui.snapshot!.levelsFadeMs}
          onchange={(v) => run(api.setCategoryVolume(c.id, v))}
        />
      {/each}
    </div>
  </div>
  <span class="spacer"></span>
  {#if videoEnabled() && ui.snapshot!.videoWindowOpen && nowVideo}
    <!-- What the video window shows (decision 0035); clicking brings the window forward. -->
    <button class="now-video" onclick={() => run(api.showVideoWindow())} title="Bring the video window forward">
      <Film size={14} />
      <span class="text">
        <span class="name">{nowVideo.name}</span>
        <span class="meta">{nowMeta}</span>
      </span>
    </button>
  {/if}
  {#if previewing}
    <button class="preview" onclick={() => run(api.stopPreview())} title="Stop the preview">
      <Headphones size={14} /><span class="name">{previewing.name}</span><Square size={11} />
    </button>
  {/if}
  <span class="hint">
    {transport === "stopped" ? "Stopped" : transport === "paused" ? "Paused" : "Playing"} · Space pause · Esc stop
  </span>
</footer>

<style>
  /* The chips give up width before the sliders do: they shrink and cut their text with "…". */
  .now-video {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    flex: 0 1 auto;
    min-width: 5rem;
    max-width: 18rem;
    padding: 0.3rem 0.6rem;
    color: inherit;
    border-color: color-mix(in srgb, currentColor 25%, transparent);
    text-transform: none;
    letter-spacing: 0;
  }
  .now-video :global(svg),
  .preview :global(svg) {
    flex: none;
  }
  .now-video .text {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-width: 0;
    overflow: hidden;
  }
  .now-video .name,
  .now-video .meta {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .now-video .name {
    font-size: 0.78rem;
    font-weight: 600;
  }
  .now-video .meta {
    font-size: 0.68rem;
    opacity: 0.7;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 1.6rem;
    padding: 0 1.4rem;
    height: 4.6rem;
    flex: none;
    background: var(--mixer-bg);
    color: var(--mixer-text);
  }
  .play {
    flex: none;
    width: 2.9rem;
    height: 2.9rem;
    border-radius: 50%;
    justify-content: center;
    padding: 0;
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .play:hover {
    background: color-mix(in srgb, var(--accent) 85%, black) !important;
  }
  .stop {
    flex: none;
    width: 2.2rem;
    height: 2.2rem;
    border-radius: 50%;
    justify-content: center;
    padding: 0;
    border-color: var(--mixer-text);
    color: var(--mixer-text);
  }
  /* Closer together than the bar's other parts: they're one control. */
  .skips {
    display: flex;
    gap: 0.2rem;
    margin-left: -0.9rem;
  }
  .divider {
    flex: none;
    width: 1px;
    height: 2.2rem;
    background: color-mix(in srgb, var(--mixer-text) 25%, transparent);
  }
  .master {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    flex: none;
  }
  .scene-levels {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    min-width: 0;
  }
  .owner {
    font-size: 0.6rem;
    opacity: 0.55;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 30rem;
  }
  .sliders {
    display: flex;
    gap: 1.6rem;
  }
  .spacer {
    flex: 1;
  }
  .preview {
    gap: 0.45rem;
    flex: 0 1 auto;
    min-width: 5rem;
    max-width: 16rem;
    border-color: var(--mixer-text);
    color: var(--mixer-text);
    text-transform: none;
    letter-spacing: 0;
    font-size: 0.8rem;
    padding: 0.35rem 0.6rem;
  }
  .preview .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media (max-width: 1100px) {
    footer {
      gap: 1rem;
    }
    .hint {
      display: none;
    }
    .spacer {
      flex: 0;
    }
    .scene-levels {
      flex: 1 1 auto;
    }
    .sliders {
      gap: 1rem;
    }
    /* VolumeSlider's label: a fixed 9.5rem in a wide window. */
    footer :global(label) {
      width: 7.5rem;
      min-width: 4.5rem;
      flex: 0 1 auto;
    }
    .sliders :global(label) {
      flex: 1 1 0;
      width: auto;
    }
    .now-video,
    .preview {
      max-width: 11rem;
    }
  }
  .hint {
    flex: 0 1 auto;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 0.65rem;
    font-weight: 600;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    opacity: 0.55;
  }
</style>
