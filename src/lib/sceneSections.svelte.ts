// Which sections of a scene's details (SceneDetails.svelte) are open, per scene.
//
// Kept here rather than in the component so it outlives it: collapsing a tapestry entry and
// expanding it again, or opening the same scene in the editor page, shows the same sections.
// Not saved in the project: it's how the screen looks, not what the scene is.
//
// A `.svelte.ts` file may use runes like `$state` outside a component; the object it makes
// is reactive wherever it's read (a component re-renders when a value it read changes).

export type Section = "music" | "ambience" | "video" | "effects";

/** Open sections by scene id. A section that isn't listed hasn't been opened or closed yet. */
const open = $state<Record<string, Partial<Record<Section, boolean>>>>({});

/**
 * Until the user opens or closes it, a section is open when it's short enough not to crowd the
 * tapestry (a small scene shows everything). Ambience is the mix played with mid-game, so
 * it's open whatever its length.
 */
const SHORT = 4;

export function isOpen(sceneId: string, section: Section, count: number): boolean {
  return open[sceneId]?.[section] ?? (section === "ambience" || count <= SHORT);
}

export function setOpen(sceneId: string, section: Section, value: boolean) {
  // `??=` assigns only when the left side is null or undefined, like C#'s `??=`.
  (open[sceneId] ??= {})[section] = value;
}
