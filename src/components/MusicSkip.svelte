<script lang="ts">
  // Previous and next track of the music playing now (decision 0085), beside play and stop in
  // the mixer bar and the mini player. "Previous" more than a few seconds into a track starts
  // it again, as music players do. Both are greyed out while no music plays; "next" also with a
  // single track.
  import { SkipBack, SkipForward } from "@lucide/svelte";
  import { playingPlaylist } from "../lib/actions";
  import { api } from "../lib/api";
  import { run } from "../lib/store.svelte";

  let { size = 15 }: { size?: number } = $props();
  const tracks = $derived(playingPlaylist().length);
</script>

<button class="icon skip" disabled={tracks === 0} title="Previous track (or the start of this one)" aria-label="Previous track" onclick={() => run(api.skipMusic(false))}>
  <SkipBack {size} />
</button>
<button class="icon skip" disabled={tracks < 2} title="Next track" aria-label="Next track" onclick={() => run(api.skipMusic(true))}>
  <SkipForward {size} />
</button>

<style>
  .skip {
    flex: none;
    padding: 0.25rem;
    border: none;
    color: inherit;
  }
  .skip:disabled {
    opacity: 0.35;
  }
</style>
