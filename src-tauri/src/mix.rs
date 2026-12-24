//! The target mix: given the stack, what should be playing and how loud?
//! The rules are in docs/scenes.md ("The scene stack").
//!
//! This is a pure function (no audio, no files, no clock), so the tricky rules can be
//! unit tested directly. The audio engine then fades from whatever is playing to this.

use std::collections::HashMap;

use serde::Serialize;

use crate::project::{Category, OthersWhileSound, PerCategory, Project, Scene, VideoKind};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetMix {
    /// The stack entry whose music plays: the top-most enabled scene with music.
    pub music_entry: Option<String>,
    /// Ambience sound id → effective volume (after ducking). A sound appears once even if
    /// several scenes use it: the highest entry wins.
    pub ambience: HashMap<String, f32>,
    /// Effects pad: sound ids of every enabled scene, top scene first, without repeats.
    pub effects: Vec<String>,
    /// Stack entry id → effective volume of each of its scene's ambience layers (same order
    /// as `scene.ambience`), for the UI. Disabled entries are absent.
    pub layer_volumes: HashMap<String, Vec<f32>>,
    /// The scene whose category volumes are used: the top-most enabled one. `None` when no
    /// scene is enabled; the project's own category volumes are used then (decision 0028).
    pub volumes_scene: Option<String>,
    /// Music, ambience and effects track volumes.
    pub volumes: PerCategory<f32>,
    /// What the video window shows (decision 0035): the top-most enabled scene with videos.
    /// `None` (a black screen) when there's none, or a scene above hides it.
    pub video: Option<VideoTarget>,
    /// Video effects pad: video ids of every enabled scene, top scene first, without repeats.
    pub video_effects: Vec<String>,
    /// The room the pad's effects play in: the top-most enabled scene's environment (decision
    /// 0087). `None`: no room (dry), even if a scene below has one.
    pub environment: Option<String>,
    /// The rooms the music plays through (decision 0088).
    pub music_rooms: Rooms,
    /// Ambience sound id → the rooms it plays through. Absent: no room.
    pub rooms: HashMap<String, Rooms>,
    /// The sound of the video effect playing now, if it keeps one (decision 0086). Set by
    /// `video_effect_sound`, since which effect plays isn't part of the project.
    pub video_sound: Option<VideoSound>,
}

/// The rooms a sound plays through, one after the other (decision 0088): first the room of
/// the scene it comes from, then the outside rooms of every enabled scene above it that sets
/// one, which the audio engine folds into one (decision 0094). Church bells from a church
/// scene, under a small room with *Behind a wall* outside: the church's reverb, then muffled by
/// the wall. Environment ids; `None` or an empty list: that stage is dry.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rooms {
    pub own: Option<String>,
    /// Bottom to top. The same room can be there twice (two walls): it compounds.
    pub outside: Vec<String>,
}

/// A playing video effect's sound: how loud the video window plays it, and how much each
/// category track is turned down meanwhile.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSound {
    pub video_id: String,
    /// The `<video>` element's volume, 0 to 1: the master volume times the Ambience volume of
    /// the scene the effect comes from. (A volume here is already a linear amplitude: see
    /// `audio::to_decibels`.)
    pub volume: f32,
    /// Multipliers for the music, ambience and effects tracks while it plays.
    pub others: PerCategory<f32>,
}

/// A scene's video playlist with every inherited setting filled in.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoTarget {
    pub entry_id: String,
    pub scene_id: String,
    pub videos: Vec<String>,
    pub shuffle: bool,
    pub switch_minutes: u32,
    pub resume: bool,
}

/// Computes the target mix from the project's stack.
pub fn target_mix(project: &Project) -> TargetMix {
    // Pair each enabled entry with its scene, bottom to top. Entries whose scene is gone
    // are skipped (they're cleaned up elsewhere).
    // `filter_map` is filter + map in one: the closure returns `Some(x)` to keep `x`.
    let enabled: Vec<(&str, &Scene)> = project
        .stack
        .iter()
        .filter(|e| e.enabled)
        .filter_map(|e| project.scene(&e.scene).map(|s| (e.id.as_str(), s)))
        .collect();

    // Music: walk from the top (`.rev()`) and stop at the first scene that has music or
    // blocks it (`blocks_music`, or `mutes_below`). If that scene blocks music without having
    // any, nothing plays.
    let has_music = |scene: &Scene| scene.music.as_ref().is_some_and(|m| !m.tracks.is_empty());
    let music_entry = enabled
        .iter()
        .rev()
        .find(|(_, scene)| has_music(scene) || scene.blocks_music || scene.mutes_below)
        .filter(|(_, scene)| has_music(scene))
        .map(|(entry_id, _)| entry_id.to_string());

    // Category volumes: the top-most enabled scene decides them for every sound playing,
    // including music coming from a scene below it.
    let top = enabled.last().map(|(_, scene)| *scene);

    let mut mix = TargetMix {
        music_entry,
        volumes_scene: top.map(|scene| scene.id.clone()),
        volumes: match top {
            Some(scene) => project.scene_volumes(scene),
            None => project.default_volumes(),
        },
        ..Default::default()
    };

    // Ambience, bottom to top, so a higher entry overwrites a lower one for the same sound.
    for (i, (entry_id, scene)) in enabled.iter().enumerate() {
        let scenes_above = &enabled[i + 1..];
        let mut volumes = Vec::with_capacity(scene.ambience.len());

        for layer in &scene.ambience {
            let base = layer
                .volume
                .or_else(|| project.sound(&layer.sound).and_then(|s| s.volume))
                .unwrap_or(project.defaults.sound_volume);

            // Multiply by the duck level of every scene above that ducks this layer. A scene
            // that mutes everything below counts as a duck level of 0, whatever its own.
            let ducking: f32 = scenes_above
                .iter()
                // A scene with ambience of its own ducks all the ambience below it (decision
                // 0076); one without ducks only if asked to (`ducks_all`) or if it mutes.
                .filter(|(_, above)| above.mutes_below || above.ducks_all || !above.ambience.is_empty())
                .map(|(_, above)| if above.mutes_below { 0.0 } else { project.scene_duck_level(above) })
                .product();

            let volume = base * ducking;
            volumes.push(volume);
            mix.ambience.insert(layer.sound.clone(), volume);
        }
        mix.layer_volumes.insert(entry_id.to_string(), volumes);
    }

    // Layers too quiet to hear leave the mix, so they stop (fading out) and free their rooms
    // instead of playing unheard; they start again once they're louder (decision 0095). Their
    // category volume counts, the master volume doesn't. `layer_volumes` keeps them, so the
    // interface still shows how far down they are.
    let floor = project.defaults.stop_below;
    mix.ambience.retain(|id, volume| {
        let category = project.sound(id).map_or(Category::Ambience, |s| s.category);
        *volume * *mix.volumes.get(category) >= floor
    });

    // Effects, top scene first, each sound once.
    for (_, scene) in enabled.iter().rev() {
        for id in &scene.effects {
            if !mix.effects.contains(id) {
                mix.effects.push(id.clone());
            }
        }
        for id in &scene.video_effects {
            if !mix.video_effects.contains(id) {
                mix.video_effects.push(id.clone());
            }
        }
    }

    // The rooms (decisions 0087, 0088). An environment id is kept only if it still exists.
    let existing = |id: Option<&String>| {
        id.filter(|id| project.environment(id).is_some())
            .cloned()
    };
    if let Some(top) = top {
        // The pad's effects play in the top scene's room, whichever scene put them on the pad.
        mix.environment = existing(top.environment.as_ref());
        // A sound coming from the scene at `index` in `enabled`: its room, then the outside
        // rooms of every scene above it that sets one (decision 0094). A scene above left on
        // "keep" adds nothing: rain on top of a side room still hears the church through the
        // side room's wall.
        let rooms_from = |index: usize| {
            let (_, scene) = enabled[index];
            let outside = enabled[index + 1..]
                .iter()
                .filter_map(|(_, above)| existing(above.outside_environment.as_ref()))
                .collect();
            Rooms {
                own: existing(scene.environment.as_ref()),
                outside,
            }
        };

        if let Some(index) = enabled
            .iter()
            .position(|(entry_id, _)| Some(*entry_id) == mix.music_entry.as_deref())
        {
            mix.music_rooms = rooms_from(index);
        }
        let has = |scene: &Scene, id: &String| scene.ambience.iter().any(|layer| &layer.sound == id);
        for id in mix.ambience.keys() {
            // The highest scene that has the layer: the top one if it has it.
            // `rposition` is `position` searching from the end, so it finds the highest.
            if let Some(index) = enabled.iter().rposition(|(_, scene)| has(scene, id)) {
                let rooms = rooms_from(index);
                if rooms != Rooms::default() {
                    mix.rooms.insert(id.clone(), rooms);
                }
            }
        }
    }

    // Video: the same rule as music. The top-most scene with videos shows them; a scene above
    // without videos lets them through, unless it hides them.
    let has_videos = |scene: &Scene| scene.video.as_ref().is_some_and(|v| !v.videos.is_empty());
    let d = &project.defaults.video;
    mix.video = enabled
        .iter()
        .rev()
        .find(|(_, scene)| has_videos(scene) || scene.hides_video)
        .and_then(|(entry_id, scene)| {
            let playlist = scene.video.as_ref().filter(|v| !v.videos.is_empty())?;
            Some(VideoTarget {
                entry_id: entry_id.to_string(),
                scene_id: scene.id.clone(),
                videos: playlist.videos.clone(),
                shuffle: playlist.shuffle.unwrap_or(d.shuffle),
                switch_minutes: playlist.switch_minutes.unwrap_or(d.switch_minutes),
                resume: playlist.resume.unwrap_or(d.resume),
            })
        });

    mix
}

/// The sound of the video effect playing now (`effect`), if it keeps its sound (decision
/// 0086). Its volume follows the Ambience volume of the top-most enabled scene that has the
/// effect on its pad, or the mix's when none does (it was started and its scene then left).
pub fn video_effect_sound(project: &Project, mix: &TargetMix, effect: Option<&str>) -> Option<VideoSound> {
    let video = project.video(effect?)?;
    let with_sound = video.kind == VideoKind::Effect
        && video.sound
        && video.info.as_ref().is_none_or(|info| info.has_audio != Some(false));
    if !with_sound {
        return None;
    }
    let scene = project
        .stack
        .iter()
        .rev()
        .filter(|e| e.enabled)
        .filter_map(|e| project.scene(&e.scene))
        .find(|scene| scene.video_effects.contains(&video.id));
    let ambience = match scene {
        Some(scene) => project.scene_volumes(scene).ambience,
        None => mix.volumes.ambience,
    };
    let duck = video.sound_duck_level.unwrap_or(project.defaults.duck_level);
    let others = match video.while_sound {
        OthersWhileSound::Nothing => PerCategory { music: 1.0, ambience: 1.0, effects: 1.0 },
        OthersWhileSound::DuckMusic => PerCategory { music: duck, ambience: 1.0, effects: 1.0 },
        OthersWhileSound::MuteAll => PerCategory { music: 0.0, ambience: 0.0, effects: 0.0 },
    };
    Some(VideoSound {
        video_id: video.id.clone(),
        volume: (project.master_volume * ambience).clamp(0.0, 1.0),
        others,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{Layer, Playlist, ProjectDefaults, StackEntry};

    // Small builders so each test reads like the tables in docs/scenes.md.

    fn layer(sound: &str, volume: f32) -> Layer {
        Layer {
            sound: sound.into(),
            volume: Some(volume),
        }
    }

    fn scene(id: &str, music: &[&str], ambience: Vec<Layer>, effects: &[&str]) -> Scene {
        Scene {
            id: id.into(),
            name: id.into(),
            group: None,
            hotkey: None,
            music: if music.is_empty() {
                None
            } else {
                Some(Playlist {
                    tracks: music.iter().map(|s| s.to_string()).collect(),
                    shuffle: None,
                })
            },
            ambience,
            effects: effects.iter().map(|s| s.to_string()).collect(),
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
        }
    }

    /// The three scenes from the example in docs/scenes.md.
    fn example_project() -> Project {
        let mut p = Project::new("Test", ProjectDefaults::default());
        p.scenes = vec![
            scene("music", &["travel"], vec![], &[]),
            scene(
                "forest",
                &[],
                vec![
                    layer("birds", 0.8),
                    layer("wind", 0.5),
                    layer("stream", 0.4),
                ],
                &["twig"],
            ),
            scene(
                "combat",
                &["drums"],
                vec![
                    layer("clash", 0.8),
                    layer("goblins", 0.6),
                ],
                &["screech", "twig"],
            ),
        ];
        p
    }

    /// Sets the stack, bottom to top. `(scene id, enabled)`.
    fn set_stack(p: &mut Project, entries: &[(&str, bool)]) {
        p.stack = entries
            .iter()
            .enumerate()
            .map(|(i, (scene, enabled))| StackEntry {
                id: format!("e{i}"),
                scene: scene.to_string(),
                enabled: *enabled,
            })
            .collect();
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn only_the_top_scene_sets_the_rooms() {
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        assert_eq!(target_mix(&p).environment, None);

        // Forest's cave doesn't reach Combat above, which has no room.
        p.scenes[1].environment = Some("env-dungeon".into());
        assert_eq!(target_mix(&p).environment, None);

        p.scenes[2].environment = Some("env-church".into());
        assert_eq!(target_mix(&p).environment.as_deref(), Some("env-church"));

        // A disabled scene doesn't count, nor one naming an environment that's gone.
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", false)]);
        assert_eq!(target_mix(&p).environment.as_deref(), Some("env-dungeon"));
        p.scenes[1].environment = Some("env-deleted".into());
        assert_eq!(target_mix(&p).environment, None);
    }

    #[test]
    fn sounds_from_below_go_through_their_room_then_the_outside_one() {
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        p.scenes[1].environment = Some("env-dungeon".into());
        p.scenes[2].environment = Some("env-church".into());
        let rooms = |p: &Project, id: &str| {
            let r = target_mix(p).rooms.get(id).cloned().unwrap_or_default();
            (r.own, r.outside)
        };
        let some = |id: &str| Some(id.to_string());
        let none: Vec<String> = Vec::new();
        let list = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

        // Keep: Forest's layers stay in the cave; Combat's own are in the church.
        assert_eq!(rooms(&p, "birds"), (some("env-dungeon"), none.clone()));
        assert_eq!(rooms(&p, "clash"), (some("env-church"), none.clone()));

        // With an outside room, layers from below go through their room, then the outside one.
        p.scenes[2].outside_environment = Some("env-wall".into());
        assert_eq!(rooms(&p, "birds"), (some("env-dungeon"), list(&["env-wall"])));
        assert_eq!(rooms(&p, "clash"), (some("env-church"), none.clone()));

        // Effects aren't listed: they always play in the top scene's room.
        assert_eq!(rooms(&p, "twig"), (None, none.clone()));

        // The music the same way: Combat's drums are its own; Music's travel comes from below.
        p.scenes[0].environment = Some("env-tavern".into());
        let own_music = target_mix(&p).music_rooms;
        assert_eq!((own_music.own, own_music.outside), (some("env-church"), none.clone()));
        p.scenes[2].music = None;
        let travel = target_mix(&p).music_rooms;
        assert_eq!((travel.own, travel.outside), (some("env-tavern"), list(&["env-wall"])));

        // A top scene with no room leaves its own sounds dry.
        p.scenes[2].environment = None;
        assert_eq!(rooms(&p, "clash"), (None, none));
    }

    #[test]
    fn outside_rooms_of_every_scene_above_add_up() {
        // Music at the bottom, Forest in the middle with Behind a wall outside, Combat on top
        // left on keep: the music still comes through the wall (decision 0094).
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        p.scenes[2].music = None;
        p.scenes[1].outside_environment = Some("env-wall".into());
        let list = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

        assert_eq!(target_mix(&p).music_rooms.outside, list(&["env-wall"]));
        // The middle scene's own layers aren't below it: no outside room for them.
        assert!(target_mix(&p).rooms.get("birds").is_none_or(|r| r.outside.is_empty()));

        // The top scene sets one too: the music goes through both, bottom to top, and the
        // middle scene's layers through the top one's.
        p.scenes[2].outside_environment = Some("env-door".into());
        assert_eq!(target_mix(&p).music_rooms.outside, list(&["env-wall", "env-door"]));
        assert_eq!(target_mix(&p).rooms["birds"].outside, list(&["env-door"]));

        // Turning the middle scene off takes its wall away.
        set_stack(&mut p, &[("music", true), ("forest", false), ("combat", true)]);
        assert_eq!(target_mix(&p).music_rooms.outside, list(&["env-door"]));
    }

    /// A video effect "boom" with sound, on Combat's pad.
    fn project_with_video_effect() -> Project {
        let mut p = example_project();
        let file = serde_json::from_value(serde_json::json!({"path": "video/effects/boom.webm", "size": 1, "modified": ""})).unwrap();
        let mut video = crate::video::new_video("Boom".into(), file, VideoKind::Effect);
        video.id = "boom".into();
        video.sound = true;
        p.videos.push(video);
        p.scenes[2].video_effects = vec!["boom".into()];
        p.scenes[2].volumes = Some(PerCategory { music: 1.0, ambience: 0.5, effects: 1.0 });
        p.master_volume = 0.8;
        set_stack(&mut p, &[("music", true), ("combat", true)]);
        p
    }

    #[test]
    fn a_video_effect_sound_plays_at_its_scenes_ambience_volume() {
        let mut p = project_with_video_effect();
        let mix = target_mix(&p);
        assert_eq!(video_effect_sound(&p, &mix, None), None);
        let sound = video_effect_sound(&p, &mix, Some("boom")).unwrap();
        assert!(approx(sound.volume, 0.8 * 0.5));
        // Ducking the music by default, at the project's duck level.
        assert!(approx(sound.others.music, p.defaults.duck_level));
        assert!(approx(sound.others.ambience, 1.0));

        p.videos[0].while_sound = OthersWhileSound::MuteAll;
        let sound = video_effect_sound(&p, &mix, Some("boom")).unwrap();
        assert_eq!((sound.others.music, sound.others.ambience, sound.others.effects), (0.0, 0.0, 0.0));
    }

    #[test]
    fn a_video_effect_without_sound_changes_nothing() {
        let mut p = project_with_video_effect();
        let mix = target_mix(&p);
        p.videos[0].sound = false;
        assert_eq!(video_effect_sound(&p, &mix, Some("boom")), None);
        // Asked for, but the file has no sound track.
        p.videos[0].sound = true;
        p.videos[0].info = Some(crate::project::VideoInfo {
            container: "webm".into(),
            codec: "vp9".into(),
            width: 1,
            height: 1,
            duration_ms: 1,
            plays_everywhere: true,
            has_audio: Some(false),
            audio_codec: None,
        });
        assert_eq!(video_effect_sound(&p, &mix, Some("boom")), None);
    }

    #[test]
    fn the_top_most_scene_with_videos_shows_them() {
        let mut p = example_project();
        p.scenes[0].video = Some(crate::project::VideoPlaylist { videos: vec!["dusk".into()], ..Default::default() });
        p.scenes[2].video = Some(crate::project::VideoPlaylist {
            videos: vec!["fire".into()],
            switch_minutes: Some(2),
            ..Default::default()
        });
        p.scenes[1].video_effects = vec!["flash".into()];
        set_stack(&mut p, &[("music", true), ("forest", true)]);

        // Forest has no videos: Music's show through, with the project's defaults.
        let mix = target_mix(&p);
        let video = mix.video.unwrap();
        assert_eq!((video.scene_id.as_str(), video.videos.as_slice()), ("music", &["dusk".to_string()][..]));
        assert_eq!((video.switch_minutes, video.resume, video.shuffle), (10, true, false));
        assert_eq!(mix.video_effects, ["flash"]);

        // Combat on top has its own, with its own switch interval.
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        let video = target_mix(&p).video.unwrap();
        assert_eq!(video.scene_id, "combat");
        assert_eq!(video.switch_minutes, 2);

        // A disabled scene doesn't count.
        set_stack(&mut p, &[("music", true), ("combat", false)]);
        assert_eq!(target_mix(&p).video.unwrap().scene_id, "music");
    }

    #[test]
    fn a_scene_can_hide_the_video_below() {
        let mut p = example_project();
        p.scenes[0].video = Some(crate::project::VideoPlaylist { videos: vec!["dusk".into()], ..Default::default() });
        p.scenes[1].hides_video = true;
        set_stack(&mut p, &[("music", true), ("forest", true)]);
        assert_eq!(target_mix(&p).video, None);
        set_stack(&mut p, &[("forest", true), ("music", true)]);
        assert!(target_mix(&p).video.is_some(), "only scenes above hide it");
    }

    #[test]
    fn empty_stack_plays_nothing() {
        let p = example_project();
        let mix = target_mix(&p);
        assert_eq!(mix.music_entry, None);
        assert!(mix.ambience.is_empty());
        assert!(mix.effects.is_empty());
        assert_eq!(mix.volumes_scene, None);
        assert_eq!(mix.volumes, p.default_volumes());
    }

    #[test]
    fn the_top_enabled_scene_sets_the_category_volumes() {
        let mut p = example_project();
        let forest_volumes = PerCategory {
            music: 0.2,
            ambience: 0.9,
            effects: 1.0,
        };
        p.scenes[1].volumes = Some(forest_volumes.clone());

        // The forest is on top: its volumes apply, also to the music from the scene below.
        set_stack(&mut p, &[("music", true), ("forest", true)]);
        let mix = target_mix(&p);
        assert_eq!(mix.volumes_scene.as_deref(), Some("forest"));
        assert_eq!(mix.volumes, forest_volumes);

        // Combat on top has no volumes of its own: the project's are used.
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        let mix = target_mix(&p);
        assert_eq!(mix.volumes_scene.as_deref(), Some("combat"));
        assert_eq!(mix.volumes, p.default_volumes());

        // A disabled scene on top doesn't count.
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", false)]);
        assert_eq!(target_mix(&p).volumes, forest_volumes);
    }

    #[test]
    fn documented_example_music_and_forest() {
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true)]);
        let mix = target_mix(&p);

        assert_eq!(mix.music_entry.as_deref(), Some("e0"));
        assert!(approx(mix.ambience["birds"], 0.8));
        assert!(approx(mix.ambience["wind"], 0.5));
        assert!(approx(mix.ambience["stream"], 0.4));
    }

    #[test]
    fn documented_example_with_combat_on_top() {
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        let mix = target_mix(&p);

        // Combat's music covers the travelling music.
        assert_eq!(mix.music_entry.as_deref(), Some("e2"));
        // Combat has ambience, so every forest layer below is ducked to 30%.
        assert!(approx(mix.ambience["birds"], 0.8 * 0.3));
        assert!(approx(mix.ambience["wind"], 0.5 * 0.3));
        assert!(approx(mix.ambience["stream"], 0.4 * 0.3));
        assert!(approx(mix.ambience["clash"], 0.8));
        assert!(approx(mix.ambience["goblins"], 0.6));
        // Effects: top scene first, no repeats.
        assert_eq!(mix.effects, vec!["screech", "twig"]);
    }

    #[test]
    fn disabling_the_top_scene_restores_the_mix_below() {
        let mut p = example_project();
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", false)]);
        let mix = target_mix(&p);

        assert_eq!(mix.music_entry.as_deref(), Some("e0"));
        assert!(approx(mix.ambience["stream"], 0.4));
        assert!(!mix.ambience.contains_key("clash"));
        assert!(!mix.layer_volumes.contains_key("e2"));
    }

    #[test]
    fn a_music_blocking_scene_silences_the_music_below() {
        let mut p = example_project();
        p.scenes[1].blocks_music = true; // the forest
        set_stack(&mut p, &[("music", true), ("forest", true)]);
        assert_eq!(target_mix(&p).music_entry, None);

        // Music above the blocker still plays.
        set_stack(&mut p, &[("music", true), ("forest", true), ("combat", true)]);
        assert_eq!(target_mix(&p).music_entry.as_deref(), Some("e2"));

        // A disabled blocker doesn't block.
        set_stack(&mut p, &[("music", true), ("forest", false)]);
        assert_eq!(target_mix(&p).music_entry.as_deref(), Some("e0"));
    }

    #[test]
    fn ducking_multiplies_and_uses_each_scenes_own_level() {
        let mut p = example_project();
        // Only the arithmetic here: the stream ends up quiet enough to stop otherwise.
        p.defaults.stop_below = 0.0;
        // Two more scenes above the forest: one at the default 0.3, one at 0.5.
        p.scenes.push(scene("rain", &[], vec![layer("drops", 1.0)], &[]));
        let mut quiet = scene("quiet", &[], vec![layer("hush", 0.2)], &[]);
        quiet.duck_level = Some(0.5);
        p.scenes.push(quiet);

        set_stack(&mut p, &[("forest", true), ("rain", true), ("quiet", true)]);
        let mix = target_mix(&p);

        assert!(approx(mix.ambience["stream"], 0.4 * 0.3 * 0.5));
        assert!(approx(mix.ambience["drops"], 1.0 * 0.5));
    }


    #[test]
    fn a_scene_without_ambience_ducks_nothing() {
        let mut p = example_project();
        // Travelling music on top of the forest: no ambience of its own, so nothing is ducked.
        set_stack(&mut p, &[("forest", true), ("music", true)]);
        let mix = target_mix(&p);

        assert!(approx(mix.ambience["stream"], 0.4));
        assert!(approx(mix.ambience["birds"], 0.8));
    }

    #[test]
    fn a_scene_without_ambience_that_ducks_all_ducks_the_ambience_below() {
        let mut p = example_project();
        p.scenes[0].ducks_all = true; // travelling music, which has no ambience
        set_stack(&mut p, &[("forest", true), ("music", true)]);
        let mix = target_mix(&p);

        assert!(approx(mix.ambience["stream"], 0.4 * 0.3));
        assert!(approx(mix.ambience["birds"], 0.8 * 0.3));
    }

    #[test]
    fn layers_too_quiet_to_hear_stop() {
        let mut p = example_project();
        p.defaults.duck_level = 0.15;
        p.scenes[2].volumes = Some(PerCategory { music: 1.0, ambience: 1.0, effects: 1.0 });
        set_stack(&mut p, &[("forest", true), ("combat", true)]);
        // Ducked to 15%: the stream (0.4) is at 6%, over the 5% floor.
        let mix = target_mix(&p);
        assert!(mix.ambience.contains_key("stream"));
        // Half the ambience volume in the top scene: the stream at 3% stops, the birds
        // (0.8, so 6%) play on.
        p.scenes[2].volumes = Some(PerCategory { music: 1.0, ambience: 0.5, effects: 1.0 });
        let mix = target_mix(&p);
        assert!(!mix.ambience.contains_key("stream"));
        assert!(mix.ambience.contains_key("birds"));
        // The top scene's own layers too, and nothing stops with the setting at 0.
        p.scenes[2].volumes = Some(PerCategory { music: 1.0, ambience: 0.01, effects: 1.0 });
        assert!(!target_mix(&p).ambience.contains_key("clash"));
        p.defaults.stop_below = 0.0;
        let mix = target_mix(&p);
        assert!(mix.ambience.contains_key("clash") && mix.ambience.contains_key("stream"));
    }

    #[test]
    fn a_scene_that_mutes_below_silences_music_and_ambience_only() {
        let mut p = example_project();
        // A rain scene with one layer, which mutes what's below whatever its duck level says.
        let mut rain = scene("rain", &[], vec![layer("drops", 1.0)], &["thunder"]);
        rain.mutes_below = true;
        rain.duck_level = Some(0.8);
        p.scenes.push(rain);

        set_stack(&mut p, &[("music", true), ("forest", true), ("rain", true)]);
        let mix = target_mix(&p);
        assert_eq!(mix.music_entry, None);
        // Every layer below is silent, not just ducked to its level: it stops (decision 0095),
        // and the interface still sees it at 0.
        assert!(!mix.ambience.contains_key("stream"));
        assert!(!mix.ambience.contains_key("birds"));
        assert_eq!(mix.layer_volumes["e1"], vec![0.0, 0.0, 0.0]);
        assert!(approx(mix.ambience["drops"], 1.0));
        // The effects pad still lists the effects of the scenes below.
        assert_eq!(mix.effects, vec!["thunder", "twig"]);

        // Scenes above it play and duck it as usual.
        set_stack(&mut p, &[("music", true), ("rain", true), ("combat", true)]);
        let mix = target_mix(&p);
        assert_eq!(mix.music_entry.as_deref(), Some("e2"));
        assert!(approx(mix.ambience["drops"], 1.0 * 0.3));

        // A muting scene's own music plays.
        p.scenes.last_mut().unwrap().music = Some(Playlist {
            tracks: vec!["storm-theme".into()],
            shuffle: None,
        });
        set_stack(&mut p, &[("music", true), ("rain", true)]);
        assert_eq!(target_mix(&p).music_entry.as_deref(), Some("e1"));
    }

    #[test]
    fn same_sound_in_two_entries_uses_the_highest() {
        let mut p = example_project();
        // The forest twice: the lower copy is ducked, the upper one isn't, and the upper wins.
        set_stack(&mut p, &[("forest", true), ("forest", true)]);
        let mix = target_mix(&p);

        assert!(approx(mix.ambience["stream"], 0.4));
        assert!(approx(mix.layer_volumes["e0"][2], 0.4 * 0.3));
        assert_eq!(mix.ambience.len(), 3);
    }

    #[test]
    fn layer_without_volume_uses_the_sound_then_the_default() {
        let mut p = example_project();
        p.scenes[1].ambience[2].volume = None; // stream
        p.defaults.sound_volume = 0.7;
        set_stack(&mut p, &[("forest", true)]);

        assert!(approx(target_mix(&p).ambience["stream"], 0.7));
    }
}
