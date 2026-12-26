mod app_id;
mod app_menu;
mod audio;
mod bundle;
mod commands;
mod crop;
mod desktop;
mod downloads;
mod flatpak;
mod grimoire;
mod history;
mod logging;
mod media_controls;
mod mini_player;
mod loudness;
mod mix;
mod prefs;
mod project;
mod relocate;
mod sample;
mod state;
mod storage;
mod themes;
mod trash_bin;
mod updates;
mod tools;
mod video;
mod video_convert;
mod video_encoders;
mod video_window;
mod waveform;

use std::{
    path::PathBuf,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

use audio::AudioEngine;
use state::{AppState, SAVE_DELAY, emit_state};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent, path::BaseDirectory};

/// Inside the AppImage, gives GStreamer (which WebKit plays video with) a registry file of its
/// own. GStreamer caches the list of plugins it found in one file per user, shared by every
/// program. The AppImage's GStreamer only sees the plugins bundled with it (and the AppImage's
/// folder changes on every launch), so with the shared file each launch would replace the
/// system's list, and the next GStreamer program would have to scan everything again.
/// Child processes (WebKit's web process) inherit the variable.
#[cfg(target_os = "linux")]
fn private_gstreamer_registry() {
    // `APPIMAGE` is set by the AppImage runtime; a user's own setting wins.
    if std::env::var_os("APPIMAGE").is_none() || std::env::var_os("GST_REGISTRY_1_0").is_some() {
        return;
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache")));
    let Some(cache) = cache else { return };
    let dir = cache.join(app_id::APP_ID);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    // `set_var` is `unsafe` since Rust 2024: changing the environment while another thread
    // reads it is undefined behaviour in C's libc. This runs first thing in `run`, before
    // Tauri, GTK or our logging start any threads, so nothing else can be reading it.
    unsafe { std::env::set_var("GST_REGISTRY_1_0", dir.join("gstreamer-registry.bin")) };
}

/// Chooses which of NVIDIA's hardware video decoders (GStreamer's nvcodec plugin) WebKit may
/// use, through `GST_PLUGIN_FEATURE_RANK`: a list of `element:rank` pairs, inherited by WebKit's
/// web process. Rank 0 means "never pick it on your own"; 257 is one above the software
/// decoders (libvpx's `vp9dec` is 256), so GStreamer prefers it. Any value the user set is kept
/// after ours, so it wins where both name the same element.
///
/// - GPU decoding off (Preferences › Video, decision 0052): all of them ranked out, as in
///   decision 0047.
/// - On, with GStreamer before 1.22 (Ubuntu 22.04, the AppImage): nvcodec has two decoders per
///   codec. The older `nvvp9dec` ranks highest, and froze or lagged after jumps into a video
///   (resuming it when a scene comes back). The newer `nvvp9sldec`, built on GStreamer's common
///   decoder code, ranks below the software decoders and was never used. So the older ones are
///   ranked out and the newer ones in (decision 0057).
/// - On, with GStreamer 1.22 or newer: the newer decoders took over the plain names
///   (`nvvp9dec`) and the old ones are gone, so GStreamer's own ranks are right.
#[cfg(target_os = "linux")]
fn nvidia_decoder_ranks(gpu_decode: bool) {
    let ours = if !gpu_decode {
        "nvvp8dec:0,nvvp8sldec:0,nvvp9dec:0,nvvp9sldec:0,nvav1dec:0,nvav1sldec:0"
    } else if gstreamer_version().is_some_and(|v| v < (1, 22)) {
        "nvvp8dec:0,nvvp9dec:0,nvvp8sldec:257,nvvp9sldec:257"
    } else {
        return;
    };
    let value = match std::env::var("GST_PLUGIN_FEATURE_RANK") {
        Ok(theirs) if !theirs.is_empty() => format!("{ours},{theirs}"),
        _ => ours.to_string(),
    };
    // See private_gstreamer_registry for why this is `unsafe` and why it's fine here.
    unsafe { std::env::set_var("GST_PLUGIN_FEATURE_RANK", value) };
}

/// The (major, minor) version of the GStreamer WebKit will use, or None if it can't be loaded.
/// WebKitGTK links GStreamer, so it's the library the dynamic loader finds first: the system's,
/// or inside the AppImage the bundled one (its library folder comes first in the search path).
#[cfg(target_os = "linux")]
fn gstreamer_version() -> Option<(u32, u32)> {
    // `dlopen` loads a shared library at run time and `dlsym` finds a function in it by name,
    // like LoadLibrary/GetProcAddress on Windows. Both are C calls, hence `unsafe`: Rust can't
    // check that the function really has the signature we give it. `gst_version` is
    // `void gst_version(guint *major, guint *minor, guint *micro, guint *nano)` and works before
    // GStreamer is initialised. The library stays loaded (WebKit loads it anyway).
    unsafe {
        let lib = libc::dlopen(c"libgstreamer-1.0.so.0".as_ptr(), libc::RTLD_LAZY);
        if lib.is_null() {
            return None;
        }
        let symbol = libc::dlsym(lib, c"gst_version".as_ptr());
        if symbol.is_null() {
            return None;
        }
        let gst_version: extern "C" fn(*mut u32, *mut u32, *mut u32, *mut u32) = std::mem::transmute(symbol);
        let (mut major, mut minor, mut micro, mut nano) = (0, 0, 0, 0);
        gst_version(&mut major, &mut minor, &mut micro, &mut nano);
        Some((major, minor))
    }
}

/// Whether this run lets NVIDIA's GStreamer decoders play videos (decision 0052), as read from
/// the preferences at start. WebKit's processes take the environment when they start, so a
/// change applies from the next start; the UI compares this with the preference to say so.
static GPU_DECODE_ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Where `preferences.json` lives, worked out before Tauri runs (it can't tell us yet): the
/// same folder Tauri's `config_dir()` gives on Linux, `$XDG_CONFIG_HOME` or `~/.config`.
#[cfg(target_os = "linux")]
fn early_config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("comilito"))
}

/// What Preferences › Video shows about GPU decoding (decision 0052).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct GpuDecode {
    /// Whether the setting means anything here: Linux, the AppImage included (it carries
    /// NVIDIA's decoder plugin, decision 0053). Elsewhere the webview decodes on the GPU by itself.
    available: bool,
    /// Whether this run uses the GPU decoders.
    active: bool,
}

#[tauri::command]
fn gpu_decode() -> GpuDecode {
    GpuDecode {
        available: cfg!(target_os = "linux"),
        active: *GPU_DECODE_ACTIVE.get().unwrap_or(&false),
    }
}

// On Android this function becomes the app's entry point; on desktop main.rs calls it.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // First, while this is the only thread (see the functions for why that matters).
    #[cfg(target_os = "linux")]
    {
        private_gstreamer_registry();
        flatpak::webkit_renderer_workaround();
        let gpu_decode = early_config_dir().is_some_and(|dir| prefs::load(&dir).video.gpu_decode);
        let _ = GPU_DECODE_ACTIVE.set(gpu_decode);
        nvidia_decoder_ranks(gpu_decode);
    }
    // Before anything else, so a crash during startup leaves a trace (see logging.rs).
    #[cfg(target_os = "linux")]
    logging::capture_stderr(app_id::APP_ID);
    logging::log_panics();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Opens web links (About page) in the user's browser instead of inside the app.
        .plugin(tauri_plugin_opener::init())
        // Remembers the window's size, position and maximised state between launches (saved
        // when the app closes, restored when the window is created). Not visibility or
        // decorations: those always come from tauri.conf.json.
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .build(),
        )
        // In-app updates (decision 0071); used only from Rust (updates.rs), so the webview gets
        // no permissions for it.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // `setup` runs once the app exists, so we can ask Tauri for OS folders.
        .setup(|app| {
            // Before its page can ask for a video (decision 0056).
            if let Some(main) = app.get_webview_window("main") {
                video::allow_local_media(&main);
            }
            let data_dir = app.path().app_data_dir()?;
            logging::init(&data_dir.join("logs"));

            let config_dir = app.path().config_dir()?.join("comilito");
            let prefs = prefs::load(&config_dir);

            // Without audio output the app is useless, so refuse to start with a clear message
            // (in the log too: it may have been started without a terminal).
            let (engine, warning) = AudioEngine::new(prefs.playback.output_device.as_deref())
                .inspect_err(|e| logging::error(&format!("can't start: {e}")))?;
            if let Some(warning) = warning {
                logging::warn(&warning);
            }

            // Some systems don't define a Documents folder (on Linux, no XDG_DOCUMENTS_DIR in
            // user-dirs.dirs). Fall back to ~/Documents rather than refusing to start.
            // `.or_else(...)` tries the second lookup only if the first returned an error.
            let documents = app
                .path()
                .document_dir()
                .or_else(|_| app.path().home_dir().map(|home| home.join("Documents")))?;
            let default_projects_root = documents.join("Comilito");
            let backups_dir = data_dir.join("backups");
            // Older versions kept backups in `<projects folder>/Backups`. Move them in the
            // background (it may copy across disks); new backups already go to the new place.
            let projects_root = prefs.projects_folder.clone().unwrap_or_else(|| default_projects_root.clone());
            let migrate_to = backups_dir.clone();
            thread::spawn(move || match relocate::migrate_backups(&projects_root, &migrate_to) {
                Ok(0) => {}
                Ok(n) => logging::info(&format!("Moved {n} backups to {}", migrate_to.display())),
                Err(e) => logging::error(&format!("could not move the old backups: {e}")),
            });
            // Where the bundled sample audio was installed (`bundle.resources` in
            // tauri.conf.json). In development that's next to the debug binary.
            let sample_dir = app
                .path()
                .resolve("sample", BaseDirectory::Resource)
                .ok()
                .filter(|p| p.is_dir());

            // Hands ownership of the state to Tauri, which shares it with every command.
            let tools_dir = tools::tools_dir(&data_dir);
            // A channel: the sending half wakes the download worker, which owns the other half.
            let (download_wakeup, download_queue) = mpsc::channel();
            let (conversion_wakeup, conversion_queue) = mpsc::channel();
            // Downloads cut off by quitting last time; each resumes when its project opens.
            let waiting_downloads = downloads::load_saved(&data_dir, &app.path().app_cache_dir()?);
            app.manage(Mutex::new(AppState {
                engine,
                prefs,
                config_dir,
                default_projects_root,
                backups_dir: backups_dir.clone(),
                moving_projects: false,
                sample_dir,
                open: None,
                tools_dir,
                downloads: Vec::new(),
                download_wakeup: Some(download_wakeup),
                waiting_downloads,
                download_process: None,
                data_dir: data_dir.clone(),
                backing_up: false,
                quitting: false,
                conversions: Vec::new(),
                video_encoders: None,
                conversion_wakeup: Some(conversion_wakeup),
                conversion_process: None,
                waiting_conversions: video_convert::load_saved(&data_dir),
                video_offers: Default::default(),
                video_window_open: false,
                video_effect: None,
                video_positions: Default::default(),
                positions_saved: Instant::now(),
                waveforms: Vec::new(),
            }));

            // `app.handle().clone()` gives the thread its own handle to the app. The thread
            // outlives this function, so it can't borrow anything from here: `move` makes the
            // closure take ownership of what it uses.
            let handle = app.handle().clone();
            thread::spawn(move || ticker(handle));
            let handle = app.handle().clone();
            thread::spawn(move || desktop::watch(handle));
            let handle = app.handle().clone();
            thread::spawn(move || downloads::worker(handle, download_queue));
            let handle = app.handle().clone();
            thread::spawn(move || video_convert::worker(handle, conversion_queue));
            media_controls::start(app.handle());
            Ok(())
        })
        // Closing the main window quits the app. If that would cut off work (downloads, a
        // backup...), the close is held back and the UI asks first (`confirm_quit`).
        .on_window_event(|window, event| {
            // The video window closed (its ✕, or the header button): tell the main window.
            if let WindowEvent::Destroyed = event
                && window.label() == video_window::LABEL
            {
                let state = window.state::<Mutex<AppState>>();
                if let Ok(mut s) = state.lock() {
                    s.video_window_open = false;
                    // A video effect playing in it ends with it, and so does its sound's
                    // ducking (decision 0086).
                    s.video_effect = None;
                    s.video_effect_changed();
                    emit_state(window.app_handle(), &s, Vec::new());
                }
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == "main"
            {
                let state = window.state::<Mutex<AppState>>();
                let Ok(mut s) = state.lock() else { return };
                if s.quitting {
                    return;
                }
                let work = s.busy_work();
                if s.prefs.behaviour.warn_on_quit && !work.is_empty() {
                    api.prevent_close();
                    let _ = window.emit("quit-requested", work);
                } else {
                    s.quitting = true;
                    // The app only exits once every window is closed.
                    video_window::close(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::confirm_quit,
            app_menu::app_menu_status,
            app_menu::add_to_app_menu,
            app_menu::remove_from_app_menu,
            updates::check_for_update,
            updates::install_update,
            gpu_decode,
            mini_player::mini_player,
            mini_player::set_mini_player,
            mini_player::set_mini_on_top,
            video::add_videos,
            video::update_videos,
            video::duplicate_video,
            video::remove_video,
            video::move_videos,
            video::reveal_video,
            video::relink_video,
            video::add_video_to_scene,
            video::video_file_urls,
            video_convert::convert_videos,
            video_convert::trim_video,
            video_convert::cancel_conversion,
            video_convert::clear_conversions,
            video_convert::list_conversions,
            video_convert::video_encoders,
            video_window::toggle_video_window,
            video_window::show_video_window,
            video_window::list_screens,
            video_window::set_video_screen,
            video_window::set_video_fullscreen,
            video_window::play_video_effect,
            video_window::video_effect_ended,
            video_window::save_video_position,
            video_window::video_positions,
            commands::app_version,
            commands::get_state,
            commands::get_preferences,
            commands::set_preferences,
            commands::list_output_devices,
            commands::desktop_appearance,
            commands::list_user_themes,
            commands::save_user_theme,
            commands::delete_user_theme,
            commands::import_theme,
            commands::export_theme,
            commands::read_theme_asset,
            commands::add_theme_file,
            commands::list_projects,
            commands::projects_folder,
            commands::duplicate_project,
            commands::show_projects_folder,
            commands::forget_project,
            commands::move_projects_folder,
            commands::create_project,
            commands::create_tour_project,
            commands::open_project,
            commands::close_project,
            commands::reload_project,
            commands::delete_project,
            commands::keep_my_version,
            commands::rename_project,
            commands::export_project,
            commands::import_project,
            commands::backups_folder,
            commands::relink_from_folder,
            commands::relink_sound,
            commands::set_master_volume,
            commands::set_category_volume,
            commands::set_project_defaults,
            commands::set_backup_settings,
            commands::reset_project_defaults,
            commands::add_sounds,
            commands::import_dropped_file,
            commands::update_sounds,
            commands::remove_sound,
            commands::duplicate_sound,
            commands::preview_sound,
            commands::preview_range,
            commands::preview_position,
            commands::log_message,
            commands::open_log_file,
            commands::forget_all_data,
            commands::stop_preview,
            commands::create_environment,
            commands::update_environment,
            commands::delete_environment,
            commands::restore_environments,
            commands::preview_environment,
            commands::sound_waveform,
            commands::crop_sound,
            commands::tools_status,
            commands::install_tools,
            commands::tools_update_available,
            commands::remove_tools,
            commands::probe_url,
            commands::start_download,
            commands::cancel_download,
            commands::clear_downloads,
            commands::list_downloads,
            commands::toggle_effect,
            commands::move_sounds,
            commands::create_folder,
            commands::rename_folder,
            commands::delete_folder,
            commands::open_audio_folder,
            commands::reveal_sound,
            commands::create_scene,
            commands::update_scene,
            commands::duplicate_scene,
            commands::scene_set_group,
            commands::delete_scene,
            commands::set_layer_volume,
            commands::add_sound_to_scene,
            commands::remove_sound_from_scene,
            commands::remove_missing_sounds,
            commands::stack_insert,
            commands::stack_move,
            commands::stack_remove,
            commands::stack_set_enabled,
            commands::stack_switch,
            commands::scene_hotkey,
            commands::preset_save,
            commands::preset_update,
            commands::preset_set_entries,
            commands::preset_load,
            commands::preset_insert,
            commands::preset_rename,
            commands::preset_duplicate,
            commands::preset_set_group,
            commands::preset_delete,
            commands::grimoire_folder_create,
            commands::grimoire_folder_rename,
            commands::grimoire_folder_move,
            commands::grimoire_folder_delete,
            commands::stack_clear,
            commands::undo,
            commands::redo,
            commands::toggle_play,
            commands::skip_music,
            commands::stop_all,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    // `run` takes a closure that sees every app event. We only care about exiting:
    // save the project so the last changes aren't lost.
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            shut_down(app);
        }
    });
}

/// What has to happen before the process ends: stop child processes and save the project.
/// Runs on the normal exit, and also just before a Windows update starts its installer, which
/// ends the process without one (updates.rs).
pub(crate) fn shut_down(app: &AppHandle) {
    let state = app.state::<Mutex<AppState>>();
    if let Ok(mut s) = state.lock() {
        s.quitting = true;
        // A child process outlives its parent; stop a running yt-dlp (and the ffmpeg
        // it may have started) so they don't keep writing into the folder the download
        // resumes from next time.
        // The same for an ffmpeg converting a video (its working file is cleaned up the
        // next time the project opens).
        for process in [s.download_process.take(), s.conversion_process.take()].into_iter().flatten() {
            if let Ok(mut child) = process.lock() {
                tools::kill_tree(&mut child);
            }
        }
        if let Err(e) = s.close_project() {
            eprintln!("could not save on exit: {e}");
        }
    }
}

/// Slow work the ticker found to do. It's done *after* unlocking the state, so a big
/// backup or hash never freezes the UI or the commands.
enum SlowJob {
    Backup {
        dir: PathBuf,
        project: Box<project::Project>,
        backups_dir: PathBuf,
    },
    /// Fingerprint the file of a sound or a video (`id` is either's).
    Hash {
        id: String,
        path: PathBuf,
        size: u64,
    },
    /// Measure loudness for normalization (see loudness.rs).
    Analyze {
        sound_id: String,
        path: PathBuf,
    },
    /// Look at a video with ffprobe (see video_convert.rs).
    ProbeVideo {
        video_id: String,
        path: PathBuf,
        ffprobe: PathBuf,
    },
}

/// Runs forever on its own thread, a few times per second:
/// - moves music playlists to the next track when one ends,
/// - saves the project a moment after the last change,
/// - notices when comilito.json was changed by another program,
/// - makes backups every N minutes and hashes audio files, one at a time, off the lock,
/// - tells the UI when what's audible changed.
fn ticker(app: AppHandle) {
    const TICK: Duration = Duration::from_millis(250);
    const DISK_CHECK: Duration = Duration::from_secs(2);
    let mut last_disk_check = Instant::now();
    let mut last_info = None;
    let mut last_hashing_remaining = 0;
    let mut last_analyzing_remaining = 0;

    loop {
        thread::sleep(TICK);
        let state = app.state::<Mutex<AppState>>();

        // ---- Quick work, with the state locked ----
        let job = {
            let Ok(mut s) = state.lock() else {
                return;
            };
            let mut problems = Vec::new();
            let mut changed = false;
            let mut job = None;
            let mut disk_changed = false;
            let mut new_videos: Vec<String> = Vec::new();
            let ffprobe = tools::ffprobe_path(&s.tools_dir);
            let backups_dir = s.backups_root();

            // Borrow the two fields separately (see `AppState::project_changed`).
            let s_ref = &mut *s;
            if let Some(open) = &mut s_ref.open {
                problems.extend(s_ref.engine.tick(&open.project, &open.dir, &open.mix));

                if open.dirty_since.is_some_and(|t| t.elapsed() >= SAVE_DELAY) {
                    if let Err(e) = storage::save_project(&open.dir, &open.project) {
                        problems.push(format!("could not save: {e}"));
                    }
                    open.dirty_since = None;
                    open.known_file_time = storage::project_file_modified(&open.dir);
                }

                if last_disk_check.elapsed() >= DISK_CHECK {
                    last_disk_check = Instant::now();
                    let on_disk = storage::project_file_modified(&open.dir);
                    if on_disk != open.known_file_time && !open.changed_on_disk {
                        open.changed_on_disk = true;
                        changed = true;
                    }

                    // Audio files added or removed outside the app (file manager, sync tool).
                    let refresh = open.refresh_from_disk();
                    if refresh.added > 0 {
                        problems.push(format!(
                            "Added {} new sound{} found in the project folder.",
                            refresh.added,
                            if refresh.added == 1 { "" } else { "s" }
                        ));
                    }
                    if !refresh.new_videos.is_empty() {
                        let n = refresh.new_videos.len();
                        new_videos = refresh.new_videos.clone();
                        problems.push(format!(
                            "Added {n} new video{} found in the project folder.",
                            if n == 1 { "" } else { "s" }
                        ));
                    }
                    if refresh.added > 0 || !refresh.new_videos.is_empty() || refresh.missing_changed {
                        disk_changed = true;
                    }
                }

                let interval = Duration::from_secs(open.project.backups.interval_minutes.max(1) as u64 * 60);
                if open.changed_since_backup && open.last_backup.elapsed() >= interval {
                    open.changed_since_backup = false;
                    open.last_backup = Instant::now();
                    s_ref.backing_up = true;
                    job = Some(SlowJob::Backup {
                        dir: open.dir.clone(),
                        project: Box::new(open.project.clone()),
                        backups_dir,
                    });
                } else if let Some(video) = ffprobe.as_ref().and_then(|_| {
                    open.project.videos.iter().find(|v| {
                        v.info.is_none() && !open.missing.contains(&v.id) && !open.analysis_failed.contains(&v.id)
                    })
                }) {
                    // Before loudness: a new video may need converting, which takes a while.
                    job = Some(SlowJob::ProbeVideo {
                        video_id: video.id.clone(),
                        path: storage::absolute_audio_path(&open.dir, &video.file),
                        ffprobe: ffprobe.clone().unwrap_or_default(),
                    });
                } else if let Some(sound) = open.next_to_analyze() {
                    // Loudness before hashes: it changes how things sound, hashes don't.
                    job = Some(SlowJob::Analyze {
                        sound_id: sound.id.clone(),
                        path: storage::absolute_audio_path(&open.dir, &sound.file),
                    });
                } else if let Some((id, file)) = open
                    .project
                    .files()
                    .find(|(id, file)| file.sha256.is_none() && !open.missing.iter().any(|m| m == id))
                {
                    // Sounds and videos alike (videos since decision 0039's follow-up).
                    job = Some(SlowJob::Hash {
                        id: id.to_string(),
                        path: storage::absolute_audio_path(&open.dir, file),
                        size: file.size,
                    });
                }
            }

            if !new_videos.is_empty() {
                video_convert::note_new(&mut s, &new_videos, video_convert::Origin::Folder);
            }
            // Nothing left to look at: offer the videos that may not play (decision 0035).
            if !matches!(job, Some(SlowJob::ProbeVideo { .. })) {
                video_convert::flush_offer(&app, &mut s);
            }
            if disk_changed {
                // Marks the project for saving (new sounds) and re-applies the mix.
                let change = crate::history::Change::Kept;
                problems.extend(s.project_changed(change, Duration::from_millis(500)));
                changed = true;
            }

            let snapshot = s.snapshot();
            if last_info.as_ref() != Some(&snapshot.playback)
                || last_hashing_remaining != snapshot.hashing_remaining
                || last_analyzing_remaining != snapshot.analyzing_remaining
            {
                last_info = Some(snapshot.playback);
                last_hashing_remaining = snapshot.hashing_remaining;
                last_analyzing_remaining = snapshot.analyzing_remaining;
                changed = true;
            }
            if changed || !problems.is_empty() {
                emit_state(&app, &s, problems);
            }
            job
            // The lock guard `s` is dropped here, at the end of the block.
        };

        // ---- Slow work, with the state unlocked ----
        match job {
            Some(SlowJob::Backup { dir, project, backups_dir }) => {
                let result = bundle::write_backup(&dir, &project, &backups_dir);
                if let Ok(mut s) = state.lock() {
                    s.backing_up = false;
                }
                match result {
                    Ok(path) => logging::info(&format!("Backup written: {}", path.display())),
                    Err(e) => {
                        logging::error(&format!("Backup failed: {e}"));
                        let _ = app.emit("notice", format!("Backup failed: {e}"));
                    }
                }
            }
            Some(SlowJob::Hash { id, path, size }) => {
                let result = bundle::sha256_file(&path);
                // Lock again only to store the result, and only if the sound (or video) still
                // refers to the same file (it may have been removed or relinked meanwhile).
                if let Ok(mut s) = state.lock()
                    && let Some(open) = &mut s.open
                {
                    match result {
                        Ok(hash) => {
                            if let Some(file) = open.project.file_mut(&id)
                                && file.size == size
                                && file.sha256.is_none()
                            {
                                file.sha256 = Some(hash);
                                open.dirty_since.get_or_insert_with(Instant::now);
                            }
                        }
                        // Unreadable: treat it as missing so we don't retry forever.
                        Err(_) => {
                            if !open.missing.contains(&id) {
                                open.missing.push(id);
                            }
                        }
                    }
                }
            }
            Some(SlowJob::Analyze { sound_id, path }) => {
                let result = loudness::measure(&path);
                if let Ok(mut s) = state.lock() {
                    let mut problems = Vec::new();
                    if let Some(open) = &mut s.open {
                        match result {
                            Ok(measured) => {
                                if let Some(sound) = open.project.sound_mut(&sound_id)
                                    && sound.file.needs_analysis()
                                {
                                    sound.file.loudness = Some(measured);
                                }
                            }
                            Err(e) => {
                                open.analysis_failed.push(sound_id);
                                problems.push(format!("Couldn't measure loudness: {e}"));
                            }
                        }
                    }
                    // Re-apply the mix so a playing sound glides to its normalized volume.
                    let change = crate::history::Change::Kept;
                    problems.extend(s.project_changed(change, Duration::from_secs(1)));
                    emit_state(&app, &s, problems);
                }
            }
            Some(SlowJob::ProbeVideo { video_id, path, ffprobe }) => {
                let result = video_convert::probe(&ffprobe, &path);
                if let Ok(mut s) = state.lock() {
                    let mut problems = Vec::new();
                    match result {
                        Ok(info) => {
                            video_convert::probed(&mut s, &video_id, &info);
                            if let Some(open) = &mut s.open
                                && let Some(video) = open.project.video_mut(&video_id)
                            {
                                video.info = Some(info);
                                open.dirty_since.get_or_insert_with(Instant::now);
                            }
                        }
                        Err(e) => {
                            s.video_offers.fresh.remove(&video_id);
                            if let Some(open) = &mut s.open {
                                open.analysis_failed.push(video_id);
                            }
                            problems.push(format!("Couldn't read a video: {e}"));
                        }
                    }
                    emit_state(&app, &s, problems);
                }
            }
            None => {}
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    /// GStreamer is a build requirement on Linux (WebKitGTK links it), so it's always there.
    #[test]
    fn reads_the_gstreamer_version() {
        let (major, minor) = super::gstreamer_version().expect("libgstreamer-1.0 should load");
        assert_eq!(major, 1);
        assert!(minor >= 16, "got 1.{minor}");
    }
}
