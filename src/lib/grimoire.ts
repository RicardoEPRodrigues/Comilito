// The Grimoire (decision 0080): one tree of folders holding scenes and presets, shown in the
// left column (Grimoire.svelte) and the mini player's drawer (MiniScenes.svelte). This file
// builds the tree, applies the search and filter, and holds what both share: the menus and
// what dropping on a folder does.
import {
  ArrowDownAZ,
  ArrowUpToLine,
  Circle,
  ClockArrowDown,
  CircleDashed,
  Copy,
  Film,
  Folder,
  FolderInput,
  FolderPlus,
  FolderUp,
  History,
  Keyboard,
  Layers,
  List,
  Pencil,
  Play,
  Plus,
  Replace,
  TextCursorInput,
  Trash2,
  X,
} from "@lucide/svelte";
import type { Component } from "svelte";
import type { MenuItem } from "../components/ContextMenu.svelte";
import {
  addSceneOnTop,
  deleteGrimoireFolder,
  deletePreset,
  deleteScene,
  duplicateScene,
  loadPreset,
  moveToNewFolder,
  newGrimoireFolder,
  newScene,
  renameGrimoireFolder,
  renamePreset,
  switchTapestryTo,
} from "./actions";
import { api } from "./api";
import { focusOn, remember, run, sceneById, soundById, ui } from "./store.svelte";
import type { Project, Scene, StackPreset } from "./types";
import { videoById, videoEnabled } from "./video";

export interface FolderNode {
  /** "" for the top level. */
  path: string;
  name: string;
  folders: FolderNode[];
  presets: StackPreset[];
  scenes: Scene[];
  /** Scenes and presets in it and in every folder inside it (after filtering). */
  count: number;
}

/** "Session 3" before "Session 10", and case doesn't matter. */
export const byName = (a: string, b: string) => a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" });

export const parentOf = (path: string): string => (path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "");
const leaf = (path: string) => path.slice(path.lastIndexOf("/") + 1);

/** A search and the filter menu's choices: the Grimoire's (`ui.grimoire`), or the mini
 *  player's search. */
export interface Filter {
  search: string;
  show: "all" | "scenes" | "presets";
  only: null | "inTapestry" | "recent" | "inNoPreset" | "withVideo" | "withHotkey";
  /** One list of everything in the open folder and below, without folders. */
  flat: boolean;
  /** Not a filter: the order of the scenes and presets in each folder and list (folders are
   *  always by name). */
  sort: "name" | "lastUsed";
}

/** How far back "Scenes used recently" goes, as the Library's Recent list. */
const RECENT_DAYS = 30;

/** When a scene last started playing, in ms; 0 if never. */
const lastUsed = (scene: Scene | undefined) => (scene?.lastUsed ? Date.parse(scene.lastUsed) || 0 : 0);

/** A preset counts as used when its most recently used scene was. */
const presetLastUsed = (preset: StackPreset) => Math.max(0, ...preset.stack.map((e) => lastUsed(sceneById(e.scene))));

/** Sorts scenes and presets in place: by name, or the most recently used first and the
 *  never-used ones after them, by name. */
function sortItems(g: Filter, presets: StackPreset[], scenes: Scene[]) {
  if (g.sort === "lastUsed") {
    presets.sort((a, b) => presetLastUsed(b) - presetLastUsed(a) || byName(a.name, b.name));
    scenes.sort((a, b) => lastUsed(b) - lastUsed(a) || byName(a.name, b.name));
  } else {
    presets.sort((a, b) => byName(a.name, b.name));
    scenes.sort((a, b) => byName(a.name, b.name));
  }
}

/** Whether the search or the filter menu is hiding anything. Folders with nothing left in
 *  them hide; the rest keep their place and stay folded or open as they were. */
export function filtering(g: Filter = ui.grimoire): boolean {
  return searching(g) || g.show !== "all" || g.only !== null;
}

/** A search lists what it finds from the whole Grimoire, in one list. */
export function searching(g: Filter = ui.grimoire): boolean {
  return g.search.trim() !== "";
}

/** Whether the filter button shows as on: anything but the search is hiding something (the
 *  sort hides nothing). */
export const filterOn = (g: Filter) => g.show !== "all" || g.only !== null || g.flat;

/** The filter menu, for the Grimoire and the mini player. `folder` names where "Ignore
 *  folders" lists from (the open folder; empty for the whole Grimoire). */
export function filterMenu(g: Filter, folder = ""): MenuItem[] {
  const only = (id: NonNullable<Filter["only"]>, label: string, icon: Component): MenuItem => ({
    label,
    icon,
    checked: g.only === id,
    action: () => (g.only = g.only === id ? null : id),
  });
  const show = (id: Filter["show"], label: string, icon: Component): MenuItem => ({
    label,
    icon,
    checked: g.show === id,
    action: () => (g.show = id),
  });
  const sort = (id: Filter["sort"], label: string, icon: Component): MenuItem => ({
    label,
    icon,
    checked: g.sort === id,
    action: () => {
      g.sort = id;
      // The full window's choice is remembered; the mini player's is its own, for now.
      if (g === ui.grimoire) remember("grimoireSort", id);
    },
  });
  const inFolder = folder ? ` (in “${folder.slice(folder.lastIndexOf("/") + 1)}”)` : "";
  return [
    show("all", "Scenes and presets", Folder),
    show("scenes", "Only scenes", Circle),
    show("presets", "Only presets", Layers),
    "separator",
    // Combines with everything above and below: one list of what's left in the open folder
    // and the folders inside it.
    { label: `Ignore folders${inFolder}`, icon: List, checked: g.flat, action: () => (g.flat = !g.flat) },
    "separator",
    only("inTapestry", "Scenes in the tapestry", Play),
    only("recent", "Scenes used recently", History),
    only("inNoPreset", "Scenes in no preset", CircleDashed),
    ...(videoEnabled() ? [only("withVideo", "Scenes with video", Film)] : []),
    only("withHotkey", "Scenes with a hotkey", Keyboard),
    "separator",
    sort("name", "Sort by name", ArrowDownAZ),
    sort("lastUsed", "Sort by last used", ClockArrowDown),
    ...(filtering(g) || g.flat
      ? (["separator", { label: "Show everything", icon: X, action: () => clearFilter(g) }] as MenuItem[])
      : []),
  ];
}

/** Clears the search and the filters; the sort stays as it is. */
export function clearFilter(g: Filter) {
  g.show = "all";
  g.only = null;
  g.flat = false;
  g.search = "";
}

/** Whether a scene passes the search and the filter menu. */
function sceneMatches(p: Project, scene: Scene, g: Filter, query: string): boolean {
  if (g.show === "presets") return false;
  if (g.only === "inTapestry" && !p.stack.some((e) => e.scene === scene.id)) return false;
  if (g.only === "recent" && lastUsed(scene) < Date.now() - RECENT_DAYS * 24 * 3600 * 1000) return false;
  if (g.only === "inNoPreset" && p.stackPresets.some((pr) => pr.stack.some((e) => e.scene === scene.id))) return false;
  if (g.only === "withVideo" && !scene.video?.videos.length && !scene.videoEffects?.length) return false;
  if (g.only === "withHotkey" && !scene.hotkey) return false;
  if (!query) return true;
  if (scene.name.toLowerCase().includes(query)) return true;
  // Also by what's in it: "wolf" finds the scenes with the wolf howl.
  const sounds = [...(scene.music?.tracks ?? []), ...scene.ambience.map((l) => l.sound), ...scene.effects];
  const videos = [...(scene.video?.videos ?? []), ...(scene.videoEffects ?? [])];
  return (
    sounds.some((id) => soundById(id)?.name.toLowerCase().includes(query)) ||
    videos.some((id) => videoById(id)?.name.toLowerCase().includes(query))
  );
}

/** The "Only" filters are about scenes, so they hide presets. */
function presetMatches(preset: StackPreset, g: Filter, query: string): boolean {
  if (g.show === "scenes" || g.only !== null) return false;
  return !query || preset.name.toLowerCase().includes(query);
}

/** The whole tree, filtered. While filtering, folders with nothing left in them are left out. */
export function buildTree(p: Project, folders: string[], g: Filter = ui.grimoire): FolderNode {
  const query = g.search.trim().toLowerCase();
  const nodes = new Map<string, FolderNode>();
  const node = (path: string): FolderNode => {
    let n = nodes.get(path);
    if (!n) {
      n = { path, name: leaf(path), folders: [], presets: [], scenes: [], count: 0 };
      nodes.set(path, n);
      if (path !== "") node(parentOf(path)).folders.push(n);
    }
    return n;
  };
  const root = node("");
  for (const f of folders) node(f);
  for (const s of p.scenes) if (sceneMatches(p, s, g, query)) node(s.group ?? "").scenes.push(s);
  for (const pr of p.stackPresets) if (presetMatches(pr, g, query)) node(pr.group ?? "").presets.push(pr);

  const hide = filtering(g);
  const finish = (n: FolderNode): number => {
    n.count = n.scenes.length + n.presets.length + n.folders.reduce((sum, f) => sum + finish(f), 0);
    if (hide) n.folders = n.folders.filter((f) => f.count > 0);
    n.folders.sort((a, b) => byName(a.name, b.name));
    sortItems(g, n.presets, n.scenes);
    return n.count;
  };
  finish(root);
  return root;
}

/** The node for a path, or null if it's gone (renamed, deleted, filtered out). */
export function findNode(root: FolderNode, path: string): FolderNode | null {
  if (root.path === path) return root;
  for (const f of root.folders) {
    if (path === f.path || path.startsWith(`${f.path}/`)) return findNode(f, path);
  }
  return null;
}

/** Every scene and preset in a node and the folders inside it, in one list (presets first),
 *  in the sort's order: search results, and the filter menu's "Ignore folders". */
export function flatten(n: FolderNode, g: Filter = ui.grimoire): { presets: StackPreset[]; scenes: Scene[] } {
  const presets: StackPreset[] = [];
  const scenes: Scene[] = [];
  const walk = (node: FolderNode) => {
    presets.push(...node.presets);
    scenes.push(...node.scenes);
    node.folders.forEach(walk);
  };
  walk(n);
  sortItems(g, presets, scenes);
  return { presets, scenes };
}

/** Which folder an item is in, for a list without folders: "Castle Ravenloft › Crypts". */
export const folderLabel = (group: string | undefined | null) => (group ? group.replaceAll("/", " › ") : "Top level");

// ---- Folding ----------------------------------------------------------------------------------

const foldKey = (path: string) => `grimoire:${path}`;
export const isFolded = (path: string) => ui.collapsed.includes(foldKey(path));
export function toggleFold(path: string) {
  const key = foldKey(path);
  ui.collapsed = ui.collapsed.includes(key) ? ui.collapsed.filter((c) => c !== key) : [...ui.collapsed, key];
  try {
    localStorage.setItem("comilito.collapsed", JSON.stringify(ui.collapsed));
  } catch {
    // Not remembered this time.
  }
}

// ---- Dragging and dropping ------------------------------------------------------------------------

export function startDrag(e: DragEvent, drag: NonNullable<typeof ui.drag>) {
  ui.drag = drag;
  // Some webviews only start a drag if dataTransfer holds something.
  e.dataTransfer?.setData("text/plain", "id" in drag ? drag.id : "path" in drag ? drag.path : "");
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
}

/** Whether what's being dragged would move by being dropped in this folder ("" = top level). */
export function folderAccepts(p: Project, path: string): boolean {
  const d = ui.drag;
  if (d?.kind === "scene") return (p.scenes.find((s) => s.id === d.id)?.group ?? "") !== path;
  if (d?.kind === "preset") return (p.stackPresets.find((s) => s.id === d.id)?.group ?? "") !== path;
  if (d?.kind === "grimoireFolder") {
    // Not into itself or a folder inside it, nor where it already is.
    return path !== d.path && !path.startsWith(`${d.path}/`) && parentOf(d.path) !== path;
  }
  return false;
}

export function dropOnFolder(p: Project, path: string) {
  const d = ui.drag;
  const accepted = folderAccepts(p, path);
  ui.drag = null;
  if (!d || !accepted) return;
  const to = path || null;
  if (d.kind === "scene") run(api.sceneSetGroup(d.id, to));
  else if (d.kind === "preset") run(api.presetSetGroup(d.id, to));
  else if (d.kind === "grimoireFolder") run(api.folderMove(d.path, to));
}

// ---- Menus ------------------------------------------------------------------------------------

function moveSubmenu(kind: "scene" | "preset", id: string, current: string): MenuItem[] {
  const folders = ui.snapshot?.grimoireFolders ?? [];
  const set = (to: string | null) => run(kind === "scene" ? api.sceneSetGroup(id, to) : api.presetSetGroup(id, to));
  return [
    { label: "Top level", checked: current === "", action: () => set(null) },
    ...folders.map((f) => ({ label: f.replaceAll("/", " › "), checked: current === f, action: () => set(f) })),
    "separator",
    { label: "New folder…", icon: FolderPlus, action: () => moveToNewFolder(kind, id, current || null) },
  ];
}

export function sceneMenu(scene: Scene): MenuItem[] {
  return [
    { label: "Add on top", icon: ArrowUpToLine, action: () => addSceneOnTop(scene.id) },
    { label: "Switch tapestry to this scene", icon: Replace, action: () => switchTapestryTo(scene.id) },
    "separator",
    { label: "Edit", icon: Pencil, action: () => focusOn({ kind: "scene", id: scene.id }) },
    { label: "Duplicate", icon: Copy, action: () => duplicateScene(scene.id) },
    { label: "Move to folder", icon: FolderInput, submenu: moveSubmenu("scene", scene.id, scene.group ?? "") },
    "separator",
    { label: "Delete…", icon: Trash2, danger: true, action: () => deleteScene(scene.id) },
  ];
}

export function presetMenu(p: Project, preset: StackPreset): MenuItem[] {
  return [
    { label: "Load (replace tapestry)", icon: Replace, hint: "double-click", action: () => loadPreset(preset.id) },
    { label: "Add on top of the tapestry", icon: ArrowUpToLine, action: () => run(api.presetInsert(preset.id, p.stack.length)) },
    "separator",
    { label: "Edit", icon: Pencil, action: () => focusOn({ kind: "preset", id: preset.id }) },
    { label: "Rename…", icon: TextCursorInput, action: () => renamePreset(preset.id) },
    { label: "Duplicate", icon: Copy, action: () => run(api.presetDuplicate(preset.id)) },
    { label: "Move to folder", icon: FolderInput, submenu: moveSubmenu("preset", preset.id, preset.group ?? "") },
    "separator",
    { label: "Delete…", icon: Trash2, danger: true, action: () => deletePreset(preset.id) },
  ];
}

export function folderMenu(path: string): MenuItem[] {
  return [
    { label: "New scene here", icon: Plus, action: () => newScene(path) },
    { label: "New folder inside", icon: FolderPlus, action: () => newGrimoireFolder(path) },
    "separator",
    { label: "Rename…", icon: TextCursorInput, action: () => renameGrimoireFolder(path) },
    ...(path.includes("/") ? [{ label: "Move up a level", icon: FolderUp, action: () => run(api.folderMove(path, parentOf(parentOf(path)) || null)) }] : []),
    { label: "Delete folder…", icon: Trash2, danger: true, action: () => deleteGrimoireFolder(path) },
  ];
}
