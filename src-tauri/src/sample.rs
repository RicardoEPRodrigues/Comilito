//! The sample project offered when creating a new project: a few bundled sounds, videos and
//! pictures (src-tauri/resources/sample, credited in CREDITS.md) and six scenes that between
//! them use every feature the first time experience points at: playlists, ambience layers,
//! effects with hotkeys, a scene that ducks the one below, one that mutes everything below,
//! environments and an outside room, videos, pictures, a video effect, presets and Grimoire
//! folders.
//!
//! The files ship inside the app as a Tauri "resource" (see `bundle.resources` in
//! tauri.conf.json). Here we only get the folder they were installed to, so this module stays
//! free of Tauri and can be tested with a fake folder.

use std::path::Path;

use crate::{
    project::{
        Category, Layer, Playlist, PresetEntry, Project, Scene, Sound, StackEntry, StackPreset, Video, VideoKind,
        VideoPlaylist, new_id,
    },
    storage, video,
};

/// The bundled sounds: (file inside the sample folder, category, display name, hotkey).
/// Effects get letter keys; the scenes use the number keys.
const SOUNDS: [(&str, Category, &str, Option<&str>); 13] = [
    ("music/the-old-tower-inn.mp3", Category::Music, "The Old Tower Inn", None),
    ("music/minstrel-dance.mp3", Category::Music, "Minstrel Dance", None),
    ("music/exploration.mp3", Category::Music, "Exploration", None),
    ("music/battle.mp3", Category::Music, "Battle", None),
    ("ambience/fireplace.ogg", Category::Ambience, "Fireplace", None),
    ("ambience/heavy-rain.mp3", Category::Ambience, "Heavy rain", None),
    ("effects/door-open.ogg", Category::Effects, "Door opens", Some("q")),
    ("effects/door-close.ogg", Category::Effects, "Door closes", Some("w")),
    ("effects/coins.ogg", Category::Effects, "Coins", Some("e")),
    ("effects/creak.ogg", Category::Effects, "Creak", Some("r")),
    ("effects/draw-blade.ogg", Category::Effects, "Draw a blade", Some("t")),
    ("effects/victory.mp3", Category::Effects, "Victory", Some("y")),
    ("effects/tolling-bell.mp3", Category::Effects, "Tolling bell", Some("u")),
];

/// The bundled videos and pictures: (file inside the sample folder, kind, display name, hotkey).
const VIDEOS: [(&str, VideoKind, &str, Option<&str>); 4] = [
    ("video/ambience/candle.webm", VideoKind::Ambience, "Candle", None),
    ("video/ambience/hunters-in-the-snow.jpg", VideoKind::Ambience, "Hunters in the Snow (Bruegel)", None),
    ("video/ambience/abbey-in-the-oakwood.jpg", VideoKind::Ambience, "Abbey in the Oakwood (Friedrich)", None),
    ("video/effects/gate-of-hell.jpg", VideoKind::Effect, "The Gate of Hell (Doré)", Some("g")),
];

/// The Grimoire folders the scenes go in.
const TAVERN_FOLDER: &str = "Sample/Tavern";
const WILDS_FOLDER: &str = "Sample/Wilds";

/// Copies the sample files into the project folder `dir` and adds sounds, videos, scenes, a
/// stack and presets to `project`.
pub fn fill_sample_project(dir: &Path, sample_dir: &Path, project: &mut Project) -> Result<(), String> {
    // Copy every file and remember the new ids, in the same order as SOUNDS and VIDEOS.
    let mut sound_ids = Vec::new();
    for (file, category, name, hotkey) in SOUNDS {
        let info = storage::copy_audio_into_project(dir, category, "", &sample_dir.join(file))
            .map_err(|e| format!("could not copy the sample audio: {e}"))?;
        let sound = Sound {
            hotkey: hotkey.map(str::to_string),
            // `..Sound::new(...)` fills in every field not listed from a fresh sound.
            ..Sound::new(category, name.to_string(), info)
        };
        sound_ids.push(sound.id.clone());
        project.sounds.push(sound);
    }
    let mut video_ids = Vec::new();
    for (file, kind, name, hotkey) in VIDEOS {
        let info = storage::copy_into_shelf(dir, kind.shelf(), "", &sample_dir.join(file))
            .map_err(|e| format!("could not copy the sample video: {e}"))?;
        let video = Video {
            hotkey: hotkey.map(str::to_string),
            ..video::new_video(name.to_string(), info, kind)
        };
        video_ids.push(video.id.clone());
        project.videos.push(video);
    }

    // Destructure the Vecs into named variables. `let [a, b] = ... else` only works if the
    // length matches, which it always does here (one id per entry in SOUNDS and VIDEOS).
    let [inn, minstrel, exploration, battle, fireplace, rain, door_open, door_close, coins, creak, blade, victory, bell] =
        sound_ids.as_slice()
    else {
        unreachable!("one id per sample sound");
    };
    let [candle, hunters, abbey, gate] = video_ids.as_slice() else {
        unreachable!("one id per sample video");
    };

    // Small helpers so each scene below lists only what makes it different.
    let scene = |name: &str, folder: &str, hotkey: &str| Scene {
        id: new_id("scn"),
        name: name.to_string(),
        group: Some(folder.to_string()),
        hotkey: Some(hotkey.to_string()),
        music: None,
        ambience: Vec::new(),
        effects: Vec::new(),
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
    };
    let music = |tracks: &[&String]| {
        Some(Playlist {
            tracks: tracks.iter().map(|id| id.to_string()).collect(),
            shuffle: None,
        })
    };
    let layer = |sound: &String, volume: f32| Layer {
        sound: sound.clone(),
        volume: Some(volume),
    };
    let videos = |ids: &[&String]| {
        Some(VideoPlaylist {
            videos: ids.iter().map(|id| id.to_string()).collect(),
            ..VideoPlaylist::default()
        })
    };
    let ids = |ids: &[&String]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

    // 1. The base scene: a two-track playlist, a fire, a room that sounds like a tavern, a
    //    candle on the video window and the tavern's effects.
    let mut tavern = scene("The Old Tower Inn", TAVERN_FOLDER, "1");
    tavern.music = music(&[inn, minstrel]);
    tavern.ambience = vec![layer(fireplace, 0.7)];
    tavern.environment = Some("env-tavern".into());
    tavern.video = videos(&[candle]);
    tavern.effects = ids(&[door_open, door_close, coins, creak]);

    // 2. Stepping outside: no sounds of its own, but everything below is now heard through a
    //    wall (an outside room, decision 0088).
    let mut outside = scene("Outside the inn", TAVERN_FOLDER, "2");
    outside.outside_environment = Some("env-wall".into());
    outside.effects = ids(&[door_open, door_close]);

    // 3. Travel music with a painting slowly panning on the video window.
    let mut road = scene("The road", WILDS_FOLDER, "3");
    road.music = music(&[exploration]);
    road.video = videos(&[hunters]);
    road.effects = ids(&[blade]);

    // 4. An overlay: rain on top of whatever plays. Its ambience ducks the ambience below.
    let mut rainy = scene("Rainy night", WILDS_FOLDER, "4");
    rainy.ambience = vec![layer(rain, 0.8)];
    rainy.effects = ids(&[bell]);

    // 5. Battle music takes over from the music below, with a slower crossfade.
    let mut combat = scene("Combat", WILDS_FOLDER, "5");
    combat.music = music(&[battle]);
    combat.transition_ms = Some(1500);
    combat.effects = ids(&[blade, victory]);

    // 6. Silences everything below, sounds like a stone church, and has a picture to flash.
    let mut abbey_scene = scene("Haunted abbey", WILDS_FOLDER, "6");
    abbey_scene.mutes_below = true;
    abbey_scene.ambience = vec![layer(rain, 0.5)];
    abbey_scene.environment = Some("env-church".into());
    abbey_scene.video = videos(&[abbey]);
    abbey_scene.video_effects = ids(&[gate]);
    abbey_scene.effects = ids(&[bell, creak]);

    let preset = |name: &str, scenes: &[&Scene]| StackPreset {
        id: new_id("pre"),
        name: name.to_string(),
        group: Some("Sample".to_string()),
        stack: scenes
            .iter()
            .map(|s| PresetEntry {
                scene: s.id.clone(),
                enabled: true,
            })
            .collect(),
    };
    let locked_out = preset("Locked out in the rain", &[&tavern, &outside, &rainy]);
    // Start with that preset loaded, as if it had just been picked, ready to press Space.
    project.stack = locked_out
        .stack
        .iter()
        .map(|entry| StackEntry {
            id: new_id("stk"),
            scene: entry.scene.clone(),
            enabled: entry.enabled,
        })
        .collect();
    project.stack_origin = Some(locked_out.id.clone());
    project.stack_presets.push(locked_out);
    project.stack_presets.push(preset("Ambush on the road", &[&road, &rainy, &combat]));
    project.scenes.extend([tavern, outside, road, rainy, combat, abbey_scene]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mix::target_mix, project::ProjectDefaults, storage::test_support::TempDir};

    /// Loads preset `index` into the stack, as the app does.
    fn load_preset(project: &mut Project, index: usize) {
        project.stack = project.stack_presets[index]
            .stack
            .iter()
            .enumerate()
            .map(|(i, e)| StackEntry {
                id: format!("e{i}"),
                scene: e.scene.clone(),
                enabled: e.enabled,
            })
            .collect();
    }

    fn sound_named<'a>(project: &'a Project, name: &str) -> &'a str {
        &project.sounds.iter().find(|s| s.name == name).unwrap().id
    }

    #[test]
    fn builds_a_playable_sample_from_the_bundled_files() {
        let root = TempDir::new();
        // A fake sample folder with the same layout as the real one.
        let sample = root.0.join("sample");
        let files = SOUNDS.iter().map(|s| s.0).chain(VIDEOS.iter().map(|v| v.0));
        for file in files {
            let path = sample.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"fake media").unwrap();
        }
        let dir = storage::create_project(&root.0, "Sample", ProjectDefaults::default()).unwrap();
        let mut project = storage::load_project(&dir).unwrap();

        fill_sample_project(&dir, &sample, &mut project).unwrap();

        assert_eq!(project.sounds.len(), SOUNDS.len());
        assert_eq!(project.videos.len(), VIDEOS.len());
        assert!(storage::missing_sounds(&dir, &project).is_empty());
        assert!(video::missing(&dir, &project).is_empty());
        assert_eq!(project.scenes.len(), 6);
        assert_eq!(project.stack_presets.len(), 2);
        // It starts with Locked out in the rain loaded.
        assert_eq!(project.stack_origin.as_ref(), Some(&project.stack_presets[0].id));
        let scenes: Vec<&str> = project.stack.iter().map(|e| e.scene.as_str()).collect();
        let preset: Vec<&str> = project.stack_presets[0].stack.iter().map(|e| e.scene.as_str()).collect();
        assert_eq!(scenes, preset);
        // Every environment a scene names exists in a new project.
        for scene in &project.scenes {
            for env in scene.environment.iter().chain(&scene.outside_environment) {
                assert!(project.environments.iter().any(|e| &e.id == env), "no environment {env}");
            }
        }

        // Locked out in the rain (tavern, outside, rain on top): the tavern's music still plays,
        // heard through the wall of the scene above it, the candle still shows, and the rain on
        // top turns the fire down.
        let mix = target_mix(&project);
        assert_eq!(mix.music_entry.as_ref(), Some(&project.stack[0].id));
        assert!(mix.video.is_some());
        assert_eq!(mix.music_rooms.outside, ["env-wall"]);
        let fire = mix.ambience[sound_named(&project, "Fireplace")];
        let rain = mix.ambience[sound_named(&project, "Heavy rain")];
        assert!(fire < 0.7, "the rain above should duck the fire");
        assert_eq!(rain, 0.8);

        // Ambush on the road: the battle music on top wins over the road's.
        load_preset(&mut project, 1);
        assert_eq!(target_mix(&project).music_entry.as_deref(), Some("e2"));
    }

    /// The real bundled files: each sound decodes (so the tour never meets a file the audio
    /// engine can't play) and each video or picture is there.
    #[test]
    fn every_bundled_file_is_there_and_every_sound_decodes() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/sample");
        for (file, ..) in SOUNDS {
            let peaks = crate::waveform::compute(&sample.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            assert!(peaks.duration_ms > 100, "{file} is {} ms", peaks.duration_ms);
        }
        for (file, ..) in VIDEOS {
            assert!(sample.join(file).is_file(), "{file} is missing");
        }
    }

    #[test]
    fn missing_sample_folder_is_an_error() {
        let root = TempDir::new();
        let dir = storage::create_project(&root.0, "Sample", ProjectDefaults::default()).unwrap();
        let mut project = storage::load_project(&dir).unwrap();
        assert!(fill_sample_project(&dir, &root.0.join("nope"), &mut project).is_err());
    }
}
