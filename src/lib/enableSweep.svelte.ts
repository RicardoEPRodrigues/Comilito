// Middle-click (or Ctrl-click) and drag over the Tapestry's entries to enable or disable
// several at once. The first entry decides: if it was disabled, every entry the drag covers
// gets enabled, and the other way round. A click without dragging toggles just that entry.
//
// The entries covered are the ones between where the drag started and where the pointer is
// now, so moving back takes entries out again. While dragging, they only *show* their new
// state; releasing the button applies them all in one command, so the audio fades once.
//
// Used by TapestryPanel and MiniTapestry. Each entry element needs `data-sweep-pos={p}`, its
// displayed position (0 = top), inside the element with `role="list"`.

import { api } from "./api";
import { run } from "./store.svelte";
import type { StackEntry } from "./types";

export class EnableSweep {
  // `$state` fields make the class reactive: the lists re-render as the drag moves.
  /** Displayed position where the drag started; null when not sweeping. */
  from = $state<number | null>(null);
  /** Displayed position under the pointer. */
  to = $state(0);
  /** What the covered entries become. */
  enabled = $state(true);

  /** Entry ids in displayed order, captured at the start, so a refresh mid-drag can't shift them. */
  private ids: string[] = [];
  private list: HTMLElement | null = null;
  /** The mouse button that started it: only releasing that one ends it. */
  private button = 0;
  /**
   * True just after a sweep ends, while the browser sends the click (or middle-button
   * auxclick) that follows the release. The lists swallow that click, so it doesn't also
   * expand an entry or press a button under the pointer.
   */
  justEnded = false;

  /**
   * Call from an entry's mousedown. Returns true if this starts a sweep (middle button, or
   * left button with Ctrl / Cmd), and then cancels the mousedown: no Linux paste or
   * autoscroll, no text selection, and no HTML5 drag of the entry.
   */
  start(e: MouseEvent, p: number, displayed: StackEntry[]): boolean {
    const sweepButton = e.button === 1 || (e.button === 0 && (e.ctrlKey || e.metaKey));
    if (!sweepButton || this.from !== null) return false;
    e.preventDefault();
    this.list = (e.currentTarget as HTMLElement).closest<HTMLElement>('[role="list"]');
    this.ids = displayed.map((entry) => entry.id);
    this.enabled = !displayed[p].enabled;
    this.button = e.button;
    this.from = p;
    this.to = p;
    window.addEventListener("mousemove", this.onMove);
    window.addEventListener("mouseup", this.onUp);
    window.addEventListener("blur", this.cancel);
    return true;
  }

  get active(): boolean {
    return this.from !== null;
  }

  /** Whether displayed position `p` is covered by the drag. */
  covers(p: number): boolean {
    if (this.from === null) return false;
    return p >= Math.min(this.from, this.to) && p <= Math.max(this.from, this.to);
  }

  /** The enabled state to show for an entry: its pending one while the drag covers it. */
  shown(entry: StackEntry, p: number): boolean {
    return this.covers(p) ? this.enabled : entry.enabled;
  }

  // Arrow functions, so `this` stays the sweep when they're called as event listeners.
  private onMove = (e: MouseEvent) => {
    if (!this.list) return;
    // The entry at the pointer's height. Above the first or below the last, the nearest one,
    // so a quick drag past the end still reaches it.
    const entries = [...this.list.querySelectorAll<HTMLElement>("[data-sweep-pos]")];
    if (!entries.length) return;
    let pos = Number(entries[entries.length - 1].dataset.sweepPos);
    for (const el of entries) {
      if (e.clientY <= el.getBoundingClientRect().bottom) {
        pos = Number(el.dataset.sweepPos);
        break;
      }
    }
    this.to = pos;
  };

  private onUp = (e: MouseEvent) => {
    if (e.button !== this.button) return;
    const lo = Math.min(this.from!, this.to);
    const hi = Math.max(this.from!, this.to);
    const ids = this.ids.slice(lo, hi + 1);
    const enabled = this.enabled;
    this.cancel();
    this.justEnded = true;
    setTimeout(() => (this.justEnded = false));
    run(api.stackSetEnabled(ids, enabled));
  };

  /** Ends the sweep without changing anything (the window lost focus mid-drag). */
  cancel = () => {
    this.from = null;
    this.ids = [];
    this.list = null;
    window.removeEventListener("mousemove", this.onMove);
    window.removeEventListener("mouseup", this.onUp);
    window.removeEventListener("blur", this.cancel);
  };
}
