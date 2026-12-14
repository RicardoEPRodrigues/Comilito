<script lang="ts">
  // Shows `ui.question` (set by `ask()` in the store) and resolves it with the answer.
  import { backdrop, rise } from "../lib/motion";
  import { ui } from "../lib/store.svelte";

  let text = $state("");

  // Reset the text field whenever a new question appears.
  let checked = $state(false);
  $effect(() => {
    text = ui.question?.input?.value ?? "";
    checked = ui.question?.checkbox?.checked ?? false;
  });

  function answer(choice: string | null) {
    const q = ui.question;
    ui.question = null;
    q?.resolve(choice === null ? null : { choice, text, checked });
  }

  function onKeydown(e: KeyboardEvent) {
    if (!ui.question) return;
    if (e.key === "Escape") {
      // Marks the key as handled, so the editor underneath (and the global Esc = stop all)
      // ignore it. They all listen on the window, so the order they run in isn't guaranteed.
      e.preventDefault();
      answer(null);
    } else if (e.key === "Enter") {
      const primary = ui.question.choices.find((c) => c.primary);
      if (primary) {
        e.preventDefault();
        answer(primary.value);
      }
    }
  }

  /** Focuses an element when it appears. Used as `use:focus` (a Svelte "action"). */
  function focus(node: HTMLElement) {
    node.focus();
    if (node instanceof HTMLInputElement) node.select();
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if ui.question}
  <div class="backdrop" transition:backdrop>
    <div class="dialog" transition:rise role="dialog" aria-modal="true" aria-label={ui.question.title}>
      <h3 class="display">{ui.question.title}</h3>
      {#if ui.question.message}
        <p>{ui.question.message}</p>
      {/if}
      {#if ui.question.input}
        <label>
          <span class="muted">{ui.question.input.label}</span>
          <input bind:value={text} use:focus />
        </label>
      {/if}
      {#if ui.question.checkbox}
        <label class="check">
          <input type="checkbox" bind:checked />
          <span>
            {ui.question.checkbox.label}
            {#if ui.question.checkbox.hint}<span class="muted hint">{ui.question.checkbox.hint}</span>{/if}
          </span>
        </label>
      {/if}
      <div class="buttons">
        {#each ui.question.choices as c (c.value)}
          <button class:primary={c.primary} class:danger={c.danger} onclick={() => answer(c.value)}>
            {c.label}
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.5);
    display: grid;
    place-items: center;
    z-index: 100;
  }
  .dialog {
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--rule);
    border-radius: 8px;
    box-shadow: var(--shadow);
    padding: 1.4rem;
    width: min(32rem, 92vw);
    max-height: calc(100vh - 2rem);
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
  }
  /* Too tall for the window, the dialog scrolls; its parts keep their size instead of squashing. */
  .dialog > :global(*) {
    flex-shrink: 0;
  }
  h3 {
    font-size: 1.7rem;
  }
  p {
    margin: 0;
    white-space: pre-line;
    line-height: 1.45;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  label.check {
    flex-direction: row;
    align-items: flex-start;
    gap: 0.5rem;
  }
  label.check input {
    margin-top: 0.2rem;
  }
  .hint {
    display: block;
    font-size: 0.8rem;
    margin-top: 0.15rem;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .buttons button:first-child:not(.primary) {
    margin-right: auto;
    border-color: transparent;
  }
  @media (max-width: 520px) {
    .dialog {
      padding: 1rem;
    }
    h3 {
      font-size: 1.4rem;
    }
  }
</style>
