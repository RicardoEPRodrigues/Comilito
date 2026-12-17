// User actions that need a question first, or are used from several components.

import { open, save } from "@tauri-apps/plugin-dialog";
import { askSaveTapestry } from "../components/SaveTapestryDialog.svelte";
import { api } from "./api";
import {
  ask,
  askText,
  confirmAction,
  focusOn,
  notify,
  openSoundInLibrary,
  presetById,
  project,
  remember,
  run,
  sceneById,
  scenesUsing,
  showView,
  soundById,
  ui,
} from "./store.svelte";
import type { Category, Shelf } from "./types";
import { isVideoShelf, kindOfShelf, moveVideos, shelfOfKind, videoById } from "./video";

export const AUDIO_EXTENSIONS = ["mp3", "ogg", "oga", "flac", "wav", "m4a", "aac"];
const COMILITO_FILTER = [{ name: "Comilito project", extensions: ["comilito"] }];

// ---- The tapestry (stack) ---------------------------------------------------------------------

/**
 * Adds a scene to the stack at `index` (0 = bottom). If it's already in the stack, asks
 * whether to move it or add a duplicate, unless the preferences say which (docs/scenes.md).
 */
export async function insertScene(sceneId: string, index: number) {
  const p = project();
  if (!p) return;
  let mode: "move" | "duplicate" = "duplicate";

  if (p.stack.some((e) => e.scene === sceneId)) {
    const pref = ui.prefs?.behaviour.duplicateInStack ?? "ask";
    if (pref === "ask") {
      const name = sceneById(sceneId)?.name ?? "This scene";
      const answer = await ask({
        title: "Already in the tapestry",
        message: `${name} is already in the tapestry.`,
        choices: [
          { label: "Cancel", value: "cancel" },
          { label: "Add a duplicate", value: "duplicate" },
          { label: "Move it here", value: "move", primary: true },
        ],
      });
      if (!answer || answer.choice === "cancel") return;
      mode = answer.choice as "move" | "duplicate";
    } else {
      mode = pref;
    }
  }
  await run(api.stackInsert(sceneId, index, mode));
}

export function addSceneOnTop(sceneId: string) {
  return insertScene(sceneId, project()?.stack.length ?? 0);
}

/** Opens a video's page in the Library's Videos tab. */
export function openVideoInLibrary(id: string) {
  const video = videoById(id);
  ui.libraryTab = "videos";
  remember("libraryTab", "videos");
  Object.assign(ui.library, { smart: "all", category: shelfOfKind(video?.kind), folder: null, search: "", selected: [id], cropping: false });
  showView("library");
}

/**
 * Adds a sound or a video to a scene, as if it had been dropped there: what double-clicking
 * one in the Library does (decision 0067). It goes to the scene open in the editor page, if
 * there is one (decision 0075); otherwise to the top-most enabled scene of the tapestry (the
 * one whose music plays), the quick way to add one mid-session.
 */
export async function addToTargetScene(kind: "sound" | "video", id: string) {
  const name = kind === "sound" ? soundById(id)?.name : videoById(id)?.name;
  if (name === undefined) return;
  // The stack is stored bottom to top, so the top-most enabled entry is the last one.
  const top = [...(project()?.stack ?? [])].reverse().find((e) => e.enabled);
  const target = ui.focus?.kind === "scene" ? ui.focus.id : top?.scene;
  const scene = target ? sceneById(target) : undefined;
  if (!scene) {
    notify(`Turn on a scene in the tapestry first: double-clicking a ${kind} adds it to the top one.`);
    return;
  }
  const add = kind === "sound" ? api.addSoundToScene(scene.id, id) : api.addVideoToScene(scene.id, id);
  // `.then(() => true)`: the command returns nothing, and run() gives undefined on failure.
  if (await run(add.then(() => true))) notify(`Added “${name}” to “${scene.name}”.`);
}

/**
 * Before replacing the tapestry (loading a preset, switching to one scene, clearing): if
 * it isn't saved in a preset, offer to save it first (decision 0017). Resolves false to cancel.
 */
async function okToReplaceTapestry(targetName: string): Promise<boolean> {
  const status = ui.snapshot?.stackStatus;
  if (status !== "modified" && status !== "unsaved") return true;
  if (ui.prefs?.behaviour.replaceUnsavedTapestry === "replace") return true;
  if (onlyOnOffChanged()) return true;
  const answer = await askSaveTapestry(targetName);
  return answer !== "cancel";
}

/**
 * True when the tapestry has the same scenes, in the same order, as its preset (the one it was
 * loaded from, or any preset if it wasn't), and only which ones are on or off differs. Turning
 * scenes on and off is how a tapestry is played, so it isn't worth asking about; adding,
 * removing or reordering scenes is an edit.
 */
function onlyOnOffChanged(): boolean {
  const p = project();
  if (!p) return false;
  const scenes = p.stack.map((e) => e.scene).join("\n");
  const sameScenes = (preset: { stack: { scene: string }[] }) => preset.stack.map((e) => e.scene).join("\n") === scenes;
  const origin = p.stackOrigin ? presetById(p.stackOrigin) : undefined;
  return origin ? sameScenes(origin) : p.stackPresets.some(sameScenes);
}

export async function loadPreset(presetId: string) {
  const preset = presetById(presetId);
  if (!preset) return;
  if (await okToReplaceTapestry(`“${preset.name}”`)) await run(api.presetLoad(presetId));
}

export async function switchTapestryTo(sceneId: string) {
  const scene = sceneById(sceneId);
  if (!scene) return;
  if (await okToReplaceTapestry(`“${scene.name}” on its own`)) await run(api.stackSwitch(sceneId));
}

export async function clearTapestry() {
  if (!project()?.stack.length) return;
  if (!(await okToReplaceTapestry("an empty tapestry"))) return;
  await run(api.stackClear());
}

/** "Save as new preset…": asks for a name (and group), then saves. */
export async function saveTapestryAsPreset() {
  const answer = await askSaveTapestry(null);
  return answer === "saved";
}

export async function updateOriginPreset() {
  const origin = project()?.stackOrigin;
  if (origin) await run(api.presetUpdate(origin));
}

export async function revertToOrigin() {
  const p = project();
  const origin = p?.stackOrigin ? presetById(p.stackOrigin) : undefined;
  if (!origin) return;
  const ok = await confirmAction(
    `Revert to “${origin.name}”?`,
    "The tapestry goes back to the preset as it was saved. Your changes since are lost.",
    "Revert",
    true,
  );
  if (ok) await run(api.presetLoad(origin.id));
}

// ---- Scenes -----------------------------------------------------------------------------------

export async function newScene(group: string | null = null) {
  const name = await askText("New scene", "Name");
  if (!name) return;
  const id = await run(api.createScene(name, group));
  if (id) await focusOn({ kind: "scene", id });
}

export async function duplicateScene(sceneId: string) {
  const id = await run(api.duplicateScene(sceneId));
  if (id) await focusOn({ kind: "scene", id });
}

export async function deleteScene(sceneId: string) {
  const p = project();
  const scene = sceneById(sceneId);
  if (!p || !scene) return;
  const presets = p.stackPresets.filter((pr) => pr.stack.some((e) => e.scene === sceneId));
  const inStack = p.stack.some((e) => e.scene === sceneId);
  const notes = [
    inStack ? "It will be removed from the tapestry." : "",
    presets.length ? `It will be removed from: ${presets.map((x) => x.name).join(", ")}.` : "",
  ].filter(Boolean);

  const ok = await confirmAction(`Delete “${scene.name}”?`, notes.join("\n") || "Undo (Ctrl+Z) brings it back.", "Delete", true);
  if (!ok) return;
  if (ui.focus?.kind === "scene" && ui.focus.id === sceneId) {
    ui.guard = null;
    ui.focus = null;
  }
  await run(api.deleteScene(sceneId));
}

// ---- Presets ----------------------------------------------------------------------------------

export async function renamePreset(presetId: string) {
  const preset = presetById(presetId);
  if (!preset) return;
  const name = await askText("Rename preset", "Name", preset.name);
  if (name) await run(api.presetRename(presetId, name));
}

export async function deletePreset(presetId: string) {
  const preset = presetById(presetId);
  if (!preset) return;
  const ok = await confirmAction(`Delete “${preset.name}”?`, "The scenes in it are kept.", "Delete", true);
  if (!ok) return;
  if (ui.focus?.kind === "preset" && ui.focus.id === presetId) {
    ui.guard = null;
    ui.focus = null;
  }
  await run(api.presetDelete(presetId));
}

// ---- Grimoire folders (decision 0080) ---------------------------------------------------------

/** Asks for a name and creates a folder inside `parent` (null: the top level). Returns its path. */
export async function newGrimoireFolder(parent: string | null = null): Promise<string | null> {
  const name = await askText(parent ? `New folder in “${leafOf(parent)}”` : "New folder", "Name");
  if (!name) return null;
  return (await run(api.folderCreate(parent, name))) ?? null;
}

export async function renameGrimoireFolder(path: string) {
  const name = await askText("Rename folder", "Name", leafOf(path));
  if (name && name !== leafOf(path)) await run(api.folderRename(path, name));
}

export async function deleteGrimoireFolder(path: string) {
  const ok = await confirmAction(
    `Delete the folder “${leafOf(path)}”?`,
    "Its scenes, presets and folders are kept: they move up a level.",
    "Delete folder",
    true,
  );
  if (ok) await run(api.folderDelete(path));
}

/** Asks for a folder name, creates it next to the item's folder, and moves the item there. */
export async function moveToNewFolder(kind: "scene" | "preset", id: string, parent: string | null) {
  const path = await newGrimoireFolder(parent);
  if (!path) return;
  await run(kind === "scene" ? api.sceneSetGroup(id, path) : api.presetSetGroup(id, path));
}

/** The last part of a folder path: the name shown for it. */
export function leafOf(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

// ---- Sounds -----------------------------------------------------------------------------------

/** Opens the system file picker and copies the chosen files into the project. */
export async function addSoundFiles(category: Category, folder: string | null = null) {
  const picked = await open({
    multiple: true,
    title: "Add sounds",
    filters: [{ name: "Audio", extensions: AUDIO_EXTENSIONS }],
  });
  // `open` returns null when cancelled, otherwise an array of paths (because multiple: true).
  if (!picked || picked.length === 0) return;
  await run(api.addSounds(category, picked, folder));
}

/** Duplicates a sound: a copy of its file, with the same settings, next to it in the library
 *  (decision 0043). With `open`, the copy then opens in the Library (from its editor). */
export async function duplicateSound(soundId: string, open = false) {
  const copyId = await run(api.duplicateSound(soundId));
  if (!copyId) return;
  notify(`Duplicated “${soundById(soundId)?.name ?? "the sound"}”.`);
  if (open) await openSoundInLibrary(copyId);
}

/** Removes a sound, asking whether to trash or delete its file (decision 0007). */
export async function removeSound(soundId: string): Promise<boolean> {
  const sound = soundById(soundId);
  if (!sound) return false;
  const usedIn = scenesUsing(soundId).map((s) => s.name);

  const pref = ui.prefs?.behaviour.removeSound ?? "ask";
  if (pref === "trash" && usedIn.length === 0) {
    await run(api.removeSound(soundId, false));
    return true;
  }

  const answer = await ask({
    title: `Remove “${sound.name}”?`,
    message:
      (usedIn.length ? `It's used in: ${usedIn.join(", ")}. It will be removed from them.\n\n` : "") +
      "Its audio file can go to the system trash (you can restore it from there) or be deleted for good. " +
      "Either way, Undo can't bring it back, and what you did before can't be undone any more.",
    choices: [
      { label: "Cancel", value: "cancel" },
      { label: "Delete permanently", value: "delete", danger: true },
      { label: "Move to trash", value: "trash", primary: true },
    ],
  });
  if (answer?.choice === "trash") await run(api.removeSound(soundId, false));
  if (answer?.choice === "delete") await run(api.removeSound(soundId, true));
  return answer?.choice === "trash" || answer?.choice === "delete";
}

/**
 * Moves sounds to another category and/or folder, first warning about scenes they would
 * leave (a music sound turned into an effect leaves the playlists it was in).
 */
export async function moveSounds(soundIds: string[], category: Category, folder: string): Promise<boolean> {
  const p = project();
  if (!p) return false;
  const losing = p.scenes
    .filter((s) =>
      soundIds.some(
        (id) =>
          soundById(id)?.category !== category &&
          ((category !== "music" && s.music?.tracks.includes(id)) ||
            (category !== "ambience" && s.ambience.some((l) => l.sound === id)) ||
            (category !== "effects" && s.effects.includes(id))),
      ),
    )
    .map((s) => s.name);

  if (losing.length > 0) {
    const ok = await confirmAction(
      "Change category?",
      `${soundIds.length === 1 ? "This sound" : "These sounds"} will be removed from: ${losing.join(", ")}.`,
      "Change category",
    );
    if (!ok) return false;
  }
  await run(api.moveSounds(soundIds, category, folder));
  return true;
}

/** Moves a Library folder (with everything in it) into `parent` ("" = the top of its
 *  category). The folder keeps its name; Rust refuses a clash or a move into itself. */
export async function moveFolder(category: Shelf, folder: string, parent: string) {
  const name = folder.split("/").pop()!;
  const to = parent ? `${parent}/${name}` : name;
  if (to === folder) return;
  await run(api.renameFolder(category, folder, to));
  // Keep the moved folder (or a folder inside it) selected at its new place.
  const lib = ui.library;
  if (lib.category === category && lib.folder !== null && (lib.folder === folder || lib.folder.startsWith(`${folder}/`))) {
    lib.folder = to + lib.folder.slice(folder.length);
  }
}

/** Where `folder` can move to: the top of its category and every folder that isn't the folder
 *  itself, inside it, or already its parent. */
export function moveTargets(category: Shelf, folder: string): string[] {
  const parent = folder.split("/").slice(0, -1).join("/");
  const folders = foldersOf(category);
  return ["", ...folders].filter((f) => f !== parent && f !== folder && !f.startsWith(`${folder}/`));
}

/** Whether what's being dragged (`ui.drag`) can be dropped on a Library folder ("" = the shelf
 *  itself): sounds go to audio folders, videos to video folders (of either kind: dropping one
 *  on the other kind changes its type), and a folder into another of its shelf. */
export function folderAcceptsDrop(shelf: Shelf, folder: string): boolean {
  const d = ui.drag;
  if (d?.kind === "sound") return !isVideoShelf(shelf);
  if (d?.kind === "video") return isVideoShelf(shelf);
  return d?.kind === "folder" && d.category === shelf && moveTargets(shelf, d.folder).includes(folder);
}

/** Drops what's being dragged on a Library folder: moves the sound(s), video(s) or folder there.
 *  Shared by the Library tree and the subfolder rows of the Library list. */
export async function dropOnFolder(shelf: Shelf, folder: string) {
  const d = ui.drag;
  if (!d || !folderAcceptsDrop(shelf, folder)) return;
  ui.drag = null;
  if (d.kind === "folder") {
    await moveFolder(shelf, d.folder, folder);
    return;
  }
  if (d.kind !== "sound" && d.kind !== "video") return;
  // Dragging one of several selected items moves the whole selection.
  const selected = ui.library.selected;
  const ids = selected.includes(d.id) ? [...selected] : [d.id];
  if (d.kind === "video") await moveVideos(ids, kindOfShelf(shelf), folder);
  else if (shelf === "music" || shelf === "ambience" || shelf === "effects") await moveSounds(ids, shelf, folder);
}

/** The Library folders of a shelf (an audio category, or the videos). */
export function foldersOf(shelf: Shelf): string[] {
  if (!ui.snapshot) return [];
  if (shelf === "ambienceVideo") return ui.snapshot.videoFolders.ambience;
  if (shelf === "videoEffect") return ui.snapshot.videoFolders.effect;
  return ui.snapshot.folders[shelf];
}

export async function newFolder(category: Shelf, parent: string | null = null) {
  const name = await askText("New folder", "Name");
  if (!name) return;
  await run(api.createFolder(category, parent ? `${parent}/${name}` : name));
}

// ---- Projects ---------------------------------------------------------------------------------

/** Export as a .comilito zip, asking first whether to include the audio (and the videos,
 *  which are asked about separately because they're big; decision 0035). */
export async function exportProject() {
  const p = project();
  if (!p) return;
  const videos = (p.videos?.length ?? 0) > 0;
  const answer = await ask({
    title: "Export project",
    message:
      "With audio: one self-contained file.\nWithout audio: a small file with only the settings; " +
      "on import you'll be asked where the audio is." +
      (videos ? "\nVideos make the file much bigger; without them, they're listed as missing after import." : ""),
    choices: [
      { label: "Cancel", value: "cancel" },
      { label: "Without audio", value: "without" },
      { label: "With audio", value: "with", primary: !videos },
      ...(videos ? [{ label: "With audio and videos", value: "all", primary: true }] : []),
    ],
  });
  if (!answer || answer.choice === "cancel") return;
  const dest = await save({ title: "Export project", defaultPath: `${p.name}.comilito`, filters: COMILITO_FILTER });
  if (dest) await run(api.exportProject(dest, answer.choice !== "without", answer.choice === "all"));
}

export async function importProject() {
  const path = await open({ title: "Import project", filters: COMILITO_FILTER });
  if (typeof path === "string") await run(api.importProject(path));
}

/** A backup is imported like any export, as a new project (the current one is untouched). */
export async function restoreBackup() {
  const folder = await run(api.backupsFolder());
  const path = await open({ title: "Restore a backup (opens as a copy)", defaultPath: folder, filters: COMILITO_FILTER });
  if (typeof path === "string") await run(api.importProject(path));
}

export async function relinkFromFolder() {
  const folder = await open({ title: "Folder to search for the missing audio", directory: true });
  if (typeof folder === "string") await run(api.relinkFromFolder(folder));
}

export async function relinkOne(soundId: string) {
  const name = soundById(soundId)?.name ?? "sound";
  const path = await open({ title: `Locate the audio for “${name}”`, filters: [{ name: "Audio", extensions: AUDIO_EXTENSIONS }] });
  if (typeof path === "string") await run(api.relinkSound(soundId, path));
}

// ---- Previews ---------------------------------------------------------------------------------

/**
 * Stops the preview when the editor it was started in closes, so it doesn't keep playing
 * unseen (TODO.md). With `soundId`, only if that sound is the one previewing: the Library's
 * sound editor is recreated whenever the selection changes, and a preview started from another
 * row should survive that. The mixer bar can stop any preview too.
 */
export function stopPreviewOnLeave(soundId?: string) {
  const playing = ui.snapshot?.playback.preview;
  if (playing && (soundId === undefined || playing === soundId)) run(api.stopPreview());
}

/** The playlist of the music playing now (the music entry of the mix): its track ids, or an
 *  empty list when no music plays. The skip buttons use it (decision 0085). */
export function playingPlaylist(): string[] {
  const snapshot = ui.snapshot;
  const entryId = snapshot?.mix.musicEntry;
  if (!snapshot?.project || !entryId || snapshot.playback.transport === "stopped") return [];
  const entry = snapshot.project.stack.find((e) => e.id === entryId);
  return (entry && sceneById(entry.scene)?.music?.tracks) || [];
}

/** Undo (or redo) the last change, and say what it was, so a change made from the keyboard
 *  doesn't go unnoticed (decision 0092). */
export async function undoOrRedo(redo = false) {
  const done = await run(redo ? api.redo() : api.undo());
  if (done) notify(`${redo ? "Redone" : "Undone"}: ${done}`);
}
