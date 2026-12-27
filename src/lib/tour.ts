// The guided tour (decision 0096): what it says, what it points at and what it waits to see.
// Tour.svelte draws it.
//
// The tour runs on a project of its own, made from the sample, and the app stays fully usable
// under it: each step asks the user to try the real thing, and ticks when they have. Nothing is
// forced, so Next always works.
//
// The steps name the sample's scenes, sounds and hotkeys; keep them in step with sample.rs.

import { tick } from "svelte";
import { api } from "./api";
import { isFolded, toggleFold } from "./grimoire";
import { ask, project, run, savePrefs, setGrimoireShare, showView, ui, type LibraryTab } from "./store.svelte";
import { videoEnabled } from "./video";

export interface TourStep {
  title: string;
  text: string;
  /** Something to do, shown as a task that ticks once `done` has been true. */
  task?: string;
  done?: () => boolean;
  /** The task leads to the next step's part of the app, so doing it moves on by itself. */
  advances?: boolean;
  /** What to highlight, by `data-tour` name. Several are framed together. None: no highlight. */
  target?: string[];
  /** A button to ring, by `data-tour` name, to point out within the highlight or outside it. */
  ring?: string;
  /** Shows the part of the app the step is about. */
  prepare?: () => void | Promise<void>;
  /** Left out when this is false (video turned off in Preferences). */
  when?: () => boolean;
}

// ---- Looking things up in the sample -----------------------------------------------------------

/** The tapestry entry of the scene called `name`. Undefined if it isn't there (or was renamed). */
function entryOf(name: string) {
  const p = project();
  const scene = p?.scenes.find((s) => s.name === name);
  return p?.stack.find((e) => e.scene === scene?.id);
}

/** Selects a sound or video by name in the Library workspace, so its page shows. */
function selectInLibrary(tab: LibraryTab, name: string) {
  const p = project();
  const item = tab === "videos" ? p?.videos?.find((v) => v.name === name) : p?.sounds.find((s) => s.name === name);
  ui.libraryTab = tab;
  Object.assign(ui.library, { smart: "all", category: null, folder: null, search: "", flat: false, cropping: false });
  ui.library.selected = item ? [item.id] : [];
}

const ambush = () => project()?.stackPresets.find((p) => p.name === "Ambush on the road");

/** Every step here wants the default layout: with a wide Grimoire (the user's own, or widened in
 *  "Room to organise") there may be no Effects column to point at. */
async function showTapestry() {
  await showView("tapestry");
  // Set directly, not with setGrimoireShare: that would remember it.
  ui.grimoireShare = null;
}

async function showDrawer() {
  await showTapestry();
  ui.drawerTab = "sounds";
  ui.drawerOpen = true;
}

/** How many sounds the scenes hold between them: it grows when one is added to a scene. */
const soundsInScenes = () =>
  (project()?.scenes ?? []).reduce((n, s) => n + (s.music?.tracks.length ?? 0) + s.ambience.length + s.effects.length, 0);
/** That count when "Add a sound to a scene" was shown. */
let soundsBefore = 0;

/** Shows the tapestry view with a scene or preset of the Grimoire scrolled into sight: in a
 *  small window the last ones aren't. */
async function showInGrimoire(id: string | undefined) {
  await showTapestry();
  // Waits for Svelte to draw the Grimoire, if the Library was showing.
  await tick();
  document.querySelector(`[data-tour="grimoire"] [data-item="${id}"]`)?.scrollIntoView({ block: "nearest" });
}

async function showLibrary(tab: LibraryTab, name: string) {
  await showView("library");
  selectInLibrary(tab, name);
}

// ---- The steps -----------------------------------------------------------------------------------

const STEPS: TourStep[] = [
  {
    title: "The Tapestry",
    text:
      "What your players hear is woven here. Each row is a scene, and higher scenes play over the ones below: " +
      "a tavern at the bottom, a wall between you and it, and rain on top.",
    task: "Press Space to start the sound. Space pauses it too, and Esc stops everything.",
    target: ["tapestry"],
    prepare: showTapestry,
    done: () => ui.snapshot?.playback.transport === "playing",
  },
  {
    title: "Turn scenes on and off",
    text:
      "“Outside the inn” makes everything below it sound as if it came through a wall. Turn it off and you step " +
      "back inside. A scene that's off keeps its place, ready to come back. Ctrl-click anywhere on a scene does " +
      "the same.",
    task: "Untick “Outside the inn”, or press its key, 2.",
    target: ["tapestry"],
    prepare: showTapestry,
    done: () => entryOf("Outside the inn")?.enabled === false,
  },
  {
    title: "Inside a scene",
    text:
      "A scene holds music, ambience layers with their own volumes, effects and videos. It can also have an " +
      "environment, the room it's heard in, and turn down or mute the scenes below it.",
    task: "Click “Rainy night” to open it, and move the rain's volume.",
    target: ["tapestry"],
    prepare: showTapestry,
    done: () => !!document.querySelector('[data-tour="scene-details"]'),
  },
  {
    title: "The Grimoire",
    text:
      "All your scenes live here, in folders. Put one on top of the tapestry and it takes over: battle music " +
      "covers the tavern's, which goes on where it left off once the fight is over.",
    task: "Double-click “Combat”, drag it onto the tapestry, or press 5.",
    target: ["grimoire", "tapestry"],
    prepare: () => showInGrimoire(project()?.scenes.find((s) => s.name === "Combat")?.id),
    done: () => entryOf("Combat")?.enabled === true,
  },
  {
    title: "Presets",
    text:
      "A preset is a whole tapestry, saved to use again. Prepare one for each part of your session. If Comilito " +
      "asks about the current tapestry, choose “Replace without saving”.",
    task: "Double-click the preset “Ambush on the road”.",
    target: ["grimoire", "tapestry"],
    prepare: () => showInGrimoire(ambush()?.id),
    done: () => !!ambush() && project()?.stackOrigin === ambush()?.id,
  },
  {
    title: "Room to organise",
    text:
      "Widen the Grimoire when you want to put your scenes in order. Folders and their contents then show side by " +
      "side: drag scenes and presets onto a folder to move them. The tour narrows it again for the next step.",
    task: "Click the small window button at the Grimoire's top right, or drag its right edge.",
    target: ["grimoire"],
    ring: "grimoire-width",
    prepare: async () => {
      await showTapestry();
      // A folder with scenes in it, not the top level, which holds only the Sample folder.
      ui.grimoire.folder = "Sample/Wilds";
    },
    done: () => ui.grimoireShare !== null,
  },
  {
    title: "Effects",
    text:
      "One-off sounds for the right moment. The effects of every scene in the tapestry gather here. Click one to " +
      "play it, and again to stop it. The letter on a button is its key.",
    task: "Play an effect: “Tolling bell” is U.",
    target: ["effects"],
    prepare: showTapestry,
    done: () => (ui.snapshot?.playback.playingEffects.length ?? 0) > 0,
  },
  {
    title: "The mixer",
    text:
      "Play, stop and skip music from here. Master changes everything. Music, Ambience and Effects belong to the " +
      "top scene, so each scene can have its own balance.",
    target: ["mixer"],
    prepare: showTapestry,
  },
  {
    title: "The Library",
    text:
      "Every sound in the project, always at hand: music, ambience and effects. Search finds them by name or tag.",
    task: "Press ▶ beside a sound to listen to it.",
    target: ["drawer"],
    prepare: showDrawer,
    done: () => !!ui.snapshot?.playback.preview,
  },
  {
    title: "Add a sound to a scene",
    text:
      "Drag a sound onto any scene, or double-click it to add it to the active one, the top scene that's on. " +
      "Everything saves by itself, and Ctrl+Z undoes it.",
    task: "Add “Fireplace” to a scene that doesn't have it, for a campfire.",
    target: ["drawer", "tapestry"],
    prepare: async () => {
      await showDrawer();
      soundsBefore = soundsInScenes();
    },
    done: () => soundsInScenes() > soundsBefore,
  },
  {
    title: "Open the Library",
    text: "The Library also has a page of its own, with room to add sounds, sort them and tune them.",
    task: "Click the Library button in the header.",
    target: ["library-button"],
    prepare: showTapestry,
    done: () => ui.view === "library",
    advances: true,
  },
  {
    title: "Add your own sounds",
    text:
      "This is the Library at full size. Add files from your computer, download from a " +
      "URL, or drop files anywhere on the window. Folders keep them tidy.",
    target: ["library-tree"],
    prepare: () => showLibrary("sounds", "Fireplace"),
  },
  {
    title: "Tune a sound",
    text:
      "Select a sound to change its name, tags, volume, looping and fades, or crop it. Effects can have a key " +
      "here too. The changes apply in every scene that uses it.",
    target: ["library-editor"],
    prepare: () => showLibrary("sounds", "Fireplace"),
  },
  {
    title: "From sounds to videos",
    text: "The Library has a tab for each kind of thing it keeps: sounds, videos and environments.",
    task: "Click the Videos tab, the film strip beside Sounds.",
    target: ["videos-tab"],
    prepare: () => showLibrary("sounds", "Fireplace"),
    done: () => ui.libraryTab === "videos",
    advances: true,
    when: videoEnabled,
  },
  {
    title: "Videos and pictures",
    text:
      "Pictures live here too, and pan slowly when they show. Ambience videos loop while their scene is on. " +
      "Video effects show once, over everything else.",
    target: ["library-editor"],
    prepare: () => showLibrary("videos", "Candle"),
    when: videoEnabled,
  },
  {
    title: "Back to the Tapestry",
    text: "That's the Library. The rest of the tour happens where you'll spend your sessions.",
    task: "Click “Tapestry”, at the top left, to go back.",
    target: ["back"],
    prepare: () => showLibrary("videos", "Candle"),
    done: () => ui.view === "tapestry",
    advances: true,
    when: videoEnabled,
  },
  {
    title: "The video window",
    text:
      "Videos show in a window of their own, for a TV or projector your players can see. It follows the tapestry. " +
      "Drag it to the other screen and press F there for fullscreen.",
    task: "Click Video to open it. The same button closes it.",
    target: ["video"],
    prepare: showTapestry,
    done: () => ui.snapshot?.videoWindowOpen === true,
    when: videoEnabled,
  },
  {
    title: "A sudden vision",
    text:
      "“Haunted abbey” mutes everything below it and brings its own picture, along with a video effect to startle " +
      "your players. Play the effect and look at the video window, which opens by itself if it's closed.",
    task: "Double-click “Haunted abbey” or press 6, then click “The Gate of Hell”.",
    target: ["grimoire", "effects"],
    prepare: () => showInGrimoire(project()?.scenes.find((s) => s.name === "Haunted abbey")?.id),
    done: () => !!ui.snapshot?.videoEffect,
    when: videoEnabled,
  },
  {
    title: "Your turn",
    text:
      "That's the tour. This project is yours to play with, or to delete later. For your own campaign, close it " +
      "and create a new project. During a session, the mini player (in the header) keeps the essentials " +
      "in a small window.",
    prepare: showTapestry,
  },
];

export const tourSteps = (): TourStep[] => STEPS.filter((s) => s.when?.() ?? true);

// ---- Starting and ending --------------------------------------------------------------------------

/** The Grimoire's width and open folder before the tour, which changes them. */
let shareBefore: number | null = null;
let folderBefore = "";
/** Creating the project takes a moment; a second click meanwhile would make a second one. */
let starting = false;

/** Creates the tour's project from the sample, opens it and starts at the first step. */
export async function startTour() {
  if (starting) return;
  starting = true;
  try {
    await api.createTourProject();
    // The new state also comes as an event, which may arrive after this command's answer.
    ui.snapshot = await api.getState();
  } catch (e) {
    await run(Promise.reject(e));
    return;
  } finally {
    starting = false;
  }
  Object.assign(ui.grimoire, { search: "", show: "all", only: null, flat: false });
  // Folders folded in an earlier tour stay folded (they're remembered by name).
  for (const path of ["Sample", "Sample/Tavern", "Sample/Wilds"]) if (isFolded(path)) toggleFold(path);
  shareBefore = ui.grimoireShare;
  folderBefore = ui.grimoire.folder;
  ui.tour = { step: 0 };
}

export function endTour() {
  if (!ui.tour) return;
  ui.tour = null;
  // Saved too: widening it in the tour was remembered, like at any other time.
  setGrimoireShare(shareBefore);
  ui.grimoire.folder = folderBefore;
}

/** The welcome at the first start. Someone who has opened a project before (they updated from a
 *  version without the tour) isn't asked. */
export async function offerTour() {
  if (!ui.prefs || ui.prefs.welcomed || ui.prefs.recentProjects.length > 0 || ui.snapshot?.project) return;
  const answer = await ask({
    title: "Welcome to Comilito",
    message:
      "Music, ambience, effects and videos for your game table, mixed live.\n\n" +
      "Want to look around first? The tour opens a sample project and shows you the main parts in a few minutes. " +
      "It plays sound, so check your volume.\n\n" +
      "You can take it any time with “Take the tour”, under More on this screen.",
    choices: [
      { label: "Skip", value: "skip" },
      { label: "Start the tour", value: "tour", primary: true },
    ],
  });
  if (ui.prefs) await savePrefs({ ...ui.prefs, welcomed: true });
  if (answer?.choice === "tour") await startTour();
}
