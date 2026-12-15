<script lang="ts">
  // Edits one environment in the Library's Environments tab (decision 0089): its name and
  // knobs, kept in a draft until Save (in the context bar). "Listen with" loops a Library sound
  // through the draft, so every turn of a knob is heard before saving; Dry compares it with no
  // room. Saving glides the scenes using it to the new settings.
  import { Copy, Play, Repeat, Scroll, Square, Trash2 } from "@lucide/svelte";
  import { onMount, untrack } from "svelte";
  import { api } from "../lib/api";
  import { formatHz, hzToKnob, isListening, knobToHz, listen, listenSoundId, scenesUsingEnvironment, setListenSound, toggleListen } from "../lib/environments";
  import { confirmAction, focusOn, run, ui } from "../lib/store.svelte";
  import { CATEGORIES, type Environment } from "../lib/types";
  import { confirmLeave, fingerprint } from "../lib/unsaved";
  import Capital from "./Capital.svelte";
  import Knob from "./Knob.svelte";

  let { id }: { id: string } = $props();

  const project = $derived(ui.snapshot!.project!);
  // svelte-ignore state_referenced_locally
  const original = project.environments.find((e) => e.id === id)!;
  /** What the editor changes. `echo` and `muffleHz` are optional in the file; here always set. */
  const editable = (e: Environment) => ({
    name: e.name,
    reverb: e.reverb,
    size: e.size,
    damping: e.damping,
    echo: e.echo ?? 0,
    muffleHz: e.muffleHz ?? null,
  });
  let draft = $state(editable(original));
  let saved = $state(fingerprint(editable(original)));
  const dirty = $derived(fingerprint($state.snapshot(draft)) !== saved);
  /** The saved values, which a double-click on a knob goes back to. */
  let savedValues = $state(editable(original));
  /** The Muffle knob's position, kept while it's off so turning it back on restores it. */
  let muffleKnob = $state(hzToKnob(original.muffleHz ?? 500));

  /** The draft as an environment, to save or listen through. */
  const asEnvironment = (): Environment => {
    const d = $state.snapshot(draft);
    return { id, name: d.name, reverb: d.reverb, size: d.size, damping: d.damping, echo: d.echo, muffleHz: d.muffleHz ?? undefined };
  };

  const builtIn = $derived(ui.snapshot!.builtinEnvironments.includes(id));
  const usedIn = $derived(scenesUsingEnvironment(project, id));
  const listening = $derived(isListening(project, id));
  const listenSound = $derived(listenSoundId(project));

  // While listening, the room follows the draft (and the Dry switch) as it changes. Only those
  // are watched: `untrack` keeps the call itself from subscribing to the project, which every
  // update from Rust replaces (it would call again, get an update, call again...).
  $effect(() => {
    $state.snapshot(draft);
    void ui.environments.dry;
    if (listening) untrack(() => listen(project, asEnvironment()));
  });
  // Opened while listening to another environment: the sound carries on, now through this
  // one, to compare rooms on the same music. (Leaving the tab or the Library stops it.)
  onMount(() => {
    const playing = ui.environments.playing;
    const sound = listenSoundId(project);
    if (playing && playing !== id && sound && ui.snapshot?.playback.preview === sound) {
      listen(project, asEnvironment());
    }
  });

  async function save() {
    const env = asEnvironment();
    await run(api.updateEnvironment(env));
    saved = fingerprint($state.snapshot(draft));
    savedValues = editable(env);
  }
  function discard() {
    const current = project.environments.find((e) => e.id === id) ?? original;
    draft = editable(current);
    saved = fingerprint(editable(current));
    savedValues = editable(current);
  }
  $effect(() => {
    ui.editorActions = { dirty, save, discard, saveLabel: "Save environment" };
  });
  $effect(() => {
    const guard = () => confirmLeave(dirty, save);
    ui.guard = guard;
    return () => {
      if (ui.guard === guard) ui.guard = null;
      if (ui.editorActions?.saveLabel === "Save environment") ui.editorActions = null;
    };
  });

  /** Duplicates the saved environment and opens the copy (asking about changes here first). */
  async function duplicate() {
    if (ui.guard && !(await ui.guard())) return;
    const copy = await run(api.createEnvironment(id));
    if (copy) ui.environments.selected = copy;
  }

  async function remove() {
    const scenes = [...new Set(usedIn.map((u) => u.scene.name))];
    const message = scenes.length
      ? `${scenes.join(", ")} ${scenes.length === 1 ? "uses" : "use"} it, and will have no environment instead.`
      : "No scene uses it.";
    // Kept now: `id` is a prop that follows the selection, so it's gone once that's cleared.
    const doomed = id;
    if (!(await confirmAction(`Delete “${draft.name}”?`, message, "Delete", true))) return;
    // Nothing left to save: leave without asking.
    saved = fingerprint($state.snapshot(draft));
    if (ui.environments.playing === doomed) {
      ui.environments.playing = null;
      await run(api.stopPreview());
    }
    await run(api.deleteEnvironment(doomed));
    if (ui.environments.selected === doomed) ui.environments.selected = null;
  }

  function setMuffle(on: boolean) {
    draft.muffleHz = on ? knobToHz(muffleKnob) : null;
  }

  const percentOf = (v: number) => `${Math.round(v * 100)}%`;
</script>

<div class="editor">
  <div class="head">
    <Capital name={draft.name} size={62} live />
    <div class="title">
      <input class="name display" bind:value={draft.name} aria-label="Environment name" />
      <span class="caps muted">
        Environment{builtIn ? " · built-in" : ""} · {usedIn.length ? `in ${usedIn.length} scene${usedIn.length === 1 ? "" : "s"}` : "in no scene"}
      </span>
    </div>
    <div class="head-actions">
      <button class="icon" title="Duplicate" onclick={duplicate}><Copy size={17} /></button>
      <button class="icon danger" title="Delete…" onclick={remove}><Trash2 size={17} /></button>
    </div>
  </div>

  <div class="listen">
    <button class="play" disabled={!listenSound} title={listening ? "Stop" : "Listen through it"} onclick={() => toggleListen(project, asEnvironment())}>
      {#if listening}<Square size={14} />{:else}<Play size={15} />{/if}
    </button>
    <span class="caps muted">Listen with</span>
    <select
      class="sound"
      value={listenSound ?? ""}
      onchange={(e) => {
        setListenSound(e.currentTarget.value);
        // A different sound starts over through the same room.
        if (listening) listen(project, asEnvironment());
      }}
    >
      {#each CATEGORIES as c (c.id)}
        {@const sounds = project.sounds.filter((s) => s.category === c.id).sort((a, b) => a.name.localeCompare(b.name))}
        {#if sounds.length}
          <optgroup label={c.label}>
            {#each sounds as s (s.id)}<option value={s.id}>{s.name}</option>{/each}
          </optgroup>
        {/if}
      {/each}
    </select>
    <span class="loops muted" title="It plays over and over until stopped"><Repeat size={13} />Loops</span>
    <span class="grow"></span>
    <div class="segmented" role="group" aria-label="Compare">
      <button class:on={ui.environments.dry} onclick={() => (ui.environments.dry = true)} title="Without the room">Dry</button>
      <button class:on={!ui.environments.dry} onclick={() => (ui.environments.dry = false)} title="Through this environment">Room</button>
    </div>
  </div>

  <section>
    <div class="section-head"><span class="caps">The room</span><span class="hint">The space around the sound</span></div>
    <div class="knobs">
      <Knob name="Reverb" bind:value={draft.reverb} label={percentOf(draft.reverb)} hint="How much you hear the room" reset={savedValues.reverb} />
      <Knob name="Size" bind:value={draft.size} label={percentOf(draft.size)} hint="How long the tail lasts" reset={savedValues.size} />
      <Knob name="Damping" bind:value={draft.damping} label={percentOf(draft.damping)} hint="Soft surfaces dull the tail" reset={savedValues.damping} />
    </div>
  </section>

  <section>
    <div class="section-head"><span class="caps">Echo &amp; muffle</span><span class="hint">Far walls, and walls in between</span></div>
    <div class="knobs">
      <Knob name="Echo" bind:value={draft.echo} label={percentOf(draft.echo)} hint="Repeats off far walls" reset={savedValues.echo} />
      <Knob
        name="Muffle"
        bind:value={muffleKnob}
        label={draft.muffleHz === null ? "Off" : formatHz(draft.muffleHz)}
        hint="A wall ≈ 500 Hz, a door ≈ 1.5 kHz"
        reset={hzToKnob(savedValues.muffleHz ?? 500)}
        disabled={draft.muffleHz === null}
        onchange={(v) => (draft.muffleHz = knobToHz(v))}
      />
      <div class="muffle-switch">
        <label class="switch">
          <input type="checkbox" checked={draft.muffleHz !== null} onchange={(e) => setMuffle(e.currentTarget.checked)} />
          <span>Muffle</span>
        </label>
      </div>
    </div>
  </section>

  <section>
    <div class="section-head"><span class="caps">Used in</span></div>
    <div class="line">
      {#each usedIn as use (`${use.scene.id}:${use.outside}`)}
        <button class="chip" onclick={() => focusOn({ kind: "scene", id: use.scene.id })} title={use.outside ? "The room the scenes below it are heard through" : "Its environment"}>
          <Scroll size={12} />{use.scene.name}{#if use.outside}<span class="muted"> · outside</span>{/if}
        </button>
      {:else}
        <span class="muted">No scene uses it yet. Choose it in a scene's settings, under Environment.</span>
      {/each}
    </div>
  </section>
</div>

<style>
  .editor {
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
    gap: 1rem;
  }
  .head-actions {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .name {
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
  .title .caps {
    font-size: 0.6rem;
  }
  .listen {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.7rem 0.8rem;
    background: var(--surface);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
  }
  .listen .caps {
    font-size: 0.66rem;
  }
  .play {
    width: 2.4rem;
    height: 2.4rem;
    border-radius: 50%;
    justify-content: center;
    padding: 0;
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
    flex: none;
  }
  .sound {
    width: 12rem;
    min-width: 0;
  }
  .loops {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    font-size: 0.66rem;
    font-weight: 700;
    letter-spacing: 0.15em;
    text-transform: uppercase;
  }
  .grow {
    flex: 1;
  }
  .segmented {
    display: flex;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    overflow: hidden;
    flex: none;
  }
  .segmented button {
    border: none;
    border-radius: 0;
    padding: 0.35rem 0.7rem;
    font-size: 0.62rem;
  }
  .segmented button.on {
    background: var(--accent);
    color: var(--accent-text);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
  }
  .knobs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
  }
  .muffle-switch {
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
</style>
