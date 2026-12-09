# 0069. On Wayland the mini player can't stay on top, and resizes by hiding the window

- Status: Accepted (amends 0049)
- Date: 2026-12-09

## Context

Two things in the mini player (decision 0049) didn't work on Wayland (Pop!_OS, COSMIC):

- **On top:** the pin did nothing. Tauri asks GTK3 for "keep above", which GTK only does on X11:
  Wayland has no standard protocol for an app to keep its window on top. The compositor
  decides, and some offer it themselves (a window menu item or a window rule).
- **Resizing:** shrinking the window into the mini player (and growing it back) changed what was
  drawn, but the compositor kept the old size: moving the window dragged the old outline, until
  a corner was dragged by hand.

## Options considered

For staying on top:

- **Run under XWayland** (`GDK_BACKEND=x11`), where "keep above" works (and so does placing the
  video window): blurry text with fractional scaling, and the native Wayland path that's been
  tested would be dropped, for one feature.
- **Disable the pin on Wayland** and say why, pointing to the desktop's own option.

For resizing:

- **Hide the window, resize it, show it again:** a window that's shown again is sized from
  scratch, which the compositor does take in. Costs a flicker, and the compositor may place it
  anew (it decides where windows go on Wayland anyway). A few lines.
- **Don't resize on Wayland:** the button only switches the layout and the user shrinks the
  window. The layout already follows the width (0049), but the button would half-work.
- **A separate mini player window**, created at its size: rejected in 0049 (state kept in step
  between two windows).

## Decision

- On Wayland the pin is disabled, with a tooltip saying Wayland doesn't let apps keep their
  windows on top and pointing to the desktop's window menu. The mini player starts with "on top"
  off there; a `.mini-player.json` saved on X11 with the pin on doesn't turn it on. The
  `mini_player` commands report `canStayOnTop: false`, and `set_mini_on_top` refuses.
- On Wayland, `set_mini_player` hides the window, sets GTK's *default size* and shows it again,
  in GTK directly, in one go on the main thread (`set_size_on_wayland` in `mini_player.rs`).
  Elsewhere it resizes as before. Why the default size: the protocol log (`WAYLAND_DEBUG=1`)
  showed COSMIC marking even a floating window as tiled, and GTK3 ignores resize requests for
  tiled windows. Only a window being mapped again changes size, and it starts at its default
  size. Hiding, resizing and showing through Tauri shrank the window but never grew it back.
- "Wayland" means `WAYLAND_DISPLAY` set and GDK not forced to X11 (`desktop::on_wayland`, used by
  the video window too). Started with `GDK_BACKEND=x11`, both work as on X11.

## Consequences

- The mini player can't float over a virtual tabletop on Wayland unless the desktop does it.
- Tested on COSMIC both ways (into the mini player and back to the full size). Other
  compositors that don't mark floating windows as tiled would have resized without this; the
  hide and show still works there, with its flicker.
