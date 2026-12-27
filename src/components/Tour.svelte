<script lang="ts">
  // The guided tour's card and highlight (decision 0096); the steps are in lib/tour.ts.
  //
  // The highlight is only a picture: it lets every click, drag and key through, so the user can
  // try things while the card explains them. It sits above the app but under menus and dialogs.
  import { Check, Circle } from "@lucide/svelte";
  import { onDestroy, onMount, untrack } from "svelte";
  import { api } from "../lib/api";
  import { rise } from "../lib/motion";
  import { run, showView, ui } from "../lib/store.svelte";
  import { endTour, tourSteps, type TourStep } from "../lib/tour";

  const steps = $derived(tourSteps());
  // Turning video off mid-tour makes the list shorter.
  const index = $derived(Math.min(ui.tour?.step ?? 0, steps.length - 1));
  const step = $derived(steps[index]);
  const last = $derived(index === steps.length - 1);

  /** Titles of the steps whose task was done. They stay ticked, though what was done may end (an
   *  effect finishes) or be undone. */
  let finished = $state<string[]>([]);
  const done = $derived(finished.includes(step.title));

  interface Box {
    left: number;
    top: number;
    width: number;
    height: number;
  }
  /** The highlighted area, or null when the step has none or it isn't on screen. */
  let box = $state<Box | null>(null);
  /** The button the step rings, if any. */
  let ring = $state<Box | null>(null);
  let windowWidth = $state(window.innerWidth);
  let windowHeight = $state(window.innerHeight);
  let cardWidth = $state(0);
  let cardHeight = $state(0);

  /** Finds the step's targets and frames them together. */
  function measure() {
    const r = step.ring && document.querySelector(`[data-tour="${step.ring}"]`)?.getBoundingClientRect();
    if (!r || !r.width) ring = null;
    else if (!ring || ring.left !== r.left || ring.top !== r.top || ring.width !== r.width || ring.height !== r.height) {
      ring = { left: r.left, top: r.top, width: r.width, height: r.height };
    }
    const rects = (step.target ?? [])
      .map((name) => document.querySelector(`[data-tour="${name}"]`)?.getBoundingClientRect())
      .filter((r) => r !== undefined && r.width > 0 && r.height > 0) as DOMRect[];
    if (!rects.length) {
      box = null;
      return;
    }
    const left = Math.min(...rects.map((r) => r.left));
    const top = Math.min(...rects.map((r) => r.top));
    const width = Math.max(...rects.map((r) => r.right)) - left;
    const height = Math.max(...rects.map((r) => r.bottom)) - top;
    // The same box again would restart the highlight's transition for nothing.
    if (box && box.left === left && box.top === top && box.width === width && box.height === height) return;
    box = { left, top, width, height };
  }

  /** The step whose part of the app is showing. Until then its task isn't checked: going back to
   *  "Open the Library" with the Library still open would count as done and jump forward again. */
  let shown: TourStep | null = null;

  function check() {
    if (shown !== step || !step.done?.()) return;
    if (step.advances) go(index + 1);
    else if (!done) finished.push(step.title);
  }

  // A new step: show its part of the app, then find it there.
  $effect(() => {
    const current = step;
    untrack(async () => {
      shown = null;
      await current.prepare?.();
      if (current !== step) return;
      shown = current;
      measure();
    });
  });

  // Every new state from Rust is checked, so a short effect isn't missed between two looks.
  $effect(() => {
    void ui.snapshot;
    untrack(check);
  });

  // The app moves under the highlight (the drawer slides, a column is dragged, the window is
  // resized), and no single event covers it all. Looking ten times a second is cheap.
  let timer: ReturnType<typeof setInterval>;
  onMount(() => {
    timer = setInterval(() => {
      measure();
      check();
    }, 100);
  });
  onDestroy(() => {
    clearInterval(timer);
    // Also when the project was closed during the tour.
    endTour();
  });

  // ---- Where the card goes ----
  const GAP = 14;
  /** Room left at the bottom beside a tall area, so the card doesn't cover the mixer bar. */
  const MIXER = 88;
  const clamp = (v: number, max: number) => Math.max(GAP, Math.min(v, max));
  /** Beside the highlight where there's room; else at the bottom of the window, over
   *  whatever is least in the way. */
  const place = $derived.by(() => {
    const maxLeft = windowWidth - cardWidth - GAP;
    const maxTop = windowHeight - cardHeight - GAP;
    if (!box) return { left: clamp((windowWidth - cardWidth) / 2, maxLeft), top: clamp((windowHeight - cardHeight) / 2, maxTop) };
    const right = box.left + box.width;
    const bottom = box.top + box.height;
    const beside = clamp(box.height > cardHeight ? windowHeight - MIXER - cardHeight : box.top, maxTop);
    const below = { left: clamp(box.left + (box.width - cardWidth) / 2, maxLeft), top: bottom + GAP };
    const fitsBelow = bottom + cardHeight + 2 * GAP <= windowHeight;
    // Beside something small (a header button), the card would cover its neighbours.
    if (box.height < 60 && fitsBelow) return below;
    if (right + cardWidth + 2 * GAP <= windowWidth) return { left: right + GAP, top: beside };
    if (box.left >= cardWidth + 2 * GAP) return { left: box.left - cardWidth - GAP, top: beside };
    if (fitsBelow) return below;
    if (box.top >= cardHeight + 2 * GAP) return { left: clamp(right - cardWidth, maxLeft), top: box.top - cardHeight - GAP };
    return { left: clamp(right - cardWidth - GAP, maxLeft), top: Math.max(GAP, maxTop) };
  });

  /** With the ringed button outside the highlight, a second opening in the dimming, so the button
   *  doesn't look disabled. The dimming is the highlight's shadow, so it's cut with a clip path:
   *  everything, minus ("evenodd") the button. Its coordinates start at the highlight's corner. */
  const opening = $derived.by(() => {
    if (!box || !ring) return undefined;
    const inside =
      ring.left >= box.left && ring.top >= box.top && ring.left + ring.width <= box.left + box.width && ring.top + ring.height <= box.top + box.height;
    if (inside) return undefined;
    // As far out as the ring is drawn.
    const pad = 3;
    const x = ring.left - box.left - pad;
    const y = ring.top - box.top - pad;
    const button = `M${x} ${y}h${ring.width + 2 * pad}v${ring.height + 2 * pad}h${-(ring.width + 2 * pad)}Z`;
    return `path(evenodd, "M-9999 -9999H9999V9999H-9999Z${button}")`;
  });

  function go(to: number) {
    ui.tour = { step: to };
  }

  async function closeProject() {
    endTour();
    await showView("tapestry");
    run(api.closeProject());
  }
</script>

<svelte:window bind:innerWidth={windowWidth} bind:innerHeight={windowHeight} />

{#if box && !ui.mini.on}
  <div
    class="highlight"
    aria-hidden="true"
    style:left="{box.left}px"
    style:top="{box.top}px"
    style:width="{box.width}px"
    style:height="{box.height}px"
    style:clip-path={opening}
  ></div>
{/if}

{#if ring && !ui.mini.on}
  <div
    class="ring"
    aria-hidden="true"
    style:left="{ring.left}px"
    style:top="{ring.top}px"
    style:width="{ring.width}px"
    style:height="{ring.height}px"
  ></div>
{/if}

<div
  class="card"
  role="dialog"
  aria-label="Guided tour"
  bind:offsetWidth={cardWidth}
  bind:offsetHeight={cardHeight}
  style:left="{place.left}px"
  style:top="{place.top}px"
  in:rise
>
  {#if ui.mini.on}
    <!-- The mini player has none of what the tour points at. -->
    <h3 class="display">The tour is waiting</h3>
    <p>It needs the full window. Leave the mini player, or make the window wider, to go on.</p>
    <div class="buttons"><button onclick={endTour}>End the tour</button></div>
  {:else}
    <span class="caps count">{index + 1} of {steps.length}</span>
    <div class="words" aria-live="polite">
      <h3 class="display">{step.title}</h3>
      <p>{step.text}</p>
      {#if step.task}
        <p class="task" class:done>
          {#if done}<Check size={16} aria-label="Done" />{:else}<Circle size={16} aria-label="To do" />{/if}
          <span>{step.task}</span>
        </p>
      {/if}
    </div>
    <div class="buttons">
      {#if last}
        <button class="ghost" onclick={() => go(index - 1)}>Back</button>
        <span class="grow"></span>
        <button onclick={closeProject}>Close project</button>
        <button class="primary" onclick={endTour}>Explore</button>
      {:else}
        <button class="ghost" onclick={endTour}>End the tour</button>
        <span class="grow"></span>
        {#if index > 0}<button onclick={() => go(index - 1)}>Back</button>{/if}
        <button class="primary" onclick={() => go(index + 1)}>Next</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .highlight {
    position: fixed;
    z-index: 40;
    pointer-events: none;
    border-radius: var(--radius);
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    /* The shadow is what dims everything around it. */
    box-shadow: 0 0 0 9999px rgb(0 0 0 / 0.38);
    transition:
      left 200ms ease,
      top 200ms ease,
      width 200ms ease,
      height 200ms ease;
  }
  .ring {
    position: fixed;
    z-index: 40;
    pointer-events: none;
    border-radius: var(--radius);
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  .card {
    position: fixed;
    z-index: 41;
    width: min(25rem, calc(100vw - 28px));
    max-height: calc(100vh - 28px);
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
    padding: 1.1rem 1.2rem;
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--rule);
    border-radius: 8px;
    box-shadow: var(--shadow);
  }
  .count {
    font-size: 0.62rem;
    color: var(--muted);
  }
  .words {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }
  h3 {
    font-size: 1.6rem;
    line-height: 1.1;
  }
  p {
    margin: 0;
    font-size: 0.9rem;
    line-height: 1.5;
  }
  .task {
    display: flex;
    gap: 0.55rem;
    padding: 0.55rem 0.65rem;
    background: var(--fx-bg);
    border-radius: var(--radius);
    font-weight: 600;
  }
  .task :global(svg) {
    flex: none;
    margin-top: 0.18rem;
    color: var(--muted);
  }
  .task.done :global(svg) {
    color: var(--ok);
  }
  .buttons {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.2rem;
  }
  .grow {
    flex: 1;
  }
  @media (prefers-reduced-motion: reduce) {
    .highlight {
      transition: none;
    }
  }
</style>
