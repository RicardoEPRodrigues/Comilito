<script lang="ts">
  // A rotary knob (decision 0089), for the environment editor: drag up or down to turn it
  // (Shift for fine steps), scroll over it, or use the arrow keys; double-click puts it back to
  // `reset`. The value runs from 0 to 1; the caller turns it into what it means (a percentage,
  // Hz...) through `label`.
  //
  // `$bindable()` makes `value` two-way: `<Knob bind:value={x} />` keeps `x` in step, like a
  // `ref` parameter in C#.

  interface Props {
    value: number;
    name: string;
    /** The value as shown under the knob ("55%", "500 Hz"). */
    label: string;
    hint?: string;
    /** What a double-click puts it back to. */
    reset?: number;
    disabled?: boolean;
    /** Called while it turns, after `value` changed. */
    onchange?: (value: number) => void;
  }
  let { value = $bindable(), name, label, hint = "", reset, disabled = false, onchange }: Props = $props();

  /** The arc runs 270°, from the bottom left (135°) clockwise to the bottom right. */
  const START = 135;
  const SWEEP = 270;
  const R = 31;
  /** Dragging this many pixels turns it from 0 to 1 (ten times as far with Shift). */
  const DRAG_PX = 180;

  function point(degrees: number, r: number): [number, number] {
    const t = (degrees * Math.PI) / 180;
    return [36 + r * Math.cos(t), 36 + r * Math.sin(t)];
  }
  function arc(v: number): string {
    const [x0, y0] = point(START, R);
    const [x1, y1] = point(START + SWEEP * Math.max(v, 0.001), R);
    return `M ${x0} ${y0} A ${R} ${R} 0 ${SWEEP * v > 180 ? 1 : 0} 1 ${x1} ${y1}`;
  }
  const angle = $derived(START + SWEEP * value);
  const pointerFrom = $derived(point(angle, 8));
  const pointerTo = $derived(point(angle, 19));

  function set(v: number) {
    const next = Math.round(Math.min(1, Math.max(0, v)) * 1000) / 1000;
    if (next === value) return;
    value = next;
    onchange?.(next);
  }

  // ---- Dragging ----
  let drag: { y: number; from: number } | null = null;
  function down(e: PointerEvent) {
    if (disabled || e.button !== 0) return;
    // Capture: the knob keeps getting the moves even when the pointer leaves it.
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { y: e.clientY, from: value };
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    const px = DRAG_PX * (e.shiftKey ? 10 : 1);
    set(drag.from + (drag.y - e.clientY) / px);
  }
  function up() {
    drag = null;
  }

  // ---- Wheel and keys ----
  // An action rather than `onwheel`: stopping the page from scrolling needs a listener that
  // isn't passive (see lib/wheel.ts).
  function wheel(node: HTMLElement) {
    const onWheel = (e: WheelEvent) => {
      if (disabled) return;
      e.preventDefault();
      const delta = Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      set(value - Math.sign(delta) * (e.shiftKey ? 0.01 : 0.05));
    };
    node.addEventListener("wheel", onWheel, { passive: false });
    return { destroy: () => node.removeEventListener("wheel", onWheel) };
  }
  function key(e: KeyboardEvent) {
    if (disabled) return;
    const step = e.shiftKey ? 0.01 : 0.05;
    const moves: Record<string, number> = {
      ArrowUp: step,
      ArrowRight: step,
      ArrowDown: -step,
      ArrowLeft: -step,
      PageUp: 0.2,
      PageDown: -0.2,
    };
    if (e.key in moves) set(value + moves[e.key]);
    else if (e.key === "Home") set(0);
    else if (e.key === "End") set(1);
    else return;
    e.preventDefault();
  }
</script>

<div class="knob" class:disabled>
  <span class="caps name">{name}</span>
  <div
    class="dial"
    role="slider"
    tabindex={disabled ? -1 : 0}
    aria-label={name}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(value * 100)}
    aria-valuetext={label}
    aria-disabled={disabled}
    title={disabled ? "" : "Drag up or down (Shift: fine) · double-click to reset"}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    ondblclick={() => reset !== undefined && !disabled && set(reset)}
    onkeydown={key}
    use:wheel
  >
    <svg viewBox="0 0 72 72" width="72" height="72" aria-hidden="true">
      <path class="track" d={arc(1)} />
      {#if value > 0}<path class="value" d={arc(value)} />{/if}
      <circle class="cap" cx="36" cy="36" r="22" />
      <line class="pointer" x1={pointerFrom[0]} y1={pointerFrom[1]} x2={pointerTo[0]} y2={pointerTo[1]} />
    </svg>
  </div>
  <span class="label">{label}</span>
  {#if hint}<span class="hint">{hint}</span>{/if}
</div>

<style>
  .knob {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.35rem;
    min-width: 0;
  }
  .knob.disabled {
    opacity: 0.45;
  }
  .name {
    font-size: 0.66rem;
    color: var(--muted);
  }
  .dial {
    border-radius: 50%;
    cursor: ns-resize;
    touch-action: none;
    line-height: 0;
  }
  .disabled .dial {
    cursor: default;
  }
  .dial:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  path {
    fill: none;
    stroke-width: 5;
  }
  .track {
    stroke: var(--rule);
  }
  .value {
    stroke: var(--accent);
  }
  .cap {
    fill: var(--surface);
    stroke: var(--rule);
  }
  .pointer {
    stroke: var(--text);
    stroke-width: 3;
    stroke-linecap: round;
  }
  .label {
    font-weight: 600;
    font-size: 0.9rem;
  }
  .hint {
    font-size: 0.7rem;
    color: var(--muted);
    text-align: center;
  }
</style>
