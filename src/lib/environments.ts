// Helpers for the Library's Environments tab (decision 0089): what an environment sounds like
// in a few words, which scenes use it, and "Listen with" (a sound looping through it).

import { api } from "./api";
import { notify, remember, run, ui } from "./store.svelte";
import { MUFFLE_RANGE_HZ, type Environment, type Project, type Scene } from "./types";

/** "500 Hz", "1.5 kHz". */
export function formatHz(hz: number): string {
  return hz < 1000 ? `${Math.round(hz / 10) * 10} Hz` : `${(hz / 1000).toFixed(1).replace(/\.0$/, "")} kHz`;
}

/** The Muffle knob turns on a logarithmic scale (each step of the knob multiplies the cutoff),
 *  which is how pitch is heard: 100 Hz → 8 kHz. */
export function hzToKnob(hz: number): number {
  const [low, high] = MUFFLE_RANGE_HZ;
  return Math.log(hz / low) / Math.log(high / low);
}
export function knobToHz(v: number): number {
  const [low, high] = MUFFLE_RANGE_HZ;
  return Math.round(low * (high / low) ** v);
}

/** One line for the list: "Reverb 55% · long tail · echo 45%". */
export function summary(env: Environment): string {
  const parts: string[] = [];
  if (env.muffleHz) parts.push(`Muffled ${formatHz(env.muffleHz)}`);
  parts.push(`${parts.length ? "reverb" : "Reverb"} ${Math.round(env.reverb * 100)}%`);
  if (env.size >= 0.96) parts.push("very long tail");
  else if (env.size >= 0.85) parts.push("long tail");
  else if (env.size < 0.5) parts.push("short tail");
  if ((env.echo ?? 0) > 0) parts.push(`echo ${Math.round((env.echo ?? 0) * 100)}%`);
  return parts.join(" · ");
}

/** The scenes using an environment: as their own room, or as the room the scenes below them
 *  are heard through (`outside`). */
export function scenesUsingEnvironment(project: Project, id: string): { scene: Scene; outside: boolean }[] {
  const uses: { scene: Scene; outside: boolean }[] = [];
  for (const scene of project.scenes) {
    if (scene.environment === id) uses.push({ scene, outside: false });
    if (scene.outsideEnvironment === id) uses.push({ scene, outside: true });
  }
  return uses;
}

/** The sound "Listen with" plays: the one last chosen, else the first ambience sound. */
export function listenSoundId(project: Project): string | null {
  const chosen = ui.environments.listenWith;
  if (chosen && project.sounds.some((s) => s.id === chosen)) return chosen;
  return (project.sounds.find((s) => s.category === "ambience") ?? project.sounds[0])?.id ?? null;
}

export function setListenSound(id: string) {
  ui.environments.listenWith = id;
  remember("environmentListenWith", id);
}

/** Whether `envId` is being listened to right now. */
export function isListening(project: Project, envId: string): boolean {
  const sound = listenSoundId(project);
  return ui.environments.playing === envId && !!sound && ui.snapshot?.playback.preview === sound;
}

/** Plays the listen sound through `env` (dry while "Dry" is chosen), or updates the room it
 *  plays through if it's already playing. */
export async function listen(project: Project, env: Environment) {
  const sound = listenSoundId(project);
  if (!sound) {
    notify("Add a sound to the Library first: environments are heard through one.");
    return;
  }
  ui.environments.playing = env.id;
  await run(api.previewEnvironment(sound, ui.environments.dry ? null : env));
}

export async function toggleListen(project: Project, env: Environment) {
  if (isListening(project, env.id)) {
    ui.environments.playing = null;
    await run(api.stopPreview());
  } else {
    await listen(project, env);
  }
}
