<script lang="ts">
  // The filter button that sits next to a search field (decision 0081): it opens a menu of
  // filters and turns the accent colour while any of them is on, so a filtered list never
  // passes for a complete one. Used by the Grimoire, both Libraries and the mini player.
  import { ListFilter } from "@lucide/svelte";
  import { openMenu, type MenuItem } from "./ContextMenu.svelte";

  interface Props {
    /** A filter is on. */
    active: boolean;
    items: MenuItem[];
    /** The menu's heading. */
    heading?: string;
    size?: number;
  }
  let { active, items, heading = "Show", size = 16 }: Props = $props();
</script>

<button class="icon filter" class:on={active} title={active ? "Filter (on)" : "Filter"} onclick={(e) => openMenu(e, items, heading)}>
  <ListFilter {size} />
</button>

<style>
  .filter {
    flex: none;
    /* Inherits the text colour of where it sits (the sidebar's, or the page's). */
    border: 1px solid color-mix(in srgb, currentColor 35%, transparent);
    color: inherit;
    padding: 0.3rem;
  }
  .filter.on {
    background: var(--accent) !important;
    border-color: var(--accent);
    color: var(--accent-text);
  }
</style>
