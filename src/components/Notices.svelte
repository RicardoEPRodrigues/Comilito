<script lang="ts">
  // Error and info messages in the corner. They disappear after a few seconds (see notify()).
  import { ExternalLink } from "@lucide/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { dismissNotice, ui } from "../lib/store.svelte";
</script>

<!-- On the left during the guided tour, whose card is often in the right corner. -->
<div class="notices" class:left={ui.tour}>
  {#each ui.notices as n (n.id)}
    <div class="notice">
      <span>{n.message}</span>
      {#if n.link}
        {@const link = n.link}
        <button class="primary small" onclick={() => openUrl(link.url)}><ExternalLink size={13} />{link.label}</button>
      {/if}
      {#if n.action}
        {@const action = n.action}
        <button class="primary small" onclick={action.run}>{action.label}</button>
      {/if}
      <button class="icon" onclick={() => dismissNotice(n.id)}>✕</button>
    </div>
  {/each}
</div>

<style>
  .notices {
    position: fixed;
    right: 1rem;
    bottom: 5rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    z-index: 200;
    max-width: 28rem;
  }
  .notices.left {
    right: auto;
    left: 1rem;
  }
  .notice {
    display: flex;
    align-items: start;
    gap: 0.5rem;
    background: var(--panel);
    border: 1px solid var(--border);
    border-left: 4px solid var(--warn);
    border-radius: 6px;
    padding: 0.5rem 0.6rem;
    box-shadow: var(--shadow);
    user-select: text;
  }
  span {
    flex: 1;
    align-self: center;
  }
  .small {
    padding: 0.2rem 0.6rem;
    font-size: 0.75rem;
    white-space: nowrap;
  }
</style>
