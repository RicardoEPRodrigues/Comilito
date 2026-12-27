// App-wide UI state, shared by every component.
//
// The `.svelte.ts` extension lets this plain TypeScript module use Svelte's `$state`, so any
// component that reads `ui.snapshot` re-renders when it changes, without passing it down
// through props.
//
// Rust is the source of truth for the project and playback: `ui.snapshot` is replaced
// whole with every `state-changed` event. Everything else here is purely UI state
// (which view is shown, what's being edited or dragged...).

import { emit, listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { replaceRemovedFonts } from "./themes";
import type {
  AppMenuStatus,
  Appearance,
  Category,
  Shelf,
  DesktopAppearance,
  DownloadJob,
  InstallProgress,
  Preferences,
  Project,
  Scene,
  Snapshot,
  Sound,
  StackPreset,
  Theme,
  ToolsStatus,
  ConversionJob,
  ConvertOffer,
  VideoStatus,
  MiniPlayer,
} from "./types";

/** Windows shown over everything (modals). */
export type Editing =
  | { kind: "projectSettings" }
  | { kind: "preferences"; page?: string }
  | { kind: "about" }
  | { kind: "addUrl"; prefill?: UrlPrefill; target?: { category: Shelf; folder: string } }
  | null;

/** "Download again": the URL dialog opens with the original download's settings. */
export interface UrlPrefill {
  url: string;
  name: string;
  /** A video shelf for a video's "Download again". */
  category: Shelf;
  folder: string;
  range: { startMs: number; endMs: number } | null;
  /** The sound whose file the new download replaces. */
  replace: string;
}

/**
 * What the centre panel is editing in place (decisions 0017 and 0018), Unity-prefab style.
 * `from` is the preset a scene was opened from, for the breadcrumbs.
 */
export type Focus =
  | { kind: "scene"; id: string; from?: string }
  | { kind: "preset"; id: string }
  | null;

/** What's being dragged right now. Kept here rather than in the browser's dataTransfer,
 *  which is awkward to read during a drag in some webviews. */
export type Drag =
  | { kind: "scene"; id: string }
  | { kind: "preset"; id: string }
  | { kind: "entry"; id: string }
  | { kind: "sound"; id: string }
  | { kind: "video"; id: string }
  | { kind: "folder"; category: Shelf; folder: string }
  | { kind: "presetEntry"; index: number }
  | { kind: "grimoireFolder"; path: string }
  | null;

/** What the Grimoire's width makes of the window (decision 0080), worked out from the room
 *  everything gets (Workspace.svelte): the default (a tree, with the Effects pad), wider (folders
 *  and cards; the Tapestry stays editable), or so wide the Tapestry becomes a list. */
export type GrimoireMode = "default" | "half" | "wide";

/** The Library workspace's tabs: sounds, videos (decision 0039), environments (0089). */
export type LibraryTab = "sounds" | "videos" | "environments";

export type SmartList = "all" | "images" | "favourites" | "recent" | "unused" | "missing" | "mayNotPlay";

/** A question with buttons (and optionally a text field); see Dialog.svelte. */
export interface Question {
  title: string;
  message?: string;
  input?: { label: string; value: string };
  /** A checkbox under the message; its state comes back as `checked`. */
  checkbox?: { label: string; hint?: string; checked: boolean };
  choices: { label: string; value: string; primary?: boolean; danger?: boolean }[];
  resolve: (answer: { choice: string; text: string; checked: boolean } | null) => void;
}

export interface Notice {
  id: number;
  message: string;
  /** A button that opens a web page. */
  link?: { label: string; url: string };
  /** A button that runs something in the app. */
  action?: { label: string; run: () => void };
}

function remembered<T>(key: string, fallback: T): T {
  try {
    const v = localStorage.getItem(`comilito.${key}`);
    return v === null ? fallback : (JSON.parse(v) as T);
  } catch {
    return fallback;
  }
}

/** Remembers a small UI choice on this computer (drawer open, active tab...). */
export function remember(key: string, value: unknown) {
  try {
    localStorage.setItem(`comilito.${key}`, JSON.stringify(value));
  } catch {
    // Not remembered this time; nothing depends on it.
  }
}

export const ui = $state({
  snapshot: null as Snapshot | null,
  prefs: null as Preferences | null,
  editing: null as Editing,
  focus: null as Focus,
  view: "tapestry" as "tapestry" | "library",
  /** The Grimoire's width as a share of the window's (0.5 = half), once dragged; null = the
   *  default column. Any width works: the layout adapts to it. */
  grimoireShare: remembered<number | null>("grimoireShare", null),
  /** The Effects column's width in px, dragged at its edge (decision 0083); null: the default. */
  effectsWidth: remembered<number | null>("effectsWidth", null),
  /** What that width makes of the layout; set by Workspace.svelte. */
  grimoireMode: "default" as GrimoireMode,
  // Same as `library`: change its fields, never replace the object.
  grimoire: {
    search: "",
    /** The filter menu: everything, only scenes or only presets, narrowed by `only`. */
    show: "all" as "all" | "scenes" | "presets",
    only: null as null | "inTapestry" | "recent" | "inNoPreset" | "withVideo" | "withHotkey",
    /** "Ignore folders": everything in the open folder and the folders inside it that passes
     *  the other filters, in one list. */
    flat: false,
    /** Scenes and presets by name, or the most recently used first (decision 0091). */
    sort: remembered<"name" | "lastUsed">("grimoireSort", "name"),
    /** The open folder ("" = the top level): its contents fill the right side when the
     *  Grimoire is wider, and "Ignore folders" lists what's in it. */
    folder: remembered<string>("grimoireFolder", ""),
    /** The scene or preset last clicked, highlighted. */
    selected: null as string | null,
  },
  drawerOpen: remembered<boolean>("drawerOpen", true),
  /** The Sounds or Videos tab (decision 0039): in the Library workspace, and in the drawer
   *  (remembered separately: one is for organising, the other for dragging into scenes). */
  libraryTab: remembered<LibraryTab>("libraryTab", "sounds"),
  drawerTab: remembered<"sounds" | "videos">("drawerTab", "sounds"),
  /** Height of the open Library drawer in px, once resized; null = the default size. */
  drawerHeight: remembered<number | null>("drawerHeight", null),
  /** The mini player (decision 0049). Also shown, without going on top, when the window is too
   *  narrow for the full layout (see Workspace.svelte). */
  mini: { on: false, onTop: false, canStayOnTop: true } as MiniPlayer,
  miniTab: remembered<"tapestry" | "effects">("miniTab", "tapestry"),
  /** The mini player's drawer with the Grimoire's scenes and presets. */
  miniDrawerOpen: remembered<boolean>("miniDrawerOpen", true),
  /** Its height in px once resized (dragging its top edge); null = half the room. */
  miniDrawerHeight: remembered<number | null>("miniDrawerHeight", null),
  /** Grimoire folders (`grimoire:<path>`) and other headings the user folded away. */
  collapsed: remembered<string[]>("collapsed", []),
  // Components keep a reference to this object (`const lib = ui.library`), so change its
  // fields (or Object.assign) and never replace it: they'd keep editing the old object.
  library: {
    smart: "all" as SmartList,
    category: null as Shelf | null,
    /** null = the whole category; "" = the category folder itself. */
    folder: null as string | null,
    search: "",
    /** "Ignore folders" (decision 0084): a shelf or folder lists everything inside it, its
     *  subfolders' contents included, in one list. */
    flat: false,
    selected: [] as string[],
    cropping: false,
  },
  /** The Library's Environments tab (decision 0089). Change its fields, as with `library`. */
  environments: {
    selected: null as string | null,
    show: "all" as "all" | "used" | "unused",
    search: "",
    /** The sound "Listen with" plays through the environment being edited. */
    listenWith: remembered<string | null>("environmentListenWith", null),
    /** The environment being listened to (see lib/environments.ts). */
    playing: null as string | null,
    /** "Dry": the listen sound plays without the room, to compare. */
    dry: false,
  },
  drag: null as Drag,
  /** While files from outside are dragged over a Library folder or category: which one, as
   *  `category:folder` ("" for the category folder). See FileDropImport.svelte. */
  fileDropTarget: null as string | null,
  /** While the projects folder is being moved (a dialog covers the app). */
  moving: null as null | { doneBytes: number; totalBytes: number; current: string },
  question: null as Question | null,
  notices: [] as Notice[],
  desktop: null as DesktopAppearance | null,
  userThemes: [] as Theme[],
  /** The active theme's own watermark as a blob: URL, or null for the skeletal horse. */
  themeWatermark: null as string | null,
  downloads: [] as DownloadJob[],
  /** Videos being converted to WebM, and a batch offered for conversion (decision 0035). */
  conversions: [] as ConversionJob[],
  /** What the video window last said it's showing (for the bottom bar). */
  videoStatus: null as VideoStatus | null,
  /** Videos play from `file://` URLs (Linux) instead of asset ones (decision 0056). */
  videoFileUrls: false,
  convertOffer: null as ConvertOffer | null,
  /** The app menu entry's state (decision 0065), and whether the offer to add or update it
   *  is showing: "start" when Comilito asked by itself, "preferences" when asked from there. */
  appMenu: null as AppMenuStatus | null,
  appMenuOffer: null as null | "start" | "preferences",
  tools: null as ToolsStatus | null,
  toolsProgress: null as InstallProgress | null,
  /** The guided tour (decision 0096): the step it's on, or null when it isn't running. See
   *  lib/tour.ts and Tour.svelte. */
  tour: null as null | { step: number },
  /** Registered by an in-place editor with unsaved changes; see `leaveFocus`. */
  guard: null as null | (() => Promise<boolean>),
  /** While Preferences is open: the appearance / theme being edited, shown live. */
  previewAppearance: null as null | Appearance,
  previewTheme: null as null | Theme,
  /** Save / Discard of the open in-place editor, shown in the context bar. */
  editorActions: null as null | { dirty: boolean; save: () => void; discard: () => void; saveLabel: string },
});

let nextNoticeId = 1;

/** Shows a message in the corner for a few seconds; `sticky` ones stay until closed. */
/** Shows a notice; returns its id, for `updateNotice` and `dismissNotice`. */
export function notify(
  message: string,
  options: { link?: Notice["link"]; action?: Notice["action"]; sticky?: boolean } = {},
): number {
  const id = nextNoticeId++;
  ui.notices.push({ id, message, link: options.link, action: options.action });
  if (!options.sticky) setTimeout(() => dismissNotice(id), 6000);
  return id;
}

/** Changes a notice's text (e.g. a download's progress), if it's still shown. */
export function updateNotice(id: number, message: string) {
  const notice = ui.notices.find((n) => n.id === id);
  if (notice) notice.message = message;
}

export function dismissNotice(id: number) {
  ui.notices = ui.notices.filter((n) => n.id !== id);
}

/** Runs a command and shows its error, if any, as a notice instead of throwing. */
export async function run<T>(promise: Promise<T>): Promise<T | undefined> {
  try {
    return await promise;
  } catch (err) {
    notify(String(err));
    // Keep a record in the log file ("See logs"). Ignore failures: the log is a bonus.
    api.logMessage("error", String(err)).catch(() => {});
    return undefined;
  }
}

/** "See logs": opens the log of errors and events, the error output log (stderr.log), or the
 *  folder holding both. */
export function openLogs(which: "events" | "errors" | "folder" = "events") {
  return run(api.openLogFile(which));
}

/** Shows a question and waits for the answer (`null` if cancelled). */
export function ask(q: Omit<Question, "resolve">): Promise<{ choice: string; text: string; checked: boolean } | null> {
  return new Promise((resolve) => {
    ui.question = { ...q, resolve };
  });
}

/** Asks for a line of text. Returns `null` if cancelled or left empty. */
export async function askText(title: string, label: string, value = ""): Promise<string | null> {
  const answer = await ask({
    title,
    input: { label, value },
    choices: [
      { label: "Cancel", value: "cancel" },
      { label: "OK", value: "ok", primary: true },
    ],
  });
  if (answer?.choice !== "ok") return null;
  const text = answer.text.trim();
  return text === "" ? null : text;
}

/** Asks for confirmation; resolves true if the user chose `confirm`. */
export async function confirmAction(title: string, message: string, confirm: string, danger = false): Promise<boolean> {
  const answer = await ask({
    title,
    message,
    choices: [
      { label: "Cancel", value: "cancel" },
      { label: confirm, value: "ok", primary: true, danger },
    ],
  });
  return answer?.choice === "ok";
}

/**
 * Leaves the current in-place editor. If it has unsaved changes, its guard asks (or saves or
 * discards, per the preferences). Resolves false if the user chose to keep editing.
 */
export async function leaveFocus(): Promise<boolean> {
  if (ui.guard && !(await ui.guard())) return false;
  ui.guard = null;
  ui.editorActions = null;
  ui.focus = null;
  ui.library.cropping = false;
  return true;
}

/**
 * "Restart the interface" (decision 0044): reloads this window and the video window, which
 * rebuild themselves from Rust's state like at start. Nothing in Rust restarts: the project
 * stays open, sound keeps playing, downloads and conversions carry on. Unsaved changes in an
 * editor are asked about first; anything else only on screen (the Library's selection, an open
 * dialog) is lost.
 */
export async function restartInterface() {
  if (ui.guard && !(await ui.guard())) return;
  await emit("restart-interface").catch(() => {});
  location.reload();
}

/** Turns the mini player on or off (decision 0049). `resize` (the buttons) shrinks the window
 *  or puts it back; without it (the window was resized by hand) only the layout changes.
 *  An in-place editor is left first (it may ask about unsaved changes), and the Library
 *  workspace closed: the mini player has neither. */
export async function setMiniPlayer(on: boolean, resize = true) {
  if (on && !(await leaveFocus())) return;
  if (on) ui.view = "tapestry";
  const mini = await run(api.setMiniPlayer(on, resize));
  if (mini) ui.mini = mini;
}

export async function setMiniOnTop(onTop: boolean) {
  const mini = await run(api.setMiniOnTop(onTop));
  if (mini) ui.mini = mini;
}

/** Sets the Grimoire's width as a share of the window's (null: the default) and remembers it. */
export function setGrimoireShare(share: number | null) {
  ui.grimoireShare = share;
  remember("grimoireShare", share);
}

export function setEffectsWidth(width: number | null) {
  ui.effectsWidth = width;
  remember("effectsWidth", width);
}

/** The width toggle (and its shortcut): any wider width goes back to the default, and the
 *  default opens to half the window. */
export function toggleGrimoireWidth() {
  setGrimoireShare(ui.grimoireMode === "default" ? 0.5 : null);
}

/** Opens something in the centre panel, after leaving whatever was open. */
export async function focusOn(focus: Focus) {
  if (!(await leaveFocus())) return;
  ui.view = "tapestry";
  ui.focus = focus;
}

/** Switches between the Tapestry and the Library workspace. */
export async function showView(view: "tapestry" | "library") {
  if (!(await leaveFocus())) return;
  ui.view = view;
}

/** Opens a sound in the Library workspace's editor. */
export async function openSoundInLibrary(soundId: string) {
  if (!(await leaveFocus())) return;
  const sound = soundById(soundId);
  ui.view = "library";
  ui.libraryTab = "sounds";
  remember("libraryTab", "sounds");
  if (sound) {
    ui.library.smart = "all";
    ui.library.category = sound.category;
    ui.library.folder = folderOf(sound);
  }
  ui.library.selected = [soundId];
}

export async function refreshUserThemes() {
  ui.userThemes = ((await run(api.listUserThemes())) ?? []).map(replaceRemovedFonts);
}

export async function refreshTools() {
  ui.tools = (await run(api.toolsStatus())) ?? null;
}

export async function init() {
  // Subscribe before fetching, so no event can slip between the two.
  await listen<Snapshot>("state-changed", (e) => {
    ui.snapshot = e.payload;
  });
  await listen<string>("notice", (e) => notify(e.payload));
  await listen<DesktopAppearance>("desktop-appearance", (e) => {
    ui.desktop = e.payload;
  });
  await listen<DownloadJob[]>("downloads-changed", (e) => {
    ui.downloads = e.payload;
  });
  await listen<ConversionJob[]>("conversions-changed", (e) => {
    ui.conversions = e.payload;
  });
  await listen<VideoStatus>("video-status", (e) => {
    ui.videoStatus = e.payload;
  });
  // Settings changed from the video window (its screen or fullscreen).
  await listen<Preferences>("preferences-changed", (e) => {
    ui.prefs = e.payload;
  });
  await listen<ConvertOffer>("convert-offer", (e) => {
    // A second batch while the dialog is open joins the first.
    const open = ui.convertOffer;
    ui.convertOffer = open ? { ...open, ids: [...new Set([...open.ids, ...e.payload.ids])] } : e.payload;
  });
  await listen<{ doneBytes: number; totalBytes: number; current: string }>("projects-move-progress", (e) => {
    ui.moving = e.payload;
  });
  await listen<InstallProgress>("tools-progress", (e) => {
    ui.toolsProgress = e.payload;
  });
  // Closing the window while work is running: Rust holds the close back and lists the work.
  await listen<string[]>("quit-requested", async (e) => {
    const answer = await ask({
      title: "Quit while busy?",
      message: `Comilito is still working:\n\n${e.payload.map((w) => `• ${w}`).join("\n")}`,
      choices: [
        { label: "Keep running", value: "stay", primary: true },
        { label: "Quit anyway", value: "quit", danger: true },
      ],
    });
    if (answer?.choice === "quit") await run(api.confirmQuit());
  });
  // Before the first snapshot: videos shown at start need to know how to load (decision 0056).
  ui.videoFileUrls = await api.videoFileUrls();
  const [snapshot, prefs, desktop, downloads, conversions] = await Promise.all([
    api.getState(),
    api.getPreferences(),
    api.desktopAppearance(),
    api.listDownloads(),
    api.listConversions(),
  ]);
  ui.conversions = conversions;
  ui.snapshot = snapshot;
  ui.prefs = prefs;
  ui.desktop = desktop;
  ui.downloads = downloads;
  // Left on when the app last quit: it starts in the mini player again.
  ui.mini = await api.miniPlayer().catch(() => ({ on: false, onTop: false, canStayOnTop: true }));
  await refreshUserThemes();
}

/** Moves every project and the backups to `to` (decision 0023). Rust does it on a background
 *  thread; this resolves with how many folders moved when it ends, or rejects with the reason.
 *  `ui.moving` drives the progress dialog meanwhile. */
export async function moveProjects(to: string): Promise<number> {
  // Listen before starting, so the end can't slip past.
  // In an object, because TypeScript can't see the assignment inside the callback.
  const sub: { stop?: () => void } = {};
  const finished = new Promise<number>((resolve, reject) => {
    listen<{ moved: number | null; error: string | null }>("projects-moved", (e) => {
      sub.stop?.();
      ui.moving = null;
      if (e.payload.moved !== null && !e.payload.error) resolve(e.payload.moved);
      else reject(e.payload.error ?? "the move failed");
    }).then((u) => (sub.stop = u));
  });
  try {
    ui.moving = { doneBytes: 0, totalBytes: 0, current: "" };
    await api.moveProjectsFolder(to);
  } catch (e) {
    // Refused before anything moved (a name clash, for example).
    ui.moving = null;
    sub.stop?.();
    throw e;
  }
  const moved = await finished;
  // Rust saved the new folder and the recent list; keep the local copy in step.
  const prefs = await api.getPreferences();
  if (ui.prefs) ui.prefs = { ...ui.prefs, projectsFolder: prefs.projectsFolder, recentProjects: prefs.recentProjects };
  return moved;
}

/** Saves preferences and keeps the local copy in step. */
export async function savePrefs(prefs: Preferences) {
  ui.prefs = prefs;
  await run(api.setPreferences($state.snapshot(prefs)));
}

// Small lookups used all over the UI.

export function project(): Project | null {
  return ui.snapshot?.project ?? null;
}

export function soundById(id: string): Sound | undefined {
  return project()?.sounds.find((s) => s.id === id);
}

export function sceneById(id: string): Scene | undefined {
  return project()?.scenes.find((s) => s.id === id);
}

export function presetById(id: string): StackPreset | undefined {
  return project()?.stackPresets.find((p) => p.id === id);
}

/** The Library folder of a sound: the path between `audio/<category>/` and the file. */
export function folderOf(sound: Sound): string {
  const parts = sound.file.path.split("/");
  return parts.length <= 3 ? "" : parts.slice(2, -1).join("/");
}

export function percent(v: number): string {
  return `${Math.round(v * 100)}%`;
}

export function formatDuration(ms: number): string {
  const total = Math.max(0, Math.round(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${m}:${String(s).padStart(2, "0")}`;
}

/** A sound's length, if it has been measured (see loudness.rs). */
export function durationOf(sound: Sound): number | null {
  return sound.file.loudness?.durationMs ?? null;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

/** Scenes using a sound, and how. */
export function scenesUsing(soundId: string): Scene[] {
  return (
    project()?.scenes.filter(
      (s) => s.music?.tracks.includes(soundId) || s.ambience.some((l) => l.sound === soundId) || s.effects.includes(soundId),
    ) ?? []
  );
}
