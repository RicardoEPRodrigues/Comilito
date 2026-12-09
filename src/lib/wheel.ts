// Scrolling over a volume slider changes it. Used as a Svelte action:
//   <input type="range" min="0" max="100" use:wheelStep oninput={...} />
//
// It moves the slider's value and fires the same `input` event a drag does, so the slider's own
// `oninput` handler does the rest and every slider behaves alike.
//
// An action (a function Svelte calls with the element when it's created) rather than an `onwheel`
// attribute: stopping the page from scrolling needs `preventDefault`, which only works on a
// listener added with `passive: false`, and Svelte adds wheel attributes as passive ones.

/** One wheel notch: 5 points; with Shift, 1 point for fine changes. */
const STEP = 5;
const FINE_STEP = 1;
/** Touchpads send many small pixel deltas instead of notches: this many pixels make one step. */
const PIXELS_PER_STEP = 50;

export function wheelStep(input: HTMLInputElement) {
  // Leftover touchpad pixels, so slow scrolling still adds up to a step.
  let pending = 0;

  function onWheel(e: WheelEvent) {
    if (input.disabled) return;
    e.preventDefault();
    // Shift + wheel arrives as horizontal scrolling on some systems: take whichever axis moved more.
    // Scrolling up (negative delta) turns the volume up.
    const delta = Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
    let steps: number;
    if (e.deltaMode !== WheelEvent.DOM_DELTA_PIXEL || Math.abs(delta) >= PIXELS_PER_STEP) {
      // A mouse wheel notch (in lines, pages, or a big pixel jump): one step each.
      steps = -Math.sign(delta);
      pending = 0;
    } else {
      pending += delta;
      steps = -Math.trunc(pending / PIXELS_PER_STEP);
      pending -= -steps * PIXELS_PER_STEP;
    }
    if (steps === 0) return;

    const min = Number(input.min || 0);
    const max = Number(input.max || 100);
    const next = Math.min(max, Math.max(min, input.valueAsNumber + steps * (e.shiftKey ? FINE_STEP : STEP)));
    if (next === input.valueAsNumber) return;
    input.valueAsNumber = next;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }

  input.addEventListener("wheel", onWheel, { passive: false });
  return {
    destroy: () => input.removeEventListener("wheel", onWheel),
  };
}
