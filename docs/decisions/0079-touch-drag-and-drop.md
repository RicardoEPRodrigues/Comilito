# 0079. Touch drag and drop: hold, then drag, sent as HTML5 drag events

- Status: Accepted (amends [0014](0014-html5-drag-and-drop.md))
- Date: 2026-12-11

## Context

Drag and drop drives the app (decision 0011): scenes and presets into the Tapestry, entries to
reorder or remove, sounds and videos onto scenes, chips within a scene, sounds between Library
folders. It's all written with HTML5 drag events (0014), which browsers don't start from a
touch: on a touch screen a tap was a click, a moving finger scrolled, and nothing could be
dragged.

## Options considered

- **A drag-and-drop library with touch support:** a new dependency, and its model (lists that
  own their items) still doesn't fit a UI that sends commands to Rust (0014).
- **Touch handlers in each component:** 15 drag sources and 10 drop targets, each written twice.
- **One layer that turns a touch drag into the HTML5 events** the components already handle.

And how a finger says "drag" rather than "scroll": dragging at once would make lists impossible
to scroll by touch; a **hold first** (as phones do for rearranging) keeps both.

## Decision

`src/lib/touchDrag.ts`, installed once in `App.svelte`, listens to touch and pen pointers:

- A finger held still for 350 ms on anything `draggable="true"` lifts it (outlined). Moving
  before that is a scroll, and a quick tap is still a click.
- Moving after the hold starts the drag: `dragstart` on the item, then `dragenter` /
  `dragover` / `dragleave` on whatever is under the finger, with a label of the item's name
  following it. Lifting the finger sends `drop` (if the target accepted the last `dragover`)
  and `dragend`. The click that follows is swallowed.
- Held and let go without moving: the item's right-click menu opens (a long press is the touch
  way to right-click).
- While an item is held or dragged, scrolling is stopped (`touchmove` is cancelled).

## Consequences

- Every drag works by touch at once, including ones added later, as long as they use HTML5
  drag events on a `draggable="true"` element.
- Tested on a desktop without a touch screen, by sending touch pointer events through
  WebDriver; untested on real touch hardware (WebKit's own long-press and scrolling behaviour
  may need tuning there).
- Not done: scrolling a list by holding an item near its edge (mouse drags get this from the
  browser), and multi-touch gestures.
