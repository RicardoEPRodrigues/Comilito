// Drag and drop with a finger (decision 0079).
//
// Every drag in the app uses the browser's HTML5 drag events (decision 0014): `dragstart` on
// the item, `dragover` / `drop` on the target, `dragend` on the item. Browsers don't start
// those from a touch: a tap is a click and a moving finger scrolls. So this file watches touch
// (and pen) pointers on anything `draggable="true"`, and after a short hold sends the same
// events a mouse drag would, to whatever is under the finger. The components' own handlers do
// the rest, unchanged; none of them needs to know about touch.
//
//   touch down on a draggable ──hold HOLD_MS──▶ armed (the item lifts)
//      │ moves first: a scroll, let it be      │ moves: dragstart, then dragover… under the finger
//      ▼                                       │ lifts without moving: its right-click menu
//   nothing happens                            ▼
//                                     finger up: drop (if the target accepted), dragend
//
// Only one finger drags at a time; other pointers are left alone.

const HOLD_MS = 350;
/** How far (px) a finger may wander and still count as held still. */
const SLOP = 10;

type Phase = "waiting" | "armed" | "dragging";
interface Drag {
  phase: Phase;
  pointerId: number;
  source: HTMLElement;
  /** Where the finger went down, and where it is now (viewport coordinates). */
  startX: number;
  startY: number;
  x: number;
  y: number;
  timer: ReturnType<typeof setTimeout>;
  data: DataTransfer;
  ghost: HTMLElement | null;
  /** The element under the finger, and whether it accepted the last `dragover`. */
  over: Element | null;
  accepted: boolean;
}

let drag: Drag | null = null;
/** True while this file sends a `contextmenu` itself, so its own guard lets it through. */
let ownMenu = false;

/** Starts listening. Called once, when the app starts (App.svelte). Returns a stop function. */
export function installTouchDrag(): () => void {
  // Capture phase: seen before the components' own handlers, wherever the finger lands.
  const opts = { capture: true };
  document.addEventListener("pointerdown", onDown, opts);
  document.addEventListener("pointermove", onMove, opts);
  document.addEventListener("pointerup", onUp, opts);
  document.addEventListener("pointercancel", onCancel, opts);
  document.addEventListener("contextmenu", onContextMenu, opts);
  // Not passive, so it may call preventDefault: that's what stops the list scrolling while an
  // item is held or dragged. (Pointer events can't stop a scroll; touch events can.)
  document.addEventListener("touchmove", onTouchMove, { capture: true, passive: false });
  return () => {
    document.removeEventListener("pointerdown", onDown, opts);
    document.removeEventListener("pointermove", onMove, opts);
    document.removeEventListener("pointerup", onUp, opts);
    document.removeEventListener("pointercancel", onCancel, opts);
    document.removeEventListener("contextmenu", onContextMenu, opts);
    document.removeEventListener("touchmove", onTouchMove, { capture: true });
    reset();
  };
}

function onDown(e: PointerEvent) {
  if (drag || (e.pointerType !== "touch" && e.pointerType !== "pen") || !e.isPrimary) return;
  const target = e.target as Element | null;
  // Fields and sliders inside a draggable keep their own touch behaviour.
  if (!target || target.closest("input, select, textarea, [contenteditable]")) return;
  const source = target.closest<HTMLElement>('[draggable="true"]');
  if (!source) return;
  drag = {
    phase: "waiting",
    pointerId: e.pointerId,
    source,
    startX: e.clientX,
    startY: e.clientY,
    x: e.clientX,
    y: e.clientY,
    timer: setTimeout(arm, HOLD_MS),
    data: newDataTransfer(),
    ghost: null,
    over: null,
    accepted: false,
  };
}

function arm() {
  if (!drag) return;
  drag.phase = "armed";
  drag.source.classList.add("touch-lifted");
  // A little buzz where the hardware has one (phones; most desktops ignore it).
  navigator.vibrate?.(15);
}

function onMove(e: PointerEvent) {
  if (!drag || e.pointerId !== drag.pointerId) return;
  drag.x = e.clientX;
  drag.y = e.clientY;
  const moved = Math.hypot(drag.x - drag.startX, drag.y - drag.startY) > SLOP;
  if (drag.phase === "waiting") {
    // Moving before the hold is over: the finger is scrolling, not dragging.
    if (moved) reset();
    return;
  }
  if (drag.phase === "armed" && moved) start();
  if (drag.phase === "dragging") {
    e.preventDefault();
    moveGhost();
    overAt(drag.x, drag.y);
  }
}

function onUp(e: PointerEvent) {
  if (!drag || e.pointerId !== drag.pointerId) return;
  const { phase, source, x, y } = drag;
  if (phase === "dragging") {
    e.preventDefault();
    finish(true);
    swallowClick();
  } else if (phase === "armed") {
    // Held and let go without moving: what a right-click does on a mouse.
    reset();
    swallowClick();
    const under = document.elementFromPoint(x, y) ?? source;
    ownMenu = true;
    under.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 2 }));
    ownMenu = false;
  } else {
    // A tap: the browser's click goes ahead as usual.
    reset();
  }
}

function onCancel(e: PointerEvent) {
  if (!drag || e.pointerId !== drag.pointerId) return;
  if (drag.phase === "dragging") finish(false);
  else reset();
}

function onTouchMove(e: TouchEvent) {
  if (drag && drag.phase !== "waiting" && e.cancelable) e.preventDefault();
}

function onContextMenu(e: MouseEvent) {
  // WebKit opens the menu itself on a long press; while a finger holds or drags an item, the
  // hold is ours (we open the menu on release instead, if the finger didn't move).
  if (drag && drag.phase !== "waiting" && !ownMenu) {
    e.preventDefault();
    e.stopPropagation();
  }
}

/** The finger moved after the hold: the drag begins, as it would with a mouse. */
function start() {
  if (!drag) return;
  const ev = fire(drag.source, "dragstart", drag.startX, drag.startY);
  // A component may refuse the drag (the Tapestry does during a middle-click sweep).
  if (ev.defaultPrevented) {
    reset();
    return;
  }
  drag.phase = "dragging";
  drag.ghost = makeGhost(drag.source);
  document.body.append(drag.ghost);
  moveGhost();
  overAt(drag.x, drag.y);
}

/** Sends `dragenter` / `dragleave` when the target changes, and `dragover` to the current one. */
function overAt(x: number, y: number) {
  if (!drag) return;
  const el = document.elementFromPoint(x, y);
  if (el !== drag.over) {
    if (drag.over) fire(drag.over, "dragleave", x, y);
    if (el) fire(el, "dragenter", x, y);
    drag.over = el;
  }
  // A target says "you can drop here" by calling preventDefault in dragover.
  drag.accepted = el ? fire(el, "dragover", x, y).defaultPrevented : false;
}

/** The finger lifted (`dropped`) or the browser took the touch away. */
function finish(dropped: boolean) {
  if (!drag) return;
  const { over, accepted, x, y, source } = drag;
  if (over) {
    if (dropped && accepted) fire(over, "drop", x, y);
    else fire(over, "dragleave", x, y);
  }
  // Always last, as in a mouse drag: the item clears its drag state even if nothing took it.
  fire(source, "dragend", x, y);
  reset();
}

function reset() {
  if (!drag) return;
  clearTimeout(drag.timer);
  drag.source.classList.remove("touch-lifted");
  drag.ghost?.remove();
  drag = null;
}

/** The click WebKit sends after the finger lifts would otherwise also act on the item. */
function swallowClick() {
  const stop = (e: Event) => {
    e.preventDefault();
    e.stopPropagation();
  };
  window.addEventListener("click", stop, { capture: true, once: true });
  // If no click comes, don't eat the next real one.
  setTimeout(() => window.removeEventListener("click", stop, { capture: true }), 600);
}

/**
 * Sends a drag event like the browser's own. The DragEvent constructor doesn't always take a
 * `dataTransfer`, so it's attached by hand when missing: the components call
 * `e.dataTransfer?.setData(…)` and set `dropEffect`, and need one to be there.
 */
function fire(el: Element, type: string, x: number, y: number): DragEvent {
  const ev = new DragEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: drag?.data });
  if (drag && ev.dataTransfer !== drag.data) Object.defineProperty(ev, "dataTransfer", { value: drag.data });
  el.dispatchEvent(ev);
  return ev;
}

function newDataTransfer(): DataTransfer {
  try {
    return new DataTransfer();
  } catch {
    // Older WebKit: a stand-in with the parts the components use.
    const data = new Map<string, string>();
    return {
      dropEffect: "none",
      effectAllowed: "all",
      files: [] as unknown as FileList,
      items: [] as unknown as DataTransferItemList,
      get types() {
        return [...data.keys()];
      },
      setData: (format: string, value: string) => void data.set(format, value),
      getData: (format: string) => data.get(format) ?? "",
      clearData: (format?: string) => (format ? void data.delete(format) : data.clear()),
      setDragImage: () => {},
    } as DataTransfer;
  }
}

/** A label that follows the finger: the item's name, like the drag image a mouse drag shows. */
function makeGhost(source: HTMLElement): HTMLElement {
  const named = source.querySelector(".name, .sname, .chip-name") ?? source;
  const text = (named.textContent ?? "").trim().replace(/\s+/g, " ");
  const ghost = document.createElement("div");
  ghost.className = "touch-ghost";
  ghost.textContent = text.length > 40 ? `${text.slice(0, 39)}…` : text || "…";
  return ghost;
}

function moveGhost() {
  if (!drag?.ghost) return;
  // Above and to the side of the finger, so the finger doesn't hide it or the target.
  drag.ghost.style.transform = `translate(${drag.x + 14}px, ${drag.y - 44}px)`;
}
