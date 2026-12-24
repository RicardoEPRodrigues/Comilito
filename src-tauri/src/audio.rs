//! The audio engine: a wrapper around kira that knows how to fade from what's playing now
//! to a new target mix (see mix.rs), plus effects, previews and the transport
//! (play / pause / stop).
//!
//! Signal flow:
//!
//! ```text
//! sound ─> room ─┐
//! sound ──────────┴─> Music track ────┐
//! sound ─> room ─┐                    │
//! sound ──────────┴─> Ambience track ─┼─> main track (master volume) ─> speakers
//! sound ─> room ─┐                    │
//! sound ──────────┴─> Effects track ──┘
//!                     previews ───────┘  (straight to main, so they're heard even while paused)
//! ```
//!
//! Each playing sound has its own "room" (decisions 0087, 0088): a sub-track of its category
//! track in two stages (each a filter, an echo and a reverb): the room of the scene the sound
//! comes from, then the outside rooms it's heard through folded into one (decision 0094), as the mix gives them
//! (mix.rs). Sounds that ignore rooms go straight to the category track. Being
//! inside the category track, a room's sound follows the category volume too.
//!
//! Volumes are linear multipliers from 0.0 (silent) to 1.0 (full), as in comilito.json.
//! kira wants decibels, so they're converted only when handed to kira.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween,
    // kira plays through `cpal` and re-exports it, so the device list comes from the same
    // version kira uses. `traits` brings the methods (`output_devices`, `id`...) into scope:
    // in Rust a trait's methods can only be called where the trait is imported.
    backend::cpal::{
        CpalBackendSettings,
        cpal::{
            self,
            traits::{DeviceTrait, HostTrait},
        },
    },
    Mix,
    effect::{
        delay::{DelayBuilder, DelayHandle},
        filter::{FilterBuilder, FilterHandle},
        reverb::{ReverbBuilder, ReverbHandle},
    },
    sound::{
        FromFileError, PlaybackState,
        static_sound::{StaticSoundData, StaticSoundHandle},
        streaming::{StreamingSoundData, StreamingSoundHandle},
    },
    track::{TrackBuilder, TrackHandle},
};
use serde::Serialize;

use crate::{
    mix::{Rooms, TargetMix},
    project::{Category, Environment, Project, Sound},
    storage,
};

/// Volume changes are smoothed over this time. Jumping instantly makes a slider drag
/// sound like small clicks ("zipper noise").
pub const VOLUME_SMOOTHING: Duration = Duration::from_millis(50);

/// The echo's delay: kira fixes it when the effect is made, so every environment's echo
/// repeats at this rate (a cave or a big hall; a canyon would be slower).
const ECHO_TIME: Duration = Duration::from_millis(260);
/// The echo's starting feedback; each environment sets its own (see `Room::set`).
const ECHO_FEEDBACK: Decibels = Decibels(-14.0);
/// The echo's wet/dry mix at full echo: higher would make the direct sound too quiet.
const ECHO_MAX_MIX: f32 = 0.6;
/// The muffling filter's cutoff when an environment doesn't muffle: above hearing.
const OPEN_CUTOFF_HZ: f64 = 20_000.0;
/// A reverb's feedback at 1.0 never dies away; environments stop short of it.
const MAX_ROOM_SIZE: f32 = 0.985;
/// Changing room never jumps, even when the scene's transition is instant.
const MIN_ROOM_GLIDE: Duration = Duration::from_millis(500);
/// How fast the environment editor's preview follows a knob: quick, yet without clicks.
const PREVIEW_ROOM_GLIDE: Duration = Duration::from_millis(80);

/// How long skipping to another music track crossfades: quick, but without a click.
const SKIP_FADE: Duration = Duration::from_millis(400);
/// "Previous" further into a track than this starts it again instead, as music players do.
const RESTART_AFTER_SECS: f64 = 3.0;

/// An audio output the user can choose (Preferences › Playback, decision 0032).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDevice {
    /// Stable across runs, e.g. `pulseaudio:alsa_output.usb-…analog-stereo`; saved in the
    /// preferences.
    pub id: String,
    /// What the desktop calls it, e.g. "Razer Barracuda X 2.4 Analog Stereo".
    pub name: String,
}

/// The outputs available now, and which one the system uses by default.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDevices {
    pub devices: Vec<OutputDevice>,
    pub default_id: Option<String>,
}

fn describe(device: &cpal::Device) -> Option<OutputDevice> {
    let id = device.id().ok()?.to_string();
    let name = device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| id.clone());
    Some(OutputDevice { id, name })
}

/// Lists the outputs through the same host kira uses (on Linux, the PulseAudio protocol that
/// PipeWire also speaks, so these are the outputs the desktop's sound settings show).
pub fn output_devices() -> OutputDevices {
    let host = cpal::default_host();
    let devices = host
        .output_devices()
        .map(|list| list.filter_map(|d| describe(&d)).collect())
        .unwrap_or_default();
    let default_id = host.default_output_device().and_then(|d| describe(&d)).map(|d| d.id);
    OutputDevices { devices, default_id }
}

/// The output to use when none is chosen. On Linux that's ALSA's "default", which PipeWire or
/// PulseAudio route to the desktop's default output (and move along when it changes), exactly
/// as before outputs could be chosen; the stream keeps its usual name in the desktop's volume
/// mixer. Elsewhere `None` lets kira use the system default.
///
/// (With cpal's PulseAudio host compiled in, kira would otherwise open the default through it,
/// and that host names every stream "cpal-pulseaudio-<process id>", so the desktop couldn't
/// remember Comilito's volume between runs.)
fn system_default_output() -> Option<cpal::Device> {
    #[cfg(target_os = "linux")]
    {
        cpal::host_from_id(cpal::HostId::Alsa).ok()?.default_output_device()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Buffer size (frames) for outputs opened through cpal's PulseAudio host. Left to its
/// default, that host buffers about 2 seconds, so every sound started 2 s late. 512 frames
/// measured about 43 ms here, the same as the ALSA path (decision 0032).
const PULSE_BUFFER_FRAMES: u32 = 512;

/// The stream settings for an output: the device's own, except for a PulseAudio output,
/// which gets a short buffer (see `PULSE_BUFFER_FRAMES`).
fn stream_config(device: &cpal::Device) -> Option<cpal::StreamConfig> {
    let id = device.id().ok()?;
    if id.to_string().starts_with("pulseaudio:") {
        let mut config = device.default_output_config().ok()?.config();
        config.buffer_size = cpal::BufferSize::Fixed(PULSE_BUFFER_FRAMES);
        Some(config)
    } else {
        None
    }
}

/// Finds an output by the id saved in the preferences, if it's connected now.
fn find_output(id: &str) -> Option<cpal::Device> {
    cpal::default_host()
        .output_devices()
        .ok()?
        .find(|d| d.id().is_ok_and(|device_id| device_id.to_string() == id))
}

/// kira's handle type for a sound streamed from a file. A type alias is just a shorter name.
type Stream = StreamingSoundHandle<FromFileError>;

/// Play / pause / stop state of the whole scene mix (effects and previews aren't affected).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    /// Nothing from the stack plays. Opening a project starts here; Space starts the mix.
    Stopped,
    Playing,
    /// Music and ambience are frozen in place; Space resumes them.
    Paused,
}

/// What's audible right now, for the UI.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackInfo {
    pub transport: Transport,
    /// The sound id of the music track currently playing, if any.
    pub music_sound: Option<String>,
    /// Sound ids of effects that are currently playing (shown highlighted on the pad).
    pub playing_effects: Vec<String>,
    pub preview: Option<String>,
}

/// Music for one stack entry. Covered music keeps its player, paused, so it resumes where
/// it left off when uncovered.
struct MusicPlayer {
    /// The playlist as the scene had it when this player was made; if the scene's playlist
    /// is edited, the order is rebuilt.
    tracks: Vec<String>,
    /// Play order: indexes into `tracks` (shuffled or not).
    order: Vec<usize>,
    /// Position in `order`.
    position: usize,
    current: Option<(String, Stream)>,
    /// The current track's room. Music always plays inside (it comes from the top scene).
    room: Option<Room>,
    paused: bool,
}

/// What a room's effects are set to: an environment's settings, or dry.
struct RoomSettings {
    reverb_feedback: f64,
    damping: f64,
    reverb_mix: Mix,
    echo_mix: Mix,
    echo_feedback: Decibels,
    cutoff: f64,
    filter_mix: Mix,
}

impl RoomSettings {
    fn of(environment: Option<&Environment>) -> Self {
        let Some(env) = environment else {
            return Self {
                reverb_feedback: 0.5,
                damping: 0.5,
                reverb_mix: Mix::DRY,
                echo_mix: Mix::DRY,
                echo_feedback: ECHO_FEEDBACK,
                cutoff: OPEN_CUTOFF_HZ,
                filter_mix: Mix::DRY,
            };
        };
        // More echo means both louder repeats and more of them: the feedback goes from -14 dB
        // (one faint repeat) to -4 dB (many).
        let echo = env.echo.clamp(0.0, 1.0);
        Self {
            reverb_feedback: env.size.clamp(0.0, MAX_ROOM_SIZE) as f64,
            damping: env.damping.clamp(0.0, 1.0) as f64,
            reverb_mix: Mix(env.reverb.clamp(0.0, 1.0)),
            echo_mix: Mix(echo * ECHO_MAX_MIX),
            echo_feedback: Decibels(-14.0 + 10.0 * echo),
            cutoff: env.muffle_hz.map_or(OPEN_CUTOFF_HZ, |hz| hz.clamp(20.0, OPEN_CUTOFF_HZ as f32) as f64),
            filter_mix: if env.muffle_hz.is_some() { Mix::WET } else { Mix::DRY },
        }
    }

    /// The settings of an environment id (`None`, or one that's gone: dry).
    fn of_id(project: &Project, id: Option<&String>) -> Self {
        Self::of(id.and_then(|id| project.environment(id)))
    }

    /// The outside rooms a sound is heard through, folded into one (decision 0094). Ids of
    /// environments that are gone are skipped; none left: dry.
    fn of_outside(project: &Project, ids: &[String]) -> Self {
        let rooms: Vec<&Environment> = ids.iter().filter_map(|id| project.environment(id)).collect();
        Self::of(Environment::merged(&rooms).as_ref())
    }
}

/// The rooms of an ambience layer, as the mix gives them.
fn layer_rooms(target: &TargetMix, sound_id: &str) -> Rooms {
    target.rooms.get(sound_id).cloned().unwrap_or_default()
}

/// The rooms of a pad effect: the top scene's, whichever scene put it on the pad.
fn effect_rooms(target: &TargetMix) -> Rooms {
    Rooms { own: target.environment.clone(), outside: Vec::new() }
}

/// One stage of a room: a sub-track with a filter, an echo and a reverb, in the order the
/// sound goes through them.
struct Stage {
    track: TrackHandle,
    filter: FilterHandle,
    delay: DelayHandle,
    reverb: ReverbHandle,
}

impl Stage {
    fn open(parent: &mut TrackHandle, settings: &RoomSettings) -> Result<Self, String> {
        Self::open_with(settings, |builder| parent.add_sub_track(builder))
    }

    /// Builds the stage's track and hands it to `add`, which puts it in the mixer: under a
    /// category track (`open`), or under the main track (the environment editor's preview).
    /// `impl FnOnce(...)` takes any closure that's called once, like a C++ template parameter
    /// or a C# `Func<>`; `E: Display` accepts any error that can be printed.
    fn open_with<E: std::fmt::Display>(
        settings: &RoomSettings,
        add: impl FnOnce(TrackBuilder) -> Result<TrackHandle, E>,
    ) -> Result<Self, String> {
        // `add_effect` puts an effect on the builder and hands back its handle, through which
        // its settings can be changed (and glide) while the sound plays. When the handle is
        // dropped (its sound stopped and forgotten), the track stays until the sound has
        // faded out.
        let mut builder = TrackBuilder::new().persist_until_sounds_finish(true);
        let filter = builder.add_effect(FilterBuilder::new().cutoff(settings.cutoff).mix(settings.filter_mix));
        let delay = builder.add_effect(
            DelayBuilder::new()
                .delay_time(ECHO_TIME)
                .feedback(settings.echo_feedback)
                .mix(settings.echo_mix),
        );
        let reverb = builder.add_effect(
            ReverbBuilder::new()
                .feedback(settings.reverb_feedback)
                .damping(settings.damping)
                .mix(settings.reverb_mix),
        );
        let track = add(builder).map_err(|e| format!("could not create mixer track: {e}"))?;
        Ok(Self { track, filter, delay, reverb })
    }

    /// Glides to other settings.
    fn set(&mut self, settings: &RoomSettings, glide: Duration) {
        let tween = tween_of(glide);
        self.reverb.set_feedback(settings.reverb_feedback, tween);
        self.reverb.set_damping(settings.damping, tween);
        self.reverb.set_mix(settings.reverb_mix, tween);
        self.delay.set_mix(settings.echo_mix, tween);
        self.delay.set_feedback(settings.echo_feedback, tween);
        self.filter.set_cutoff(settings.cutoff, tween);
        self.filter.set_mix(settings.filter_mix, tween);
    }
}

/// A playing sound's own room (decisions 0087, 0088): two stages, the room of the scene the
/// sound comes from (`own`, where the sound plays), then the outside room it's heard through
/// (`outside`, a sub-track of the category track, with `own` inside it). Each sound has its
/// own because kira can't move a playing sound to another track, yet a sound's rooms can change
/// while it plays (a scene with an outside room goes on top of its scene): the stages glide
/// instead. The outside stage is kept while `own` has a sound, as kira keeps a track that
/// still has a sub-track.
struct Room {
    own: Stage,
    outside: Stage,
}

impl Room {
    /// Makes the room for a sound about to start, or `None` if the sound ignores rooms.
    fn open(category_track: &mut TrackHandle, sound: &Sound, project: &Project, rooms: &Rooms) -> Result<Option<Self>, String> {
        if sound.ignores_room {
            return Ok(None);
        }
        let mut outside = Stage::open(category_track, &RoomSettings::of_outside(project, &rooms.outside))?;
        let own = Stage::open(&mut outside.track, &RoomSettings::of_id(project, rooms.own.as_ref()))?;
        Ok(Some(Self { own, outside }))
    }

    /// Glides both stages to other rooms.
    fn set(&mut self, project: &Project, rooms: &Rooms, glide: Duration) {
        self.own.set(&RoomSettings::of_id(project, rooms.own.as_ref()), glide);
        self.outside.set(&RoomSettings::of_outside(project, &rooms.outside), glide);
    }
}

/// The track a sound plays on: its own room's, or the category track if it has no room.
/// A free function rather than a method, so callers can pass a field of the engine while
/// another (a player) is borrowed: a method would borrow all of `self`. `'a` (a lifetime)
/// says the returned track lives as long as the two passed in.
fn track_for<'a>(category_track: &'a mut TrackHandle, room: &'a mut Option<Room>) -> &'a mut TrackHandle {
    match room {
        Some(room) => &mut room.own.track,
        None => category_track,
    }
}

/// One ambience sound that's part of the mix.
struct AmbiencePlayer {
    handle: Stream,
    room: Option<Room>,
    volume: f32,
    /// The normalization gain it was last set with, to notice when it changes.
    gain_db: f32,
}

pub struct AudioEngine {
    /// Owns the connection to the sound card. Sounds play only while this is alive.
    manager: AudioManager<DefaultBackend>,
    music_track: TrackHandle,
    ambience_track: TrackHandle,
    effects_track: TrackHandle,

    transport: Transport,

    /// Stack entry id → its music.
    music: HashMap<String, MusicPlayer>,
    /// Sound id → player. A sound plays at most once in the mix (docs/scenes.md).
    ambience: HashMap<String, AmbiencePlayer>,
    /// Sound id, handle and room of each effect started from the pad.
    effects: Vec<(String, StaticSoundHandle, Option<Room>)>,
    preview: Option<(String, Stream)>,
    /// The room a preview from the environment editor plays through (decision 0089).
    preview_room: Option<Stage>,
    /// When a range preview should stop by itself (the "loop seam" preview plays across the
    /// loop point for a few seconds, then stops).
    preview_stop_at: Option<Instant>,
    /// Where a range preview starts in the file, so its position can be reported in file time.
    preview_offset: f64,

    /// Effects are loaded into memory once so they start instantly. `StaticSoundData` is
    /// reference counted inside, so cloning it to play again doesn't copy the samples.
    effect_cache: HashMap<PathBuf, StaticSoundData>,
}

impl AudioEngine {
    /// Opens an audio output and builds the category tracks: the one with id `device` if
    /// given and connected, otherwise the system default. The second value is a message for
    /// the user when the chosen output wasn't found.
    ///
    /// If the chosen output disappears later (a headset unplugged), kira moves to the system
    /// default by itself, keeping the same buffer size (so no extra delay) and what's playing.
    /// The system default follows the desktop when its default changes.
    ///
    /// Returns `Result` because this can fail (no sound card, device busy...).
    /// `Result<T, E>` is Rust's replacement for exceptions: the caller *must* handle
    /// the error case before it can use the value.
    pub fn new(device: Option<&str>) -> Result<(Self, Option<String>), String> {
        let chosen = device.map(|id| (id, find_output(id)));
        let warning = match &chosen {
            Some((id, None)) => Some(format!(
                "The chosen audio output ({id}) isn't connected; using the system default."
            )),
            _ => None,
        };
        let device = chosen.and_then(|(_, found)| found).or_else(system_default_output);
        let config = device.as_ref().and_then(stream_config);
        let settings = AudioManagerSettings {
            backend_settings: CpalBackendSettings { device, config },
            ..AudioManagerSettings::default()
        };
        let mut manager = AudioManager::<DefaultBackend>::new(settings)
            .map_err(|e| format!("could not open audio output: {e}"))?;

        // A closure (an inline function, like a C++ lambda) to avoid writing this three times.
        // It borrows `manager` mutably while it exists.
        let mut add_track = || {
            manager
                .add_sub_track(TrackBuilder::new())
                .map_err(|e| format!("could not create mixer track: {e}"))
        };
        let music_track = add_track()?;
        let ambience_track = add_track()?;
        let effects_track = add_track()?;

        let engine = Self {
            manager,
            music_track,
            ambience_track,
            effects_track,
            transport: Transport::Stopped,
            music: HashMap::new(),
            ambience: HashMap::new(),
            effects: Vec::new(),
            preview: None,
            preview_room: None,
            preview_stop_at: None,
            preview_offset: 0.0,
            effect_cache: HashMap::new(),
        };
        Ok((engine, warning))
    }

    /// Returns the mixer track for a category.
    ///
    /// The return type `&mut TrackHandle` is a *mutable borrow* of one of our fields: the
    /// caller can use it to change the track, but only while `self` is borrowed.
    fn track(&mut self, category: Category) -> &mut TrackHandle {
        match category {
            Category::Music => &mut self.music_track,
            Category::Ambience => &mut self.ambience_track,
            Category::Effects => &mut self.effects_track,
        }
    }

    // ---- Mixer levels -------------------------------------------------------------------

    /// Applies the project's master volume and the mix's category volumes (those of the
    /// top-most enabled scene, decision 0028), turned down while a video effect's sound plays
    /// (decision 0086).
    pub fn apply_levels(&mut self, project: &Project, target: &TargetMix, tween: Duration) {
        self.manager
            .main_track()
            .set_volume(to_decibels(project.master_volume), tween_of(tween));
        for category in Category::ALL {
            let others = target.video_sound.as_ref().map_or(1.0, |v| *v.others.get(category));
            let volume = *target.volumes.get(category) * others;
            self.track(category)
                .set_volume(to_decibels(volume), tween_of(tween));
        }
    }

    /// Glides every playing sound's room to the rooms the mix gives it (decisions 0087, 0088),
    /// over the scene's transition (at least `MIN_ROOM_GLIDE`).
    pub fn apply_environment(&mut self, project: &Project, target: &TargetMix, transition: Duration) {
        let glide = transition.max(MIN_ROOM_GLIDE);
        // `if let Some(room) = &mut player.room` reaches inside the `Option`, skipping sounds
        // that ignore rooms.
        for player in self.music.values_mut() {
            if let Some(room) = &mut player.room {
                room.set(project, &target.music_rooms, glide);
            }
        }
        // Sounds leaving the mix keep their room while they fade out.
        for (id, player) in &mut self.ambience {
            if let Some(room) = &mut player.room
                && target.ambience.contains_key(id)
            {
                room.set(project, &layer_rooms(target, id), glide);
            }
        }
        // Pad effects are heard where the listener is, whichever scene put them on the pad.
        let effects = effect_rooms(target);
        for (id, _, room) in &mut self.effects {
            if let Some(room) = room
                && target.effects.contains(id)
            {
                room.set(project, &effects, glide);
            }
        }
    }

    // ---- The scene mix ------------------------------------------------------------------

    /// Fades from what's playing now to `target`, over `transition`.
    /// Sounds that stay in the mix never restart; they only change volume, pause or resume.
    ///
    /// Returns messages about sounds that couldn't be played (missing files...).
    pub fn apply_mix(
        &mut self,
        project: &Project,
        dir: &Path,
        target: &TargetMix,
        transition: Duration,
    ) -> Vec<String> {
        let mut errors = Vec::new();
        if self.transport == Transport::Stopped {
            return errors;
        }
        self.apply_music(project, dir, target, transition, &mut errors);
        self.apply_ambience(project, dir, target, transition, &mut errors);
        errors
    }

    fn apply_music(
        &mut self,
        project: &Project,
        dir: &Path,
        target: &TargetMix,
        transition: Duration,
        errors: &mut Vec<String>,
    ) {
        // Players for entries that left the stack stop for good. Players for entries still
        // in the stack (but covered or disabled) only pause.
        let in_stack: Vec<&str> = project.stack.iter().map(|e| e.id.as_str()).collect();
        self.music.retain(|entry_id, player| {
            let keep = in_stack.contains(&entry_id.as_str());
            if !keep && let Some((_, handle)) = &mut player.current {
                handle.stop(tween_of(transition));
            }
            keep
        });

        for (entry_id, player) in self.music.iter_mut() {
            if Some(entry_id) != target.music_entry.as_ref() && !player.paused {
                if let Some((_, handle)) = &mut player.current {
                    handle.pause(tween_of(transition));
                }
                player.paused = true;
            }
        }

        let Some(entry_id) = &target.music_entry else {
            return;
        };
        // The target entry is guaranteed to exist and have music; mix.rs only picks such entries.
        let Some(playlist) = project
            .stack
            .iter()
            .find(|e| &e.id == entry_id)
            .and_then(|e| project.scene(&e.scene))
            .and_then(|s| s.music.as_ref())
        else {
            return;
        };
        let shuffle = project.playlist_shuffle(playlist);

        // `entry(...).or_insert_with(...)` gets the existing player or creates one, in one lookup.
        let player = self
            .music
            .entry(entry_id.clone())
            .or_insert_with(|| MusicPlayer::new(&playlist.tracks, shuffle));

        if player.tracks != playlist.tracks {
            // The playlist was edited. Keep the current track if it's still in it.
            let current_id = player.current.as_ref().map(|(id, _)| id.clone());
            // `..MusicPlayer::new(...)` fills every field not listed from a fresh player.
            *player = MusicPlayer {
                current: player.current.take(),
                room: player.room.take(),
                paused: player.paused,
                ..MusicPlayer::new(&playlist.tracks, shuffle)
            };
            if current_id.is_some_and(|id| !playlist.tracks.contains(&id))
                && let Some((_, mut handle)) = player.current.take()
            {
                handle.stop(tween_of(transition));
            }
        }

        let is_stopped = |p: &MusicPlayer| {
            p.current
                .as_ref()
                .is_none_or(|(_, h)| h.state() == PlaybackState::Stopped)
        };

        if is_stopped(player) {
            // Start (or restart) the current track of the playlist.
            let track_id = player.tracks[player.order[player.position]].clone();
            player.current = None;
            player.paused = false;
            if let Some(sound) = project.sound(&track_id) {
                let looping = playlist.tracks.len() == 1 && project.resolve_sound(sound).looping;
                // The previous track's room goes with it (it lingers while that track fades).
                player.room = match Room::open(&mut self.music_track, sound, project, &target.music_rooms) {
                    Ok(room) => room,
                    Err(e) => {
                        errors.push(e);
                        return;
                    }
                };
                match start_stream(
                    track_for(&mut self.music_track, &mut player.room),
                    project,
                    dir,
                    sound,
                    project.resolve_sound(sound).volume,
                    looping,
                    transition,
                ) {
                    Ok(handle) => player.current = Some((track_id, handle)),
                    Err(e) => errors.push(e),
                }
            }
        } else {
            if player.paused {
                if let Some((_, handle)) = &mut player.current {
                    handle.resume(tween_of(transition));
                }
                player.paused = false;
            }
            // Follow edits to the playing track's volume (or a new normalization gain).
            if let Some((id, handle)) = &mut player.current
                && let Some(sound) = project.sound(id)
            {
                let settings = project.resolve_sound(sound);
                handle.set_volume(
                    sound_decibels(settings.volume, settings.gain_db),
                    tween_of(transition.max(VOLUME_SMOOTHING)),
                );
            }
        }
    }

    fn apply_ambience(
        &mut self,
        project: &Project,
        dir: &Path,
        target: &TargetMix,
        transition: Duration,
        errors: &mut Vec<String>,
    ) {
        // Fade out sounds that left the mix.
        self.ambience.retain(|sound_id, player| {
            let keep = target.ambience.contains_key(sound_id);
            if !keep {
                player.handle.stop(tween_of(transition));
            }
            keep
        });

        for (sound_id, &volume) in &target.ambience {
            let gain_db = project
                .sound(sound_id)
                .map_or(0.0, |s| project.resolve_sound(s).gain_db);
            if let Some(player) = self.ambience.get_mut(sound_id) {
                // Already playing (or a one-shot that finished): only change the volume.
                if player.volume != volume || player.gain_db != gain_db {
                    player
                        .handle
                        .set_volume(sound_decibels(volume, gain_db), tween_of(transition));
                    player.volume = volume;
                    player.gain_db = gain_db;
                }
                continue;
            }
            let Some(sound) = project.sound(sound_id) else {
                continue;
            };
            let looping = project.resolve_sound(sound).looping;
            // A layer plays in its sound's category track (normally Ambience).
            let category_track = self.track(sound.category);
            let mut room = match Room::open(category_track, sound, project, &layer_rooms(target, sound_id)) {
                Ok(room) => room,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            let track = track_for(category_track, &mut room);
            match start_stream(track, project, dir, sound, volume, looping, transition) {
                Ok(handle) => {
                    self.ambience.insert(
                        sound_id.clone(),
                        AmbiencePlayer {
                            handle,
                            room,
                            volume,
                            gain_db,
                        },
                    );
                }
                Err(e) => errors.push(e),
            }
        }
    }

    /// Called a few times per second: moves playlists on to their next track when one ends.
    pub fn tick(&mut self, project: &Project, dir: &Path, target: &TargetMix) -> Vec<String> {
        let mut errors = Vec::new();
        self.effects.retain(|(_, h, _)| h.state() != PlaybackState::Stopped);
        if self.preview_stop_at.is_some_and(|t| Instant::now() >= t) {
            self.stop_preview();
        }
        if self
            .preview
            .as_ref()
            .is_some_and(|(_, h)| h.state() == PlaybackState::Stopped)
        {
            self.preview = None;
            self.preview_room = None;
        }

        if self.transport != Transport::Playing {
            return errors;
        }
        let Some(entry_id) = &target.music_entry else {
            return errors;
        };
        let Some(player) = self.music.get_mut(entry_id) else {
            return errors;
        };
        let finished = player
            .current
            .as_ref()
            .is_some_and(|(_, h)| h.state() == PlaybackState::Stopped);
        // A single track that doesn't loop plays once and then stays silent.
        if finished && player.tracks.len() > 1 {
            player.advance();
            player.current = None;
            // Re-applying the mix starts the new current track.
            let transition = Duration::ZERO;
            self.apply_music(project, dir, target, transition, &mut errors);
        }
        errors
    }

    /// Next or previous track of the music playing now (decision 0085). "Previous" more than
    /// a few seconds into a track starts it again. Does nothing while stopped or when no music
    /// plays; while paused, the new track waits, paused, for Space.
    pub fn skip_music(&mut self, project: &Project, dir: &Path, target: &TargetMix, forward: bool) -> Vec<String> {
        let mut errors = Vec::new();
        if self.transport == Transport::Stopped {
            return errors;
        }
        let Some(entry_id) = &target.music_entry else {
            return errors;
        };
        let Some(player) = self.music.get_mut(entry_id) else {
            return errors;
        };
        let restart = !forward
            && player
                .current
                .as_ref()
                .is_some_and(|(_, h)| h.position() > RESTART_AFTER_SECS);
        if forward && player.tracks.len() < 2 {
            return errors; // nothing to skip to
        }
        if forward {
            player.advance();
        } else if !restart {
            player.go_back();
        }
        // Paused, a fade would only be heard on resume: cut instead.
        let fade = if self.transport == Transport::Paused { Duration::ZERO } else { SKIP_FADE };
        if let Some((_, mut handle)) = player.current.take() {
            handle.stop(tween_of(fade));
        }
        // With no current track, re-applying the mix starts the new one, fading in.
        self.apply_music(project, dir, target, fade, &mut errors);
        errors
    }

    // ---- Transport ----------------------------------------------------------------------

    /// Space: start, pause or resume the scene mix.
    pub fn toggle_play(
        &mut self,
        project: &Project,
        dir: &Path,
        target: &TargetMix,
        pause_fade: Duration,
    ) -> Vec<String> {
        match self.transport {
            Transport::Stopped => {
                self.transport = Transport::Playing;
                let transition = Duration::from_millis(project.defaults.transition_ms as u64);
                return self.apply_mix(project, dir, target, transition);
            }
            Transport::Playing => {
                self.transport = Transport::Paused;
                self.music_track.pause(tween_of(pause_fade));
                self.ambience_track.pause(tween_of(pause_fade));
            }
            Transport::Paused => {
                self.transport = Transport::Playing;
                self.music_track.resume(tween_of(pause_fade));
                self.ambience_track.resume(tween_of(pause_fade));
            }
        }
        Vec::new()
    }

    /// Esc: fade everything out and forget positions. The stack itself is kept.
    pub fn stop_all(&mut self, fade: Duration) {
        // While paused, sounds are frozen and silent: a fade would only be heard on resume,
        // so stop them right away and unpause the tracks for the next start.
        let fade = if self.transport == Transport::Paused {
            self.music_track.resume(Tween::default());
            self.ambience_track.resume(Tween::default());
            Duration::ZERO
        } else {
            fade
        };

        // `drain()` empties the map and hands us each value by value (ownership moves out).
        for (_, mut player) in self.music.drain() {
            if let Some((_, mut handle)) = player.current.take() {
                handle.stop(tween_of(fade));
            }
        }
        for (_, mut player) in self.ambience.drain() {
            player.handle.stop(tween_of(fade));
        }
        for (_, mut handle, _) in self.effects.drain(..) {
            handle.stop(tween_of(fade));
        }
        if let Some((_, mut handle)) = self.preview.take() {
            handle.stop(tween_of(fade));
        }
        self.transport = Transport::Stopped;
    }

    // ---- Effects and previews -----------------------------------------------------------

    /// The effects pad button: plays the effect, or stops it if it's still playing
    /// (with the sound's fade-out). Looping effects therefore work as on/off toggles.
    pub fn toggle_effect(&mut self, project: &Project, dir: &Path, target: &TargetMix, sound: &Sound) -> Result<(), String> {
        let settings = project.resolve_sound(sound);

        let mut stopped_one = false;
        for (id, handle, _) in &mut self.effects {
            let playing = !matches!(handle.state(), PlaybackState::Stopped | PlaybackState::Stopping);
            if id == &sound.id && playing {
                handle.stop(fade_or_click_guard(settings.fade_out_ms));
                stopped_one = true;
            }
        }
        if stopped_one {
            return Ok(());
        }

        let path = storage::absolute_audio_path(dir, &sound.file);
        // Look in the cache first; load and remember the file if it isn't there.
        let data = match self.effect_cache.get(&path) {
            Some(data) => data.clone(),
            None => {
                let data = StaticSoundData::from_file(&path)
                    .map_err(|e| format!("could not open {}: {e}", sound.name))?;
                self.effect_cache.insert(path, data.clone());
                data
            }
        };

        let mut data = data
            .volume(sound_decibels(settings.volume, settings.gain_db))
            .fade_in_tween(fade_or_none(settings.fade_in_ms));
        if settings.looping {
            data = data.loop_region(..);
        }
        let category_track = self.track(sound.category);
        let mut room = Room::open(category_track, sound, project, &effect_rooms(target))?;
        let handle = track_for(category_track, &mut room)
            .play(data)
            .map_err(|e| format!("could not play {}: {e}", sound.name))?;
        self.effects.push((sound.id.clone(), handle, room));
        Ok(())
    }

    /// Plays a sound on its own to hear it while building scenes. Calling it again with the
    /// same sound stops it; another sound replaces it.
    pub fn toggle_preview(
        &mut self,
        project: &Project,
        dir: &Path,
        sound: &Sound,
    ) -> Result<(), String> {
        self.preview_room = None;
        if let Some((id, mut handle)) = self.preview.take() {
            handle.stop(tween_of(Duration::from_millis(200)));
            if id == sound.id {
                return Ok(());
            }
        }
        let path = storage::absolute_audio_path(dir, &sound.file);
        let data = StreamingSoundData::from_file(&path)
            .map_err(|e| format!("could not open {}: {e}", sound.name))?
            .volume({
                let settings = project.resolve_sound(sound);
                sound_decibels(settings.volume, settings.gain_db)
            });
        let handle = self
            .manager
            .play(data)
            .map_err(|e| format!("could not play {}: {e}", sound.name))?;
        self.preview = Some((sound.id.clone(), handle));
        self.preview_offset = 0.0;
        Ok(())
    }

    pub fn stop_preview(&mut self) {
        if let Some((_, mut handle)) = self.preview.take() {
            handle.stop(tween_of(Duration::from_millis(100)));
        }
        // Dropped, the room stays until the sound has faded out (`persist_until_sounds_finish`).
        self.preview_room = None;
        self.preview_stop_at = None;
    }

    /// The environment editor's "Listen with" (decision 0089): plays a sound over and over
    /// through an environment as it's being edited, or dry (`None`) to compare. Called again
    /// with the same sound while it plays, only the room changes (gliding briefly), so a turned
    /// knob is heard at once without the sound starting over.
    pub fn preview_in_room(
        &mut self,
        project: &Project,
        dir: &Path,
        sound: &Sound,
        environment: Option<&Environment>,
    ) -> Result<(), String> {
        let settings = RoomSettings::of(environment);
        let same_sound = self
            .preview
            .as_ref()
            .is_some_and(|(id, handle)| id == &sound.id && handle.state() == PlaybackState::Playing);
        if same_sound && let Some(room) = &mut self.preview_room {
            room.set(&settings, PREVIEW_ROOM_GLIDE);
            return Ok(());
        }
        self.stop_preview();
        // A sub-track of the main track, like the other previews: heard even while the
        // tapestry is paused.
        let manager = &mut self.manager;
        let mut room = Stage::open_with(&settings, |builder| manager.add_sub_track(builder))?;
        let path = storage::absolute_audio_path(dir, &sound.file);
        let resolved = project.resolve_sound(sound);
        let data = StreamingSoundData::from_file(&path)
            .map_err(|e| format!("could not open {}: {e}", sound.name))?
            .volume(sound_decibels(resolved.volume, resolved.gain_db))
            .loop_region(..);
        let handle = room
            .track
            .play(data)
            .map_err(|e| format!("could not play {}: {e}", sound.name))?;
        self.preview = Some((sound.id.clone(), handle));
        self.preview_room = Some(room);
        self.preview_offset = 0.0;
        Ok(())
    }

    /// Plays part of a sound on its own, for the crop editor: the selection from `start_ms`
    /// to `end_ms`, or with `seam`, the last two seconds of it followed by the first two (as
    /// a loop would play them), then it stops.
    pub fn preview_range(
        &mut self,
        project: &Project,
        dir: &Path,
        sound: &Sound,
        start_ms: u64,
        end_ms: u64,
        seam: bool,
    ) -> Result<(), String> {
        self.stop_preview();
        let start = start_ms as f64 / 1000.0;
        let end = (end_ms as f64 / 1000.0).max(start + 0.05);
        let path = storage::absolute_audio_path(dir, &sound.file);
        let settings = project.resolve_sound(sound);
        // `slice` makes the sound behave as if the file were only that part.
        let mut data = StreamingSoundData::from_file(&path)
            .map_err(|e| format!("could not open {}: {e}", sound.name))?
            .slice(start..end)
            .volume(sound_decibels(settings.volume, settings.gain_db));
        if seam {
            let length = end - start;
            let lead = 2.0_f64.min(length / 2.0);
            data = data.loop_region(..).start_position(length - lead);
            self.preview_stop_at = Some(Instant::now() + Duration::from_secs_f64(lead * 2.0));
        }
        let handle = self
            .manager
            .play(data)
            .map_err(|e| format!("could not play {}: {e}", sound.name))?;
        self.preview = Some((sound.id.clone(), handle));
        self.preview_offset = start;
        Ok(())
    }

    /// Where the preview is playing, in milliseconds from the start of the file, for the
    /// cursor on the waveform. `None` when nothing is previewed.
    pub fn preview_position(&self) -> Option<(String, u64)> {
        let (id, handle) = self.preview.as_ref()?;
        if handle.state() == PlaybackState::Stopped {
            return None;
        }
        // kira reports positions within the slice, so add where the slice starts.
        Some((id.clone(), ((handle.position() + self.preview_offset) * 1000.0) as u64))
    }

    /// Drops cached effect audio (for example after the project closes or a file changed).
    pub fn clear_cache(&mut self) {
        self.effect_cache.clear();
    }

    /// Whether the scene mix is playing, paused or stopped.
    pub fn playback_transport(&self) -> Transport {
        self.transport
    }

    pub fn playback_info(&self, target: &TargetMix) -> PlaybackInfo {
        let music_sound = target
            .music_entry
            .as_ref()
            .and_then(|entry| self.music.get(entry))
            .and_then(|p| p.current.as_ref())
            .filter(|(_, h)| h.state() != PlaybackState::Stopped)
            .map(|(id, _)| id.clone());
        let mut playing_effects: Vec<String> = self
            .effects
            .iter()
            .filter(|(_, h, _)| !matches!(h.state(), PlaybackState::Stopped | PlaybackState::Stopping))
            .map(|(id, _, _)| id.clone())
            .collect();
        playing_effects.sort();
        playing_effects.dedup();
        PlaybackInfo {
            transport: self.transport,
            music_sound,
            playing_effects,
            preview: self.preview.as_ref().map(|(id, _)| id.clone()),
        }
    }
}

impl MusicPlayer {
    fn new(tracks: &[String], shuffle: bool) -> Self {
        let mut order: Vec<usize> = (0..tracks.len()).collect();
        if shuffle {
            shuffle_in_place(&mut order);
        }
        Self {
            tracks: tracks.to_vec(),
            order,
            position: 0,
            current: None,
            room: None,
            paused: false,
        }
    }

    /// Moves to the next track, wrapping around at the end of the playlist.
    fn advance(&mut self) {
        self.position = (self.position + 1) % self.order.len();
    }

    /// Moves to the previous track, wrapping around to the last one from the first.
    fn go_back(&mut self) {
        // `+ len - 1` instead of `- 1`: `position` is unsigned (usize), and 0 - 1 would overflow.
        self.position = (self.position + self.order.len() - 1) % self.order.len();
    }
}

/// Starts streaming a sound from disk with a fade-in.
fn start_stream(
    track: &mut TrackHandle,
    project: &Project,
    dir: &Path,
    sound: &Sound,
    volume: f32,
    looping: bool,
    fade_in: Duration,
) -> Result<Stream, String> {
    let path = storage::absolute_audio_path(dir, &sound.file);
    let mut data = StreamingSoundData::from_file(&path)
        .map_err(|e| format!("could not open \"{}\": {e}", sound.name))?
        .volume(sound_decibels(volume, project.resolve_sound(sound).gain_db))
        .fade_in_tween(fade_or_none(
            // Use the longer of the scene transition and the sound's own fade-in.
            fade_in.max(Duration::from_millis(project.resolve_sound(sound).fade_in_ms as u64))
                .as_millis() as u32,
        ));
    if looping {
        // `..` is a "full range": loop the whole file.
        data = data.loop_region(..);
    }
    track
        .play(data)
        .map_err(|e| format!("could not play \"{}\": {e}", sound.name))
}

/// Fisher–Yates shuffle. The standard library has no random number generator, so this
/// borrows randomness from `uuid` (which gets it from the OS) instead of adding a crate.
fn shuffle_in_place(items: &mut [usize]) {
    for i in (1..items.len()).rev() {
        let random = uuid::Uuid::new_v4().as_u128();
        let j = (random % (i as u128 + 1)) as usize;
        items.swap(i, j);
    }
}

fn tween_of(duration: Duration) -> Tween {
    Tween {
        duration,
        ..Default::default()
    }
}

/// A fade-in of `ms`, or none at all for 0.
fn fade_or_none(ms: u32) -> Option<Tween> {
    (ms > 0).then(|| tween_of(Duration::from_millis(ms as u64)))
}

/// Stopping instantly can click, so even "no fade" uses kira's tiny default (10 ms).
fn fade_or_click_guard(ms: u32) -> Tween {
    if ms > 0 {
        tween_of(Duration::from_millis(ms as u64))
    } else {
        Tween::default()
    }
}

/// A sound's volume for kira: its linear volume plus its loudness normalization gain.
/// Silence stays silence whatever the gain.
fn sound_decibels(volume: f32, gain_db: f32) -> Decibels {
    let db = to_decibels(volume);
    if db == Decibels::SILENCE {
        db
    } else {
        Decibels(db.0 + gain_db)
    }
}

/// Converts a linear volume (0.0–1.0) to decibels for kira.
///
/// Decibels are logarithmic: halving the amplitude is about −6 dB. kira treats −60 dB and
/// below as silence, so anything that quiet (including 0.0) maps to exactly that.
pub fn to_decibels(volume: f32) -> Decibels {
    if volume <= 0.001 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.min(1.0).log10())
    }
}

// Unit tests live next to the code they test. `#[cfg(test)]` means this module is only
// compiled for `cargo test`, never into the app. Run with:
//   cargo test --manifest-path src-tauri/Cargo.toml
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_volume_is_zero_decibels() {
        assert_eq!(to_decibels(1.0), Decibels::IDENTITY);
    }

    #[test]
    fn half_volume_is_about_minus_six_decibels() {
        let db = to_decibels(0.5).0;
        assert!((db - -6.02).abs() < 0.01, "got {db}");
    }

    #[test]
    fn zero_and_tiny_volumes_are_silence() {
        assert_eq!(to_decibels(0.0), Decibels::SILENCE);
        assert_eq!(to_decibels(0.0005), Decibels::SILENCE);
    }

    #[test]
    fn round_trips_through_kira() {
        for v in [0.1, 0.3, 0.6, 0.9] {
            let back = to_decibels(v).as_amplitude();
            assert!((back - v).abs() < 0.0001, "{v} came back as {back}");
        }
    }

    #[test]
    fn shuffle_keeps_every_item_once() {
        let mut items: Vec<usize> = (0..20).collect();
        shuffle_in_place(&mut items);
        let mut sorted = items.clone();
        sorted.sort();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn playlist_wraps_around() {
        let tracks: Vec<String> = vec!["a".into(), "b".into()];
        let mut p = MusicPlayer::new(&tracks, false);
        p.advance();
        assert_eq!(p.position, 1);
        p.advance();
        assert_eq!(p.position, 0);
    }

    #[test]
    fn playlist_goes_back_around() {
        let tracks: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
        let mut p = MusicPlayer::new(&tracks, false);
        p.go_back();
        assert_eq!(p.position, 2);
        p.go_back();
        assert_eq!(p.position, 1);
    }
}


