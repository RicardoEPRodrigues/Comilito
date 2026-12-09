# 0074. Images show in the video window directly, as library videos

- Status: Accepted
- Date: 2026-12-09

## Context

A DM often has a still picture rather than a video: a map, a portrait, a painting of the
place. The video window only showed videos, so a picture had to be turned into a video first.

## Options considered

- **Convert each image into a short looping WebM with ffmpeg:** everything else works unchanged,
  but it needs the download tools, takes a moment per image and makes much bigger files.
- **Show images directly:** the window shows an `<img>` in place of a `<video>`. Instant, no
  ffmpeg, small files, and animated GIF and WebP animate for free. The window has to know that
  an image has no end and no position.

For how long an image shows: its playlist turn when there is one, otherwise until the scene
changes (like a lone video that loops), rather than a per-image duration. As a video effect it
needs an end, so it gets a per-image time (5 seconds by default).

## Decision

- Images (`jpg`, `jpeg`, `png`, `webp`, `gif`) are entries in `videos`, told apart by their file
  extension, of either kind, in the same folders. They're probed with ffprobe for their size,
  count as playing everywhere, and are never converted or trimmed.
- The video window gives each layer (and the effect layer) an `<img>` beside its `<video>`.
- New optional fields on a video, only for images: `panZoom` (a slow zoom towards a random
  spot, in CSS; on by default, so only written when `false`) and `effectSeconds`. No format
  version change.
- The Library's Videos tab gets an *Only images* list, below *All videos*.

## Consequences

- No new library, command or folder: images use the videos' commands, folders and scenes.
- Older versions of the app list an image as a video that won't play.
- A playlist set to play each video to its end (0 minutes) stops at an image until the scene
  changes. That's on purpose, and is the documented behaviour.
