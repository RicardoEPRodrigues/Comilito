// TypeScript versions of the Rust structs the UI receives (src-tauri/src/project.rs,
// mix.rs, audio.rs, state.rs, prefs.rs, themes.rs, downloads.rs, tools.rs, waveform.rs).
// Field names are camelCase because serde renames them.
// If you change a Rust struct, change it here too.

export type Category = "music" | "ambience" | "effects";
export type Transport = "stopped" | "playing" | "paused";
export type StackStatus = "empty" | "saved" | "modified" | "unsaved";

export const CATEGORIES: { id: Category; label: string }[] = [
  { id: "music", label: "Music" },
  { id: "ambience", label: "Ambience" },
  { id: "effects", label: "Effects" },
];


export interface PerCategory<T> {
  music: T;
  ambience: T;
  effects: T;
}

export interface FileInfo {
  path: string;
  size: number;
  modified: string;
  sha256?: string;
  loudness?: Loudness;
}

export interface Loudness {
  /** Integrated loudness, LUFS. */
  lufs: number;
  /** Highest sample, linear (1 = full scale). */
  peak: number;
  /** Length of the file, measured with the loudness. */
  durationMs?: number;
}

export interface Normalization {
  music: boolean;
  ambience: boolean;
  effects: boolean;
  targetLufs: number;
}

export interface TimeRange {
  startMs: number;
  endMs: number;
}

export interface Source {
  url: string;
  title?: string;
  site?: string;
  downloadedAt: string;
  range?: TimeRange;
}

export interface Sound {
  id: string;
  category: Category;
  name: string;
  file: FileInfo;
  // Optional fields are overrides; missing means "use the project default".
  volume?: number;
  loop?: boolean;
  fadeInMs?: number;
  fadeOutMs?: number;
  /** Loudness normalization; missing follows the project's switch for the category. */
  normalize?: boolean;
  tags?: string[];
  /** For an effect (or a video effect): the key that plays it while it's on the pad (decision 0077). */
  hotkey?: string;
  favourite?: boolean;
  /** Never put in a scene's environment: it already has its room (decision 0087). */
  ignoresRoom?: boolean;
  source?: Source;
  lastUsed?: string;
}

/** A video file in the library (decision 0035). Its sound is never played. */
/** Video on this computer (Preferences › Video). */
export interface VideoPrefs {
  enabled: boolean;
  /** Screen name, or null for the main screen. */
  screen: string | null;
  fullscreen: boolean;
  fit: "cover" | "contain";
  crossfadeMs: number;
  /** 720, 1080, 1440, or 0 for the best available. */
  downloadHeight: number;
  convert: "ask" | "always" | "never";
  /** Space pauses the sound only; the video keeps playing. Esc still blanks it. */
  keepPlayingWhenPaused: boolean;
  /** What converts videos (decision 0051): "auto", "cpu", or a GPU encoder's id. */
  encoder: string;
  /** Linux: let NVIDIA's GStreamer decoders play videos (decision 0052); read at start. */
  gpuDecode: boolean;
}

/** A GPU encoder that works on this computer (decision 0051). */
export interface VideoEncoder {
  id: string;
  label: string;
}

export interface Video {
  id: string;
  name: string;
  /** Missing in files from before kinds existed: ambience. */
  kind?: VideoKind;
  /** `path` is under `video/`. */
  file: FileInfo;
  /** Measured in the background with ffprobe; missing until then. */
  info?: VideoInfo;
  tags?: string[];
  /** For an effect (or a video effect): the key that plays it while it's on the pad (decision 0077). */
  hotkey?: string;
  favourite?: boolean;
  /** Its end runs straight into its start: loop without a fade. Missing: crossfade. */
  seamlessLoop?: boolean;
  /** An image (decision 0074): slowly pan and zoom while it shows. Missing: on. */
  panZoom?: boolean;
  /** An image used as a video effect: how long it shows (seconds). Missing: 5. */
  effectSeconds?: number;
  /** A video effect that plays its own sound (decision 0086). Missing: picture only. */
  sound?: boolean;
  /** What the rest of the mix does while that sound plays. Missing: "duckMusic". */
  whileSound?: OthersWhileSound;
  /** The music's level while ducked for it. Missing: the project's duck level. */
  soundDuckLevel?: number;
  source?: Source;
  lastUsed?: string;
}

export interface VideoInfo {
  container: string;
  codec: string;
  width: number;
  height: number;
  durationMs: number;
  /** WebM with VP8, VP9 or AV1: plays in every webview. Others are offered for conversion. */
  playsEverywhere: boolean;
  /** Whether the file has a sound track (decision 0086). Missing: not looked at yet. */
  hasAudio?: boolean;
  /** Its codec, e.g. "opus". */
  audioCodec?: string;
}

export type OthersWhileSound = "nothing" | "duckMusic" | "muteAll";

/** A room sounds can play in (decision 0087). Every value runs from 0 (off) up. */
/** The rooms a sound plays through: its scene's, then the outside rooms of every scene above it
 *  that sets one, bottom to top, which the audio engine folds into one (decisions 0088, 0094). */
export interface Rooms {
  own: string | null;
  outside: string[];
}

/** The muffle cutoffs the environment editor offers, in Hz (as `MUFFLE_RANGE_HZ` in Rust). */
export const MUFFLE_RANGE_HZ = [100, 8000] as const;

export interface Environment {
  id: string;
  name: string;
  /** How much of what's heard is the room's reverb (0–1). */
  reverb: number;
  /** How long the reverb's tail lasts (0–1). */
  size: number;
  /** How soft the surfaces are: high dulls the tail sooner (0–1). */
  damping: number;
  /** How loud the echo's repeats are (0–1). Missing: none. */
  echo?: number;
  /** Muffled above this frequency (Hz). Missing: not muffled. */
  muffleHz?: number;
}

/** A scene's videos. The settings are overrides; missing follows `defaults.video`. */
export interface VideoPlaylist {
  videos: string[];
  shuffle?: boolean;
  /** Minutes before switching to the next video; 0 plays each to its end. */
  switchMinutes?: number;
  /** Coming back to a video: continue where it stopped, or start over. */
  resume?: boolean;
}

export interface VideoDefaults {
  shuffle: boolean;
  switchMinutes: number;
  resume: boolean;
}

export interface Playlist {
  tracks: string[];
  shuffle?: boolean;
}

export interface Layer {
  sound: string;
  volume?: number;
}

export interface Scene {
  id: string;
  name: string;
  group?: string;
  hotkey?: string;
  music: Playlist | null;
  /** For a scene without music: silence the music of the scenes below. */
  blocksMusic?: boolean;
  /** For a scene without ambience: duck the ambience below anyway (decisions 0031, 0076). */
  ducksAll?: boolean;
  /** Mute the music and ambience of every scene below (covers the two switches above). */
  mutesBelow?: boolean;
  ambience: Layer[];
  effects: string[];
  duckLevel?: number;
  transitionMs?: number;
  /** Category volumes while this is the top-most enabled scene; missing: the project's. */
  volumes?: PerCategory<number>;
  /** Missing: the video of the scenes below keeps showing (unless `hidesVideo`). */
  video?: VideoPlaylist;
  /** For a scene without videos: hide the video below (a black screen). */
  hidesVideo?: boolean;
  /** Video ids on the video effects pad. */
  videoEffects?: string[];
  /** While it's the top scene, the room its sounds play in (decision 0087). Missing: none. */
  environment?: string;
  /** The room of the sounds from the scenes below (decision 0088); those of every scene above
   *  a sound add up (decision 0094). Missing: adds nothing. */
  outsideEnvironment?: string;
  /** When it last started playing (RFC 3339; decision 0091). Kept by Rust. */
  lastUsed?: string;
}

export interface StackEntry {
  id: string;
  scene: string;
  enabled: boolean;
}

export interface PresetEntry {
  scene: string;
  enabled: boolean;
}

export interface StackPreset {
  id: string;
  name: string;
  group?: string;
  stack: PresetEntry[];
}

export interface SoundDefaults {
  loop: boolean;
  fadeInMs: number;
  fadeOutMs: number;
  shuffle?: boolean;
}

export interface ProjectDefaults {
  duckLevel: number;
  transitionMs: number;
  soundVolume: number;
  categories: PerCategory<SoundDefaults>;
  normalize: Normalization;
  /** Missing in projects from before videos (decision 0035). */
  video?: VideoDefaults;
  /** Ambience quieter than this (ducked, times the category volume) stops; 0: off (decision 0095). */
  stopBelow: number;
}

export interface BackupSettings {
  intervalMinutes: number;
  keep: number;
  includeAudio: boolean;
  includeVideo?: boolean;
}

export interface Project {
  formatVersion: number;
  /** Unique per project; its backups are filed by it (decision 0058). */
  id?: string;
  name: string;
  masterVolume: number;
  categories: PerCategory<{ volume: number }>;
  sounds: Sound[];
  /** Missing in projects without videos. */
  videos?: Video[];
  scenes: Scene[];
  /** Bottom to top. */
  stack: StackEntry[];
  stackPresets: StackPreset[];
  /** Rooms scenes can put their sounds in (decision 0087). */
  environments: Environment[];
  /** The Grimoire's folders that exist even while empty (decision 0080). */
  grimoireFolders?: string[];
  stackOrigin?: string;
  defaults: ProjectDefaults;
  backups: BackupSettings;
}

export interface TargetMix {
  musicEntry: string | null;
  ambience: Record<string, number>;
  effects: string[];
  layerVolumes: Record<string, number[]>;
  /** The scene whose category volumes play (the top-most enabled one), if any. */
  volumesScene: string | null;
  volumes: PerCategory<number>;
  /** What the video window shows: the top-most enabled scene with videos (null: black). */
  video: VideoTarget | null;
  /** Video effects of the enabled scenes, top scene first. */
  videoEffects: string[];
  /** The room the pad's effects play in: the top scene's environment. */
  environment: string | null;
  /** The rooms the music plays through (decision 0088). */
  musicRooms: Rooms;
  /** Ambience sound id → the rooms it plays through; absent: no room. */
  rooms: Record<string, Rooms>;
  /** The playing video effect's sound, if it keeps one (decision 0086). */
  videoSound: VideoSound | null;
}

export interface VideoSound {
  videoId: string;
  /** The video window's volume for it, 0 to 1 (master × the scene's Ambience volume). */
  volume: number;
  /** How much each category is turned down meanwhile. */
  others: PerCategory<number>;
}

/** A scene's playlist with the inherited settings filled in (decision 0035). */
export interface VideoTarget {
  entryId: string;
  sceneId: string;
  videos: string[];
  shuffle: boolean;
  switchMinutes: number;
  resume: boolean;
}

/** Sent by the video window about once a second, for the bottom bar. */
export interface VideoStatus {
  videoId: string | null;
  sceneId: string | null;
  positionMs: number;
  /** Until the next video, when switching is on and there's more than one. */
  switchInMs: number | null;
  /** The video effect playing over the playlist, if any. */
  effect: string | null;
}

export interface Screen {
  name: string;
  width: number;
  height: number;
  primary: boolean;
}

export interface PlaybackInfo {
  transport: Transport;
  musicSound: string | null;
  playingEffects: string[];
  preview: string | null;
}

/** An audio output to choose from (Preferences › Playback). */
export interface OutputDevice {
  id: string;
  name: string;
}

/** A part of the Library with its own folder: an audio category, or a kind of video. */
export type Shelf = Category | "ambienceVideo" | "videoEffect";

/** What a video is for (decision 0039): ambience videos play in scenes' playlists, video
 *  effects on the video effects pad. */
export type VideoKind = "ambience" | "effect";

export interface Snapshot {
  /** How long the category volumes take to reach `mix.volumes`, for the mixer's sliders. */
  levelsFadeMs: number;
  project: Project | null;
  projectDir: string | null;
  missing: string[];
  mix: TargetMix;
  playback: PlaybackInfo;
  changedOnDisk: boolean;
  hashingRemaining: number;
  analyzingRemaining: number;
  folders: PerCategory<string[]>;
  /** Subfolders of `video/ambience/` and `video/effects/`. */
  videoFolders: { ambience: string[]; effect: string[] };
  videoWindowOpen: boolean;
  /** The video effect playing in the video window. */
  videoEffect: string | null;
  stackStatus: StackStatus;
  /** Every Grimoire folder, as paths ("Barovia/Village"), sorted (decision 0080). */
  /** Ids of the environments every project starts with (decision 0089). */
  builtinEnvironments: string[];
  /** What Undo and Redo would do now ("delete “Storm”"), or null (decision 0092). */
  undo: string | null;
  redo: string | null;
  grimoireFolders: string[];
}

export interface ProjectSummary {
  name: string;
  path: string;
  /** Null when the project file can't be read. */
  scenes: number | null;
  presets: number | null;
  sounds: number | null;
  /** When comilito.json last changed (ISO 8601). */
  modified: string | null;
  /** Opened from outside the projects folder; it stays where it is (decision 0042). */
  elsewhere: boolean;
}

export interface Appearance {
  mode: "system" | "fixed";
  theme: string;
  lightTheme: string;
  darkTheme: string;
  accent: "theme" | "desktop" | "custom";
  customAccent: string;
  capitals: boolean;
  watermark: boolean;
  rules: boolean;
  blackletter: boolean;
  /** Interface scale, 1 = 100% (decision 0048). */
  scale: number;
}

export interface Preferences {
  formatVersion: number;
  projectsFolder: string | null;
  openLastProject: boolean;
  /** The first start's welcome was answered (decision 0096). */
  welcomed: boolean;
  /** Most recent first. Kept by Rust; changes sent from here are ignored. */
  recentProjects: string[];
  /** `outputDevice`: an `OutputDevice` id, or null for the system default. */
  playback: { outputDevice: string | null; pauseFadeMs: number; stopFadeMs: number };
  behaviour: {
    duplicateInStack: "ask" | "move" | "duplicate";
    removeSound: "ask" | "trash";
    unsavedChanges: "ask" | "save" | "discard";
    replaceUnsavedTapestry: "ask" | "replace";
    /** Ask before quitting while downloads, fingerprinting, a backup or a move are running. */
    warnOnQuit: boolean;
    /** At start, offer to add the AppImage to the app menu or update its entry (decision 0065). */
    askAppMenu: boolean;
    /** At start, ask GitHub whether a newer version was released (decision 0066). */
    checkForUpdates: boolean;
  };
  /** `KeyboardEvent.key` values; "" means the shortcut is off. */
  shortcuts: { removeTopScene: string; restartInterface: string; toggleGrimoireWidth: string };
  appearance: Appearance;
  video: VideoPrefs;
  newProjectDefaults: {
    masterVolume: number;
    categories: PerCategory<{ volume: number }>;
    defaults: ProjectDefaults;
    backups: BackupSettings;
  };
}

/** A colour theme (built-in ones live in themes.ts; user ones are saved by Rust). */
export interface Theme {
  id: string;
  name: string;
  dark: boolean;
  colors: Record<string, string>;
  fonts: { display: string; body: string };
  /** Files a user theme brought with it (decision 0025), by their stored name
   *  (`<sha256>.<ext>`); read them with `api.readThemeAsset`. */
  watermark?: string;
  /** Font family → font file, for fonts that come with the theme. */
  fontFiles?: Record<string, string>;
  licences?: string[];
  /** Always use the theme's own accent, whatever the user picked (decision 0050). */
  fixedAccent?: boolean;
}

export interface DesktopAppearance {
  accent: string | null;
  dark: boolean | null;
}

export interface ToolsStatus {
  ytDlp: string | null;
  ffmpeg: boolean;
  /** The installed ffmpeg release ("9.0"); null for a build from before decision 0051. */
  ffmpegVersion: string | null;
  /** After an install or update: what was downloaded (empty: everything was up to date). */
  updated: string[];
  size: number;
}

export interface InstallProgress {
  step: string;
  done: number;
  total: number;
}

export interface Probe {
  kind: "direct" | "page";
  url: string;
  title: string;
  site: string;
  durationMs: number | null;
  thumbnail: string | null;
  size: number | null;
  quality: string | null;
  ext: string;
  /** A direct link to a video file (decision 0035). */
  isVideo: boolean;
  /** For pages: the picture alone at each resolution limit. */
  videoOptions: VideoOption[];
}

export interface VideoOption {
  /** 720, 1080, 1440, or 0 for the best. */
  maxHeight: number;
  height: number;
  codec: string;
  ext: string;
  size: number | null;
  playsEverywhere: boolean;
}

export interface DownloadRequest {
  url: string;
  kind: string;
  title: string;
  site: string;
  ext: string;
  category: Category;
  folder: string;
  name: string;
  range: TimeRange | null;
  /** "Download again" into this existing sound (or video). */
  replace?: string | null;
  /** Download the picture only, as a video, up to this height (0: the best); null: audio. */
  videoHeight?: number | null;
  /** For a video: ambience video or video effect. */
  videoKind?: VideoKind;
  /** For a video effect: download its sound too (decision 0086). */
  videoSound?: boolean;
}

export interface DownloadJob {
  id: string;
  name: string;
  url: string;
  site: string;
  status: "queued" | "running" | "done" | "failed" | "cancelled";
  progress: number;
  message: string | null;
  soundId: string | null;
}

/** A video being converted to WebM (decision 0035). `id` is the video's id. */
export interface ConversionJob {
  id: string;
  name: string;
  /** A trim rather than a plain conversion. */
  trimming: boolean;
  status: "queued" | "running" | "done" | "failed" | "cancelled";
  progress: number;
  message: string | null;
  /** The GPU converting it, or null for the CPU (decision 0051). */
  encoder: string | null;
}

/** Videos that may not play, offered for conversion. "library": asked from a video's page. */
export interface ConvertOffer {
  ids: string[];
  origin: "added" | "folder" | "library";
}

export interface WaveformView {
  durationMs: number;
  startMs: number;
  endMs: number;
  peaks: number[];
}

export interface CutOptions {
  startMs: number;
  endMs: number;
  fadeEdges: boolean;
  exact: boolean;
}

/** The mini player (decision 0049): on, and whether its window stays on top. */
export interface MiniPlayer {
  on: boolean;
  onTop: boolean;
  /** False on Wayland, which doesn't let apps keep a window on top (decision 0069). */
  canStayOnTop: boolean;
}

/** What the desktop's app menu holds for this AppImage (app_menu.rs, decision 0065). */
export interface AppMenuStatus {
  /** unavailable: not an AppImage. missing: not in the menu. current: our entry, up to date.
   *  elsewhere: another tool's entry starts it. moved: our entry starts a file that's gone.
   *  otherCopy: our entry starts another copy. changed: this version writes the entry or icons differently. */
  state: "unavailable" | "missing" | "current" | "elsewhere" | "moved" | "otherCopy" | "changed";
  appimage: string | null;
  pointsAt: string | null;
  otherEntry: string | null;
  applicationsDir: string;
  inApplicationsDir: boolean;
  replacesInApplicationsDir: boolean;
}
