//! The project data model: Rust structs that mirror `comilito.json` (docs/save-format.md).
//!
//! serde turns these structs into JSON and back. A few attributes appear throughout:
//! - `#[serde(rename_all = "camelCase")]`: Rust uses `snake_case` field names, JSON uses
//!   `camelCase`, so `fade_in_ms` is written as `fadeInMs`.
//! - `#[serde(default)]`: if the field is missing from the file, use its default
//!   (empty list, `None`...) instead of failing. This keeps older or hand-edited files loadable.
//! - `#[serde(skip_serializing_if = "Option::is_none")]`: don't write the field when it's
//!   `None`. Optional per-sound/per-scene settings are only stored when they override the
//!   project default (docs/preferences.md).
//!
//! `Option<T>` is Rust's "maybe a value": either `Some(value)` or `None`. There is no null in
//! safe Rust, so anything that can be absent says so in its type, and the compiler makes you
//! handle the `None` case.

use serde::{Deserialize, Serialize};

/// The save format version this build writes. See `storage::load_project` for migrations.
pub const FORMAT_VERSION: u32 = 2;

/// The three kinds of sound. Each has its own mixer track and volume.
///
/// A Rust `enum` like this one is a closed set of values, like a C# enum. `match` on it must
/// handle every variant, so adding a fourth category later makes the compiler point at
/// every place that needs updating.
///
/// The `derive` line asks the compiler to generate common behaviour:
/// - `Clone, Copy`: copying a Category is as cheap as copying an int, so it's passed by value.
/// - `PartialEq, Eq, Hash`: allows `==` and using it as a HashMap key.
/// - `Debug`: printable with `{:?}` for logging.
/// - `Serialize, Deserialize` (from serde): converts to and from JSON.
///   `rename_all = "lowercase"` makes `Category::Music` appear as `"music"` in JSON, which is
///   what the frontend sends and what comilito.json uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Music,
    Ambience,
    Effects,
}

impl Category {
    pub const ALL: [Category; 3] = [Category::Music, Category::Ambience, Category::Effects];

    /// Folder name under `audio/`, and the name used in JSON.
    pub fn folder_name(self) -> &'static str {
        // `&'static str` is a string slice that lives for the whole program (a literal baked
        // into the binary), so the caller can keep it as long as it likes.
        match self {
            Category::Music => "music",
            Category::Ambience => "ambience",
            Category::Effects => "effects",
        }
    }
}

/// A part of the Library with its own folder on disk: the three audio categories, and the two
/// kinds of video (decisions 0035 and 0039). Library folders, adding files and opening the
/// folder work the same way for each. In JSON it's the category name, or "ambienceVideo" /
/// "videoEffect", so the frontend can pass a category wherever a shelf is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Shelf {
    #[serde(rename = "music")]
    Music,
    #[serde(rename = "ambience")]
    Ambience,
    #[serde(rename = "effects")]
    Effects,
    #[serde(rename = "ambienceVideo")]
    AmbienceVideo,
    #[serde(rename = "videoEffect")]
    VideoEffect,
}

impl Shelf {
    /// The shelf's folder inside the project, with `/`: "audio/music" or "video/ambience".
    pub fn root(self) -> &'static str {
        match self {
            Shelf::Music => "audio/music",
            Shelf::Ambience => "audio/ambience",
            Shelf::Effects => "audio/effects",
            Shelf::AmbienceVideo => "video/ambience",
            Shelf::VideoEffect => "video/effects",
        }
    }

    /// The kind of video kept on this shelf, or `None` for an audio shelf.
    pub fn video_kind(self) -> Option<VideoKind> {
        match self {
            Shelf::AmbienceVideo => Some(VideoKind::Ambience),
            Shelf::VideoEffect => Some(VideoKind::Effect),
            Shelf::Music | Shelf::Ambience | Shelf::Effects => None,
        }
    }
}

/// What a video is for (decision 0039), like a sound's category: an ambience video goes in a
/// scene's playlist, a video effect on the video effects pad. Each has its own folder,
/// `video/ambience/` and `video/effects/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoKind {
    /// Files made before kinds existed have no `kind`: they're ambience videos.
    #[default]
    Ambience,
    Effect,
}

impl VideoKind {
    pub fn shelf(self) -> Shelf {
        match self {
            VideoKind::Ambience => Shelf::AmbienceVideo,
            VideoKind::Effect => Shelf::VideoEffect,
        }
    }
}

// `From` is Rust's standard conversion trait (like an implicit conversion operator in C#).
// Implementing it also gives `category.into()` for free wherever a `Shelf` is wanted.
impl From<Category> for Shelf {
    fn from(category: Category) -> Self {
        match category {
            Category::Music => Shelf::Music,
            Category::Ambience => Shelf::Ambience,
            Category::Effects => Shelf::Effects,
        }
    }
}

/// The whole contents of `comilito.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub format_version: u32,
    /// Unique to this project, so its backups have a folder of their own even when another
    /// project has the same name (decision 0058). Files from before it have none and get one
    /// the first time they're opened; copies (duplicate, import) get a new one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    pub master_volume: f32,
    pub categories: PerCategory<CategoryMix>,
    #[serde(default)]
    pub sounds: Vec<Sound>,
    /// Video files in the library (decision 0035). Written only when there are some, so
    /// projects without videos look the same as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub videos: Vec<Video>,
    #[serde(default)]
    pub scenes: Vec<Scene>,
    /// Ordered bottom to top.
    #[serde(default)]
    pub stack: Vec<StackEntry>,
    #[serde(default)]
    pub stack_presets: Vec<StackPreset>,
    /// Rooms a scene can put its sounds in (decision 0087). Projects start with the built-in
    /// ones; a file without the field gets them too.
    #[serde(default = "builtin_environments")]
    pub environments: Vec<Environment>,
    /// The Grimoire's folders, shared by scenes and presets (decision 0080). A folder also
    /// exists while a scene or preset names it; this list keeps the ones that are empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grimoire_folders: Vec<String>,
    /// Preset groups from files saved before decision 0080: read, merged into
    /// `grimoire_folders` on load, and no longer written.
    #[serde(default, skip_serializing)]
    pub preset_groups: Vec<String>,
    /// The preset the current stack was loaded from (or last saved to), to show
    /// "From Forest Ambush · modified" and offer Update / Revert (decision 0017).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_origin: Option<String>,
    pub defaults: ProjectDefaults,
    #[serde(default)]
    pub backups: BackupSettings,
}

/// One value per category. Generic over `T` (like a C# generic or C++ template) so the same
/// shape serves the category volumes and the per-category sound defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PerCategory<T> {
    pub music: T,
    pub ambience: T,
    pub effects: T,
}

impl<T> PerCategory<T> {
    pub fn get(&self, category: Category) -> &T {
        match category {
            Category::Music => &self.music,
            Category::Ambience => &self.ambience,
            Category::Effects => &self.effects,
        }
    }

    pub fn get_mut(&mut self, category: Category) -> &mut T {
        match category {
            Category::Music => &mut self.music,
            Category::Ambience => &mut self.ambience,
            Category::Effects => &mut self.effects,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryMix {
    pub volume: f32,
}

/// An audio file in the library, plus its own settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sound {
    pub id: String,
    pub category: Category,
    pub name: String,
    pub file: FileInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f32>,
    // `loop` is a Rust keyword, so the field is called `looping` in Rust and `loop` in JSON.
    #[serde(rename = "loop", default, skip_serializing_if = "Option::is_none")]
    pub looping: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade_in_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade_out_ms: Option<u32>,
    /// Loudness normalization for this sound; missing follows the project's switch for its
    /// category (`defaults.normalize`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normalize: Option<bool>,
    /// Free-form labels for searching ("forest", "combat"), without the `#`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// For an effect: the key that plays it while it's on the effects pad, like clicking its
    /// button (decision 0077). A `KeyboardEvent.key` ("q", "F2").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    /// `skip_serializing_if = "std::ops::Not::not"` means "don't write it when false".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub favourite: bool,
    /// Never put in a scene's environment (decision 0087): for a recording that already has
    /// its room in it, like a cave ambience.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ignores_room: bool,
    /// Where a downloaded sound came from (decision 0019).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// When the sound was last previewed, played on the pad or added to a scene (RFC 3339),
    /// for the Library's "Recent" list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used: Option<String>,
}

/// A video file in the library (decision 0035). Like a `Sound`, without the audio settings.
/// A video's own sound is played only for a video effect that keeps it (decision 0086).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    pub name: String,
    /// Ambience video or video effect (decision 0039). Missing in older files: ambience.
    #[serde(default)]
    pub kind: VideoKind,
    /// `path` is under `video/ambience/` or `video/effects/`. `loudness` is never set for videos.
    pub file: FileInfo,
    /// Measured in the background with ffprobe. `None` until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<VideoInfo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub favourite: bool,
    /// The end runs straight into the start, so the video window jumps back without a fade.
    /// Most videos don't (a cut would show), so missing means false: it crossfades instead.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seamless_loop: bool,
    /// For an image (decision 0074): a slow pan and zoom while it shows, so a still picture
    /// doesn't look frozen. On by default: only written when false.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub pan_zoom: bool,
    /// For an image used as a video effect: how long it shows (seconds). `None`: 5 seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_seconds: Option<f32>,
    /// For a video effect: the key that plays it while it's on the pad (decision 0077).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    /// For a video effect: play the file's own sound (decision 0086). The video window plays
    /// it, at the scene's Ambience volume. Missing means false: picture only, as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sound: bool,
    /// While that sound plays, what happens to the rest of the mix.
    #[serde(default, skip_serializing_if = "OthersWhileSound::is_default")]
    pub while_sound: OthersWhileSound,
    /// The music's level while `while_sound` ducks it. `None`: the project's duck level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound_duck_level: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used: Option<String>,
}

/// A room sounds can be played in (decision 0087): a reverb, an echo and a muffling filter,
/// each from 0 (off) up. The audio engine glides from one to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub id: String,
    pub name: String,
    /// How much of what's heard is the room's reverb, 0 (none) to 1 (only the room).
    pub reverb: f32,
    /// How big the room is: how long the reverb's tail lasts, 0 to 1.
    pub size: f32,
    /// How soft its surfaces are: high values dull the tail sooner (cloth, wood), low ones
    /// keep it bright (stone), 0 to 1.
    pub damping: f32,
    /// How loud the repeats of a distinct echo are, 0 (none) to 1.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub echo: f32,
    /// Muffled, as through a wall or under water: the frequency (Hz) above which sound is cut.
    /// `None`: not muffled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muffle_hz: Option<f32>,
}

fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

/// The lowest and highest muffle cutoffs the editor offers: below 100 Hz almost nothing is
/// left; above 8 kHz it barely muffles.
pub const MUFFLE_RANGE_HZ: (f32, f32) = (100.0, 8000.0);

impl Environment {
    /// A new environment's settings: a medium room, so the first knob turned is heard.
    pub fn new(id: String, name: String) -> Self {
        Self { id, name, reverb: 0.3, size: 0.7, damping: 0.5, echo: 0.0, muffle_hz: None }
    }

    /// The same environment with every setting in range and a name that isn't empty, as sent
    /// from the editor. `self` (not `&self`): it takes the value and hands back a fixed one,
    /// like a C++ function taking an object by value.
    pub fn cleaned(mut self) -> Self {
        let name = self.name.trim();
        self.name = if name.is_empty() { "Environment".into() } else { name.to_string() };
        self.reverb = self.reverb.clamp(0.0, 1.0);
        self.size = self.size.clamp(0.0, 1.0);
        self.damping = self.damping.clamp(0.0, 1.0);
        self.echo = self.echo.clamp(0.0, 1.0);
        self.muffle_hz = self.muffle_hz.map(|hz| hz.clamp(MUFFLE_RANGE_HZ.0, MUFFLE_RANGE_HZ.1));
        self
    }

    /// Several outside rooms heard one after the other (a wall, then a door), folded into one
    /// room, so each sound still needs only one outside stage (decision 0094). Reverb, size,
    /// damping and echo: the strongest of them. Muffling compounds like filters in a row:
    /// `1 / cutoff² = 1 / a² + 1 / b² + ...`, so a wall (500 Hz) and a door (1500 Hz) come to
    /// about 474 Hz, and two walls to about 354 Hz. `None` when there are no rooms.
    pub fn merged(rooms: &[&Environment]) -> Option<Environment> {
        let (first, rest) = rooms.split_first()?;
        if rest.is_empty() {
            return Some((*first).clone());
        }
        let strongest = |value: fn(&Environment) -> f32| rooms.iter().map(|env| value(env)).fold(0.0, f32::max);
        // Sum of 1/f² over the rooms that muffle; rooms that don't add nothing.
        let inverse_squares: f32 = rooms.iter().filter_map(|env| env.muffle_hz).map(|hz| 1.0 / (hz * hz)).sum();
        Some(Environment {
            id: String::new(),
            name: rooms.iter().map(|env| env.name.as_str()).collect::<Vec<_>>().join(" + "),
            reverb: strongest(|env| env.reverb),
            size: strongest(|env| env.size),
            damping: strongest(|env| env.damping),
            echo: strongest(|env| env.echo),
            muffle_hz: (inverse_squares > 0.0).then(|| 1.0 / inverse_squares.sqrt()),
        })
    }
}

/// The environments every project starts with.
pub fn builtin_environments() -> Vec<Environment> {
    let room = |id: &str, name: &str, reverb: f32, size: f32, damping: f32, echo: f32, muffle_hz: Option<f32>| Environment {
        id: id.into(),
        name: name.into(),
        reverb,
        size,
        damping,
        echo,
        muffle_hz,
    };
    // Deliberately strong for now, to hear the differences while the behaviour is tested.
    vec![
        // A big stone room (a church, a temple, a great hall): a long tail.
        room("env-church", "Church", 0.5, 0.9, 0.3, 0.0, None),
        // Open air between cliffs: little room sound, clear echoes.
        room("env-canyon", "Canyon", 0.15, 0.6, 0.5, 0.75, None),
        // Stone corridors and cells: medium, a little echo.
        room("env-dungeon", "Dungeon", 0.45, 0.85, 0.4, 0.2, None),
        // Wet tunnels: dark, echoing, a bit dull.
        room("env-sewer", "Sewer", 0.5, 0.88, 0.6, 0.35, Some(3000.0)),
        // Small, wood and people: a short, dull tail.
        room("env-tavern", "Tavern", 0.25, 0.6, 0.8, 0.0, None),
        // The next room: muffled, a little room sound.
        room("env-wall", "Behind a wall", 0.15, 0.45, 0.9, 0.0, Some(500.0)),
        // Through a closed door: muffled, but less than a wall.
        room("env-door", "Behind a door", 0.2, 0.55, 0.8, 0.0, Some(1500.0)),
        // Very muffled, with a wobbly, washed space.
        room("env-underwater", "Underwater", 0.4, 0.8, 0.9, 0.0, Some(300.0)),
    ]
}

/// What the rest of the mix does while a video effect's sound plays (decision 0086).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OthersWhileSound {
    /// Everything keeps playing as it was.
    Nothing,
    /// The music drops to the duck level.
    #[default]
    DuckMusic,
    /// Music, ambience and effects go silent.
    MuteAll,
}

impl OthersWhileSound {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

// For serde: a `bool` field whose default is `true` (`#[serde(default)]` alone gives `false`),
// written to the file only when it's `false`. Serde takes the functions by name.
fn yes() -> bool {
    true
}
fn is_yes(value: &bool) -> bool {
    *value
}

/// What ffprobe found in a video file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    /// ffprobe's names, e.g. "matroska,webm" and "vp9".
    pub container: String,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub duration_ms: u64,
    /// Whether every webview can play it without extra codecs (WebM with VP8, VP9 or AV1).
    /// The others are offered for conversion.
    pub plays_everywhere: bool,
    /// Whether the file has a sound track (decision 0086). `None`: probed before this was
    /// looked at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_audio: Option<bool>,
    /// The sound track's codec (ffprobe's name, e.g. "opus"), when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
}

/// Provenance of a downloaded sound, so it can be opened or fetched again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The site, e.g. "youtube" or the host name of a direct link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    pub downloaded_at: String,
    /// The part of the original that was downloaded, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<TimeRange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeRange {
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    /// Relative to the project folder, always with `/` separators (also on Windows),
    /// so the file reads the same on every OS.
    pub path: String,
    pub size: u64,
    /// RFC 3339 timestamp of the file's modification time.
    pub modified: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Measured in the background (see loudness.rs). `None` until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loudness: Option<Loudness>,
}

/// How loud a file is, measured once with EBU R128 (the broadcast loudness standard).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Loudness {
    /// Integrated loudness in LUFS (around −14 for pop music, −30 for quiet ambience).
    pub lufs: f32,
    /// Highest sample, linear (1.0 = the loudest a file can be without clipping).
    pub peak: f32,
    /// Length of the file, measured at the same time. Missing in files measured before it
    /// existed; those are measured again in the background.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

impl FileInfo {
    /// Whether the background analysis (loudness and duration) still has to look at this file.
    pub fn needs_analysis(&self) -> bool {
        self.loudness.is_none_or(|l| l.duration_ms.is_none())
    }
}

/// Loudness normalization: which categories are evened out, and to what level.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Normalization {
    pub music: bool,
    pub ambience: bool,
    pub effects: bool,
    pub target_lufs: f32,
}

impl Default for Normalization {
    fn default() -> Self {
        Self {
            music: true,
            ambience: true,
            effects: false,
            target_lufs: -18.0,
        }
    }
}

impl Normalization {
    pub fn applies_to(&self, category: Category) -> bool {
        match category {
            Category::Music => self.music,
            Category::Ambience => self.ambience,
            Category::Effects => self.effects,
        }
    }
}

/// The most normalization may turn a quiet file up. Turning loud files down has no limit.
pub const MAX_NORMALIZATION_BOOST_DB: f32 = 12.0;

/// A saved mix: what plays together. See docs/scenes.md.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    /// `None` (JSON `null`) when the scene has no music, which leaves lower music playing
    /// (unless `blocks_music` is set).
    #[serde(default)]
    pub music: Option<Playlist>,
    /// For a scene without music: silence the music of the scenes below it while it's
    /// enabled, instead of letting it play through. Only written when true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub blocks_music: bool,
    #[serde(default)]
    pub ambience: Vec<Layer>,
    /// For a scene without ambience: duck the ambience below while enabled anyway (a scene
    /// with ambience always does). Lets a music-only scene, say, turn the ambience below
    /// down. Only written when true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ducks_all: bool,
    /// Mute the music and ambience of every scene below while enabled: covers
    /// `blocks_music` and `ducks_all` with a duck level of 0, in one switch. The effects
    /// pad and the video below aren't affected. Only written when true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mutes_below: bool,
    /// Sound ids shown on the effects pad.
    #[serde(default)]
    pub effects: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_level: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_ms: Option<u32>,
    /// Music, ambience and effects volumes while this scene is the top-most enabled one
    /// (decision 0028). `None`: the project's category volumes are used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volumes: Option<PerCategory<f32>>,
    /// The videos shown while this is the top-most enabled scene with videos (decision 0035).
    /// `None` leaves the video of the scenes below showing (unless `hides_video` is set).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoPlaylist>,
    /// For a scene without videos: hide the video of the scenes below (a black screen).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hides_video: bool,
    /// Video ids shown on the video effects pad while this scene is in the tapestry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub video_effects: Vec<String>,
    /// The room its sounds play in while it's the top scene (an environment id, decision
    /// 0087). `None`: no room, whatever the scenes below have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// The room the music and ambience of the scenes below it are heard through, after their
    /// own scene's room: church bells heard from a side room, say (decision 0088). The ones
    /// of every enabled scene above a sound add up (decision 0094). `None` ("keep"): adds
    /// nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_environment: Option<String>,
    /// When the scene last started playing: turned on in the stack, however that happened
    /// (RFC 3339). For the Grimoire's "Scenes used recently" and "Sort by last used"
    /// (decision 0091).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used: Option<String>,
}

/// A scene's videos. The settings are overrides; `None` follows `defaults.video`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoPlaylist {
    pub videos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
    /// Play each video this many minutes before switching to the next; 0 plays it to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_minutes: Option<u32>,
    /// Coming back to a video: continue where it stopped (true) or start it over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    /// Sound ids, played in order (or shuffled).
    pub tracks: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
}

/// One ambience sound in a scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub sound: String,
    /// Volume in this scene. If missing, the sound's own volume is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f32>,
    // Files from before decision 0076 also have a `role` ("foreground", "background" or
    // "supporting"). It no longer means anything: serde skips fields a struct doesn't have
    // (unless the struct asks it not to, with `deny_unknown_fields`), so they still load.
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StackEntry {
    /// Each entry has its own id, so the same scene can be in the stack twice.
    pub id: String,
    pub scene: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StackPreset {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub stack: Vec<PresetEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetEntry {
    pub scene: String,
    pub enabled: bool,
}

/// Project-wide defaults that scenes and sounds inherit (docs/preferences.md).
/// Always written in full, so the project sounds the same on every computer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDefaults {
    pub duck_level: f32,
    pub transition_ms: u32,
    pub sound_volume: f32,
    pub categories: PerCategory<SoundDefaults>,
    /// Added after the first projects were made, so it needs a default when missing.
    #[serde(default)]
    pub normalize: Normalization,
    /// What scene playlists inherit (decision 0035). Missing in older projects.
    #[serde(default)]
    pub video: VideoDefaults,
    /// Ambience quieter than this (its layer volume, ducked by the scenes above, times the
    /// category volume) stops instead of playing unheard, and starts again when it's louder
    /// (decision 0095). 0 turns it off. Missing in older projects: 5%.
    #[serde(default = "default_stop_below")]
    pub stop_below: f32,
}

fn default_stop_below() -> f32 {
    0.05
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoDefaults {
    pub shuffle: bool,
    pub switch_minutes: u32,
    pub resume: bool,
}

impl Default for VideoDefaults {
    fn default() -> Self {
        Self {
            shuffle: false,
            switch_minutes: 10,
            resume: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundDefaults {
    #[serde(rename = "loop")]
    pub looping: bool,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    /// Only meaningful for music.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSettings {
    pub interval_minutes: u32,
    pub keep: u32,
    pub include_audio: bool,
    /// Videos are big, so they're asked about separately from audio (decision 0035).
    #[serde(default)]
    pub include_video: bool,
}

// `impl Default` is how a type says what its "empty" value is. `#[serde(default)]` on a
// field of this type uses it when the field is missing.
impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            interval_minutes: 30,
            keep: 1,
            include_audio: false,
            include_video: false,
        }
    }
}

impl Default for ProjectDefaults {
    /// The starting values from docs/preferences.md.
    fn default() -> Self {
        Self {
            duck_level: 0.3,
            transition_ms: 2500,
            sound_volume: 1.0,
            categories: PerCategory {
                music: SoundDefaults {
                    looping: true,
                    fade_in_ms: 2000,
                    fade_out_ms: 2000,
                    shuffle: Some(false),
                },
                ambience: SoundDefaults {
                    looping: true,
                    fade_in_ms: 1500,
                    fade_out_ms: 1500,
                    shuffle: None,
                },
                effects: SoundDefaults {
                    looping: false,
                    fade_in_ms: 0,
                    fade_out_ms: 0,
                    shuffle: None,
                },
            },
            normalize: Normalization::default(),
            video: VideoDefaults::default(),
            stop_below: default_stop_below(),
        }
    }
}

/// Sound settings with every inherited value filled in. The audio engine only ever sees these.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSound {
    pub volume: f32,
    pub looping: bool,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    /// Loudness normalization gain in decibels, added on top of `volume` (0 when off).
    pub gain_db: f32,
}

impl Project {
    /// A new, empty project using the given defaults.
    pub fn new(name: &str, defaults: ProjectDefaults) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            id: new_id("prj"),
            name: name.to_string(),
            master_volume: 1.0,
            categories: PerCategory {
                music: CategoryMix { volume: 0.8 },
                ambience: CategoryMix { volume: 0.6 },
                effects: CategoryMix { volume: 1.0 },
            },
            sounds: Vec::new(),
            videos: Vec::new(),
            scenes: Vec::new(),
            stack: Vec::new(),
            stack_presets: Vec::new(),
            environments: builtin_environments(),
            grimoire_folders: Vec::new(),
            preset_groups: Vec::new(),
            stack_origin: None,
            defaults,
            backups: BackupSettings::default(),
        }
    }

    pub fn environment(&self, id: &str) -> Option<&Environment> {
        self.environments.iter().find(|e| e.id == id)
    }

    /// Removes an environment, and the scenes using it lose it: no room, or "keep" for the
    /// scenes below.
    pub fn remove_environment(&mut self, id: &str) {
        self.environments.retain(|e| e.id != id);
        for scene in &mut self.scenes {
            if scene.environment.as_deref() == Some(id) {
                scene.environment = None;
            }
            if scene.outside_environment.as_deref() == Some(id) {
                scene.outside_environment = None;
            }
        }
    }

    /// Adds back the built-in environments the project no longer has (by id), as they first
    /// were. Ones still there, edited or not, are left alone. Returns how many came back.
    pub fn restore_builtin_environments(&mut self) -> usize {
        let missing: Vec<Environment> = builtin_environments()
            .into_iter()
            .filter(|b| self.environment(&b.id).is_none())
            .collect();
        let count = missing.len();
        self.environments.extend(missing);
        count
    }

    /// Finds a sound by id. Returns `Option<&Sound>`: a borrowed reference into the
    /// project's list (no copy), or `None` if there's no such sound.
    pub fn sound(&self, id: &str) -> Option<&Sound> {
        self.sounds.iter().find(|s| s.id == id)
    }

    pub fn sound_mut(&mut self, id: &str) -> Option<&mut Sound> {
        self.sounds.iter_mut().find(|s| s.id == id)
    }

    /// The files of every sound and video, with their owner's id. Background jobs that work on
    /// files (fingerprinting) go through both lists the same way.
    pub fn files(&self) -> impl Iterator<Item = (&str, &FileInfo)> {
        self.sounds
            .iter()
            .map(|s| (s.id.as_str(), &s.file))
            .chain(self.videos.iter().map(|v| (v.id.as_str(), &v.file)))
    }

    /// The file of the sound or video with this id.
    pub fn file_mut(&mut self, id: &str) -> Option<&mut FileInfo> {
        if let Some(sound) = self.sounds.iter_mut().find(|s| s.id == id) {
            return Some(&mut sound.file);
        }
        self.videos.iter_mut().find(|v| v.id == id).map(|v| &mut v.file)
    }

    pub fn video(&self, id: &str) -> Option<&Video> {
        self.videos.iter().find(|v| v.id == id)
    }

    pub fn video_mut(&mut self, id: &str) -> Option<&mut Video> {
        self.videos.iter_mut().find(|v| v.id == id)
    }

    /// The scenes that are on in the stack (enabled), each once.
    pub fn enabled_scenes(&self) -> std::collections::HashSet<String> {
        self.stack.iter().filter(|e| e.enabled).map(|e| e.scene.clone()).collect()
    }

    /// Stamps `now` as the last use of every scene that is on in the stack but wasn't in
    /// `before` (the scenes that were on at the previous change): the ones that just started.
    /// Returns the scenes on now, to pass as `before` next time.
    pub fn mark_started_scenes(&mut self, before: &std::collections::HashSet<String>, now: &str) -> std::collections::HashSet<String> {
        let enabled = self.enabled_scenes();
        for scene in &mut self.scenes {
            if enabled.contains(&scene.id) && !before.contains(&scene.id) {
                scene.last_used = Some(now.to_string());
            }
        }
        enabled
    }

    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }

    pub fn preset(&self, id: &str) -> Option<&StackPreset> {
        self.stack_presets.iter().find(|p| p.id == id)
    }

    /// The stack as preset entries (stack entries without their ids).
    pub fn stack_as_preset_entries(&self) -> Vec<PresetEntry> {
        self.stack
            .iter()
            .map(|e| PresetEntry {
                scene: e.scene.clone(),
                enabled: e.enabled,
            })
            .collect()
    }

    /// Where the current stack stands compared with the presets (decision 0017).
    pub fn stack_status(&self) -> StackStatus {
        if self.stack.is_empty() {
            return StackStatus::Empty;
        }
        let current = self.stack_as_preset_entries();
        if let Some(origin) = self.stack_origin.as_deref().and_then(|id| self.preset(id)) {
            return if origin.stack == current {
                StackStatus::Saved
            } else {
                StackStatus::Modified
            };
        }
        // Not loaded from a preset, but it may happen to match one exactly.
        if self.stack_presets.iter().any(|p| p.stack == current) {
            StackStatus::Saved
        } else {
            StackStatus::Unsaved
        }
    }

    /// A sound's settings with project defaults filled in for anything it doesn't set.
    pub fn resolve_sound(&self, sound: &Sound) -> ResolvedSound {
        let d = self.defaults.categories.get(sound.category);
        // `unwrap_or(x)` takes the value out of `Some`, or uses `x` for `None`.
        ResolvedSound {
            volume: sound.volume.unwrap_or(self.defaults.sound_volume),
            looping: sound.looping.unwrap_or(d.looping),
            fade_in_ms: sound.fade_in_ms.unwrap_or(d.fade_in_ms),
            fade_out_ms: sound.fade_out_ms.unwrap_or(d.fade_out_ms),
            gain_db: self.normalization_gain_db(sound),
        }
    }

    /// How many decibels to turn a sound up (positive) or down (negative) so it plays at the
    /// project's target loudness. 0 if normalization is off for it (its own switch, or else
    /// its category's) or it hasn't
    /// been measured yet.
    pub fn normalization_gain_db(&self, sound: &Sound) -> f32 {
        let n = &self.defaults.normalize;
        let Some(loudness) = sound.file.loudness else {
            return 0.0;
        };
        // Silent or near-silent files can't be meaningfully normalized.
        let enabled = sound.normalize.unwrap_or(n.applies_to(sound.category));
        if !enabled || !loudness.lufs.is_finite() || loudness.lufs < -60.0 {
            return 0.0;
        }
        let wanted = n.target_lufs - loudness.lufs;
        // Never boost a file past the point where its loudest sample would clip.
        let headroom = if loudness.peak > 0.0 {
            -20.0 * loudness.peak.log10()
        } else {
            0.0
        };
        if wanted > 0.0 {
            wanted.min(headroom.max(0.0)).min(MAX_NORMALIZATION_BOOST_DB)
        } else {
            wanted
        }
    }

    pub fn scene_duck_level(&self, scene: &Scene) -> f32 {
        scene.duck_level.unwrap_or(self.defaults.duck_level)
    }

    /// The category volumes a scene plays at: its own, or the project's.
    pub fn scene_volumes(&self, scene: &Scene) -> PerCategory<f32> {
        match &scene.volumes {
            Some(v) => v.clone(),
            None => self.default_volumes(),
        }
    }

    /// The project's category volumes: used by scenes without their own, and when no
    /// scene is enabled.
    pub fn default_volumes(&self) -> PerCategory<f32> {
        PerCategory {
            music: self.categories.music.volume,
            ambience: self.categories.ambience.volume,
            effects: self.categories.effects.volume,
        }
    }

    pub fn scene_transition_ms(&self, scene: &Scene) -> u32 {
        scene.transition_ms.unwrap_or(self.defaults.transition_ms)
    }

    pub fn playlist_shuffle(&self, playlist: &Playlist) -> bool {
        playlist
            .shuffle
            .or(self.defaults.categories.music.shuffle)
            .unwrap_or(false)
    }

    /// Takes a sound or a video out of one scene (its playlists, layers and effects pads).
    /// Sound and video ids never clash (`snd-…` and `vid-…`), so one id means one thing.
    pub fn remove_sound_from_scene(&mut self, scene_id: &str, sound_id: &str) {
        if let Some(scene) = self.scenes.iter_mut().find(|s| s.id == scene_id) {
            if let Some(music) = &mut scene.music {
                music.tracks.retain(|t| t != sound_id);
                // An emptied playlist means "no music" (lower music plays again).
                if music.tracks.is_empty() {
                    scene.music = None;
                }
            }
            scene.ambience.retain(|l| l.sound != sound_id);
            scene.effects.retain(|e| e != sound_id);
            if let Some(video) = &mut scene.video {
                video.videos.retain(|v| v != sound_id);
                // Like music: an emptied playlist lets the video of the scenes below show again.
                if video.videos.is_empty() {
                    scene.video = None;
                }
            }
            scene.video_effects.retain(|v| v != sound_id);
        }
    }

    /// Takes a sound out of the scene slots that don't hold `category`: music playlists only
    /// hold music, ambience layers only ambience, effects pads only effects.
    pub fn remove_sound_from_other_slots(&mut self, id: &str, category: Category) {
        for scene in &mut self.scenes {
            if category != Category::Music
                && let Some(music) = &mut scene.music
            {
                music.tracks.retain(|t| t != id);
            }
            if category != Category::Ambience {
                scene.ambience.retain(|l| l.sound != id);
            }
            if category != Category::Effects {
                scene.effects.retain(|e| e != id);
            }
        }
    }

    /// Removes every reference to sounds or scenes that don't exist any more, so the rest
    /// of the code can assume ids always point somewhere. Called after loading (the file
    /// may have been edited by hand) and after deleting things.
    pub fn remove_dangling_references(&mut self) {
        // Collect the valid ids first. We can't look them up in `self.sounds` while also
        // mutating `self.scenes` inside the loop below: the borrow checker forbids holding
        // a shared borrow of `self` and a mutable one at the same time.
        let sound_ids: std::collections::HashSet<String> =
            self.sounds.iter().map(|s| s.id.clone()).collect();
        let scene_ids: std::collections::HashSet<String> =
            self.scenes.iter().map(|s| s.id.clone()).collect();
        let video_ids: std::collections::HashSet<String> =
            self.videos.iter().map(|v| v.id.clone()).collect();

        for scene in &mut self.scenes {
            if let Some(music) = &mut scene.music {
                music.tracks.retain(|id| sound_ids.contains(id));
            }
            scene.ambience.retain(|l| sound_ids.contains(&l.sound));
            scene.effects.retain(|id| sound_ids.contains(id));
            if let Some(video) = &mut scene.video {
                video.videos.retain(|id| video_ids.contains(id));
            }
            scene.video_effects.retain(|id| video_ids.contains(id));
        }
        self.stack.retain(|e| scene_ids.contains(&e.scene));
        for preset in &mut self.stack_presets {
            preset.stack.retain(|e| scene_ids.contains(&e.scene));
        }
        if let Some(origin) = &self.stack_origin
            && self.preset(origin).is_none()
        {
            self.stack_origin = None;
        }
    }
}

impl Sound {
    /// A new library sound with no overrides (everything inherits the project defaults).
    pub fn new(category: Category, name: String, file: FileInfo) -> Self {
        Self {
            id: new_id("snd"),
            category,
            name,
            file,
            volume: None,
            looping: None,
            fade_in_ms: None,
            fade_out_ms: None,
            normalize: None,
            tags: Vec::new(),
            favourite: false,
            ignores_room: false,
            hotkey: None,
            source: None,
            last_used: None,
        }
    }

    /// The Library folder the sound's file is in: the path between `audio/<category>/` and
    /// the file name, e.g. "Barovia" or "Barovia/Castle". Empty for the category's own folder.
    pub fn folder(&self) -> String {
        folder_of_path(&self.file.path)
    }
}

/// See `Sound::folder`. Works on a stored path like `audio/music/Barovia/theme.ogg`.
pub fn folder_of_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    // audio / <category> / folders... / file
    if parts.len() <= 3 {
        return String::new();
    }
    parts[2..parts.len() - 1].join("/")
}

/// How the current stack relates to the saved presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StackStatus {
    Empty,
    /// Matches a preset exactly.
    Saved,
    /// Loaded from a preset (`stack_origin`) and changed since.
    Modified,
    /// Not from a preset and doesn't match one.
    Unsaved,
}

/// A new random id with a short prefix that says what it is, e.g. `snd-3f2a…`.
pub fn new_id(prefix: &str) -> String {
    format!("{prefix}-{}", uuid::Uuid::new_v4().simple())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_outside_rooms_compound_their_muffling_and_keep_the_strongest_rest() {
        let envs = builtin_environments();
        let env = |id: &str| envs.iter().find(|e| e.id == id).unwrap();
        let (wall, door, church) = (env("env-wall"), env("env-door"), env("env-church"));

        assert!(Environment::merged(&[]).is_none());
        assert_eq!(Environment::merged(&[wall]).as_ref(), Some(wall));

        // A wall (500 Hz) then a door (1500 Hz): a little below the wall alone.
        let both = Environment::merged(&[wall, door]).unwrap();
        let hz = both.muffle_hz.unwrap();
        assert!((hz - 474.3).abs() < 1.0, "{hz}");
        assert_eq!(both.reverb, wall.reverb.max(door.reverb));
        // Two walls: well below one.
        let two = Environment::merged(&[wall, wall]).unwrap().muffle_hz.unwrap();
        assert!((two - 353.6).abs() < 1.0, "{two}");
        // A room that doesn't muffle leaves the muffling as it was, but brings its reverb.
        let with_church = Environment::merged(&[church, wall]).unwrap();
        assert!((with_church.muffle_hz.unwrap() - wall.muffle_hz.unwrap()).abs() < 0.1);
        assert_eq!(with_church.reverb, church.reverb);
    }

    #[test]
    fn removing_an_environment_clears_the_scenes_using_it() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        let mut scene: Scene = serde_json::from_value(serde_json::json!({"id": "s1", "name": "Cave"})).unwrap();
        scene.environment = Some("env-dungeon".into());
        scene.outside_environment = Some("env-dungeon".into());
        p.scenes.push(scene);
        p.remove_environment("env-dungeon");
        assert!(p.environment("env-dungeon").is_none());
        assert_eq!(p.scenes[0].environment, None);
        assert_eq!(p.scenes[0].outside_environment, None);
    }

    #[test]
    fn restoring_brings_back_only_missing_built_ins() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        let all = p.environments.len();
        p.environments.retain(|e| e.id != "env-dungeon");
        p.environments.iter_mut().for_each(|e| e.reverb = 0.0);
        assert_eq!(p.restore_builtin_environments(), 1);
        assert_eq!(p.environments.len(), all);
        // The edited ones stay edited.
        assert_eq!(p.environment("env-church").unwrap().reverb, 0.0);
        assert_eq!(p.restore_builtin_environments(), 0);
    }

    #[test]
    fn a_cleaned_environment_is_in_range() {
        let mut env = Environment::new("e".into(), "  ".into());
        env.reverb = 2.0;
        env.echo = -1.0;
        env.muffle_hz = Some(5.0);
        let env = env.cleaned();
        assert_eq!(env.name, "Environment");
        assert_eq!((env.reverb, env.echo, env.muffle_hz), (1.0, 0.0, Some(MUFFLE_RANGE_HZ.0)));
    }

    #[test]
    fn an_effect_hotkey_is_saved_only_when_set() {
        // Decision 0077: an optional field, so files without it load and older apps ignore it.
        let json = r#"{
            "id": "snd-bell", "category": "effects", "name": "Bell", "hotkey": "q",
            "file": { "path": "audio/effects/bell.ogg", "size": 10, "modified": "2026-12-10T10:00:00Z" }
        }"#;
        let mut sound: Sound = serde_json::from_str(json).expect("a sound with a hotkey parses");
        assert_eq!(sound.hotkey.as_deref(), Some("q"));
        assert!(serde_json::to_string(&sound).unwrap().contains("\"hotkey\":\"q\""));

        sound.hotkey = None;
        assert!(!serde_json::to_string(&sound).unwrap().contains("hotkey"), "not written when unset");
    }

    #[test]
    fn removing_a_video_from_a_scene_empties_its_playlist_and_pad() {
        let mut project = Project::new("P", ProjectDefaults::default());
        let mut scene: Scene = serde_json::from_str(r#"{"id":"scn-1","name":"Castle","music":null}"#).unwrap();
        scene.video = Some(VideoPlaylist { videos: vec!["vid-1".into(), "vid-2".into()], ..Default::default() });
        scene.video_effects = vec!["vid-1".into()];
        project.scenes.push(scene);

        project.remove_sound_from_scene("scn-1", "vid-1");
        assert_eq!(project.scenes[0].video.as_ref().unwrap().videos, ["vid-2"]);
        assert!(project.scenes[0].video_effects.is_empty());

        // Like a music playlist, an emptied one goes, so the video below shows again.
        project.remove_sound_from_scene("scn-1", "vid-2");
        assert!(project.scenes[0].video.is_none());
    }

    #[test]
    fn reads_the_documented_example_and_fills_in_missing_fields() {
        // A trimmed version of the example in docs/save-format.md and docs/scenes.md.
        let json = r#"{
            "formatVersion": 1,
            "name": "Curse of Strahd",
            "masterVolume": 0.9,
            "categories": {
                "music": { "volume": 0.8 },
                "ambience": { "volume": 0.6 },
                "effects": { "volume": 1.0 }
            },
            "sounds": [{
                "id": "snd-birds", "category": "ambience", "name": "Birds",
                "file": { "path": "audio/ambience/birds.ogg", "size": 10, "modified": "2026-11-12T15:04:00Z" },
                "volume": 0.5
            }],
            "scenes": [{
                "id": "scn-forest", "name": "Forest", "music": null,
                "ambience": [
                    { "sound": "snd-birds", "volume": 0.8, "role": "background" },
                    { "sound": "snd-wind" }
                ],
                "effects": []
            }],
            "defaults": {
                "duckLevel": 0.3, "transitionMs": 2500, "soundVolume": 1.0,
                "categories": {
                    "music":    { "loop": true,  "fadeInMs": 2000, "fadeOutMs": 2000, "shuffle": false },
                    "ambience": { "loop": true,  "fadeInMs": 1500, "fadeOutMs": 1500 },
                    "effects":  { "loop": false, "fadeInMs": 0,    "fadeOutMs": 0 }
                }
            }
        }"#;

        let project: Project = serde_json::from_str(json).expect("example should parse");

        assert_eq!(project.scenes[0].ambience.len(), 2, "layers with and without the old `role` load");
        assert_eq!(project.scenes[0].ambience[0].volume, Some(0.8));
        assert!(project.stack.is_empty(), "missing `stack` becomes empty");
        assert_eq!(project.backups.keep, 1, "missing `backups` uses defaults");

        let birds = project.resolve_sound(&project.sounds[0]);
        assert_eq!(birds.volume, 0.5, "own value wins");
        assert!(birds.looping, "inherited from ambience defaults");
        assert_eq!(birds.fade_in_ms, 1500);
    }

    #[test]
    fn unset_overrides_are_not_written() {
        let mut project = Project::new("Test", ProjectDefaults::default());
        project.sounds.push(Sound {
            id: "snd-1".into(),
            category: Category::Effects,
            name: "Door".into(),
            file: FileInfo {
                path: "audio/effects/door.ogg".into(),
                size: 1,
                modified: "2026-11-12T15:04:00Z".into(),
                sha256: None,
                loudness: None,
            },
            volume: None,
            looping: Some(true),
            fade_in_ms: None,
            fade_out_ms: None,
            normalize: None,
            tags: Vec::new(),
            favourite: false,
            ignores_room: false,
            hotkey: None,
            source: None,
            last_used: None,
        });

        let json = serde_json::to_string(&project).unwrap();
        assert!(json.contains(r#""loop":true"#));
        assert!(!json.contains("fadeInMs\":null"));
        assert!(!json.contains("sha256"));
        assert!(!json.contains("normalize\":null"));
    }

    fn sound_with_loudness(category: Category, lufs: f32, peak: f32) -> Sound {
        Sound {
            id: "snd".into(),
            category,
            name: "x".into(),
            file: FileInfo {
                path: "audio/x.ogg".into(),
                size: 1,
                modified: String::new(),
                sha256: None,
                loudness: Some(Loudness { lufs, peak, duration_ms: Some(1000) }),
            },
            volume: None,
            looping: None,
            fade_in_ms: None,
            fade_out_ms: None,
            normalize: None,
            tags: Vec::new(),
            favourite: false,
            ignores_room: false,
            hotkey: None,
            source: None,
            last_used: None,
        }
    }

    #[test]
    fn normalization_turns_loud_files_down_and_quiet_files_up() {
        let p = Project::new("Test", ProjectDefaults::default()); // target −18 LUFS
        let loud = sound_with_loudness(Category::Music, -10.0, 1.0);
        let quiet = sound_with_loudness(Category::Ambience, -24.0, 0.25);
        assert_eq!(p.normalization_gain_db(&loud), -8.0);
        assert_eq!(p.normalization_gain_db(&quiet), 6.0);
    }

    #[test]
    fn normalization_never_clips_or_boosts_too_much() {
        let p = Project::new("Test", ProjectDefaults::default());
        // Wants +6 dB, but its peak (0.71 ≈ −3 dBFS) only leaves 3 dB of headroom.
        let peaky = sound_with_loudness(Category::Music, -24.0, 0.7079);
        assert!((p.normalization_gain_db(&peaky) - 3.0).abs() < 0.01);
        // Wants +22 dB; capped.
        let very_quiet = sound_with_loudness(Category::Ambience, -40.0, 0.01);
        assert_eq!(p.normalization_gain_db(&very_quiet), MAX_NORMALIZATION_BOOST_DB);
    }

    #[test]
    fn normalization_respects_the_category_switches() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        let effect = sound_with_loudness(Category::Effects, -10.0, 1.0);
        assert_eq!(p.normalization_gain_db(&effect), 0.0, "effects are off by default");
        p.defaults.normalize.music = false;
        let music = sound_with_loudness(Category::Music, -10.0, 1.0);
        assert_eq!(p.normalization_gain_db(&music), 0.0);
    }

    #[test]
    fn files_cover_sounds_and_videos() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        p.sounds.push(sound_with_loudness(Category::Music, -10.0, 1.0));
        let file = FileInfo {
            path: "video/ambience/gate.webm".into(),
            size: 5,
            modified: String::new(),
            sha256: None,
            loudness: None,
        };
        let video = crate::video::new_video("gate".into(), file, VideoKind::Ambience);
        let video_id = video.id.clone();
        p.videos.push(video);

        assert_eq!(p.files().count(), 2);
        p.file_mut(&video_id).unwrap().sha256 = Some("abc".into());
        assert_eq!(p.video(&video_id).unwrap().file.sha256.as_deref(), Some("abc"));
        assert!(p.file_mut("nothing").is_none());
    }

    #[test]
    fn a_sound_can_override_its_category_switch() {
        let p = Project::new("Test", ProjectDefaults::default());
        let mut effect = sound_with_loudness(Category::Effects, -10.0, 1.0);
        effect.normalize = Some(true);
        assert_eq!(p.normalization_gain_db(&effect), -8.0, "turned on although effects are off");
        let mut music = sound_with_loudness(Category::Music, -10.0, 1.0);
        music.normalize = Some(false);
        assert_eq!(p.normalization_gain_db(&music), 0.0, "turned off although music is on");
    }

    #[test]
    fn deleting_a_sound_removes_it_from_scenes() {
        let mut project = Project::new("Test", ProjectDefaults::default());
        project.scenes.push(Scene {
            id: "scn-1".into(),
            name: "Forest".into(),
            group: None,
            hotkey: None,
            music: Some(Playlist {
                tracks: vec!["gone".into()],
                shuffle: None,
            }),
            ambience: vec![Layer {
                sound: "gone".into(),
                volume: None,
            }],
            effects: vec!["gone".into()],
            duck_level: None,
            transition_ms: None,
        blocks_music: false,
        ducks_all: false,
        mutes_below: false,
        volumes: None,
        video: None,
        hides_video: false,
        video_effects: Vec::new(),
        environment: None,
        outside_environment: None,
        last_used: None,
        });
        project.stack.push(StackEntry {
            id: "stk-1".into(),
            scene: "no-such-scene".into(),
            enabled: true,
        });

        project.remove_dangling_references();

        let scene = &project.scenes[0];
        assert!(scene.music.as_ref().unwrap().tracks.is_empty());
        assert!(scene.ambience.is_empty());
        assert!(scene.effects.is_empty());
        assert!(project.stack.is_empty());
    }

    #[test]
    fn folder_is_the_path_between_category_and_file() {
        assert_eq!(folder_of_path("audio/music/theme.ogg"), "");
        assert_eq!(folder_of_path("audio/music/Barovia/theme.ogg"), "Barovia");
        assert_eq!(folder_of_path("audio/ambience/A/B/rain.ogg"), "A/B");
    }

    #[test]
    fn stack_status_follows_the_origin_preset() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        assert_eq!(p.stack_status(), StackStatus::Empty);
        p.stack.push(StackEntry { id: "e1".into(), scene: "s1".into(), enabled: true });
        assert_eq!(p.stack_status(), StackStatus::Unsaved);

        p.stack_presets.push(StackPreset {
            id: "pre-1".into(),
            name: "P".into(),
            group: None,
            stack: vec![PresetEntry { scene: "s1".into(), enabled: true }],
        });
        assert_eq!(p.stack_status(), StackStatus::Saved, "matches a preset without an origin");

        p.stack_origin = Some("pre-1".into());
        p.stack[0].enabled = false;
        assert_eq!(p.stack_status(), StackStatus::Modified);

        p.stack_presets.clear();
        p.remove_dangling_references();
        assert_eq!(p.stack_origin, None, "a deleted origin preset is forgotten");
    }
    #[test]
    fn only_scenes_that_just_turned_on_are_stamped() {
        let mut p = Project::new("Test", ProjectDefaults::default());
        for id in ["a", "b", "c"] {
            p.scenes.push(serde_json::from_str(&format!(r#"{{"id":"{id}","name":"{id}","music":null}}"#)).unwrap());
        }
        let entry = |id: &str, scene: &str, enabled| StackEntry { id: id.into(), scene: scene.into(), enabled };
        p.stack = vec![entry("e1", "a", true), entry("e2", "b", false)];
        // As when the project was opened: "a" was already playing.
        let before = p.enabled_scenes();

        p.stack.push(entry("e3", "c", true));
        let playing = p.mark_started_scenes(&before, "T1");
        assert_eq!(p.scenes[0].last_used, None, "already on, so not a new start");
        assert_eq!(p.scenes[1].last_used, None, "in the stack but off");
        assert_eq!(p.scenes[2].last_used.as_deref(), Some("T1"));

        p.stack[1].enabled = true;
        let playing = p.mark_started_scenes(&playing, "T2");
        assert_eq!(p.scenes[1].last_used.as_deref(), Some("T2"));
        assert_eq!(p.scenes[2].last_used.as_deref(), Some("T1"), "still on: keeps its start time");

        // Turned off and on again: a new start.
        p.stack[0].enabled = false;
        let playing = p.mark_started_scenes(&playing, "T3");
        p.stack[0].enabled = true;
        p.mark_started_scenes(&playing, "T4");
        assert_eq!(p.scenes[0].last_used.as_deref(), Some("T4"));
    }
}
