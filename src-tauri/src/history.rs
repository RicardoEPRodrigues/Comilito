//! Undo and redo (decision 0092): snapshots of the whole project, one per change.
//!
//! Every change goes through `AppState::project_changed` (or `levels_changed`), which takes a
//! `Change` saying whether it can be undone and what to call it ("rename “Storm”"). An
//! undoable change pushes the project as it was before it — `History::base`, the project after
//! the previous recorded change — onto the undo list.
//!
//! A snapshot is a full copy (`Clone`) of `Project`. That's simple and can't miss anything; a
//! project is a few hundred KB at most, and the lists keep at most `LIMIT` steps.
//!
//! Undoing doesn't simply put the old copy back: some things in the project aren't the user's
//! edits and must survive (`restore`): what the background work found out about the files
//! (fingerprints, loudness, video info), when things were last used, and sounds and videos
//! added since by imports, downloads or the folder scan.

use std::{
    collections::HashSet,
    path::Path,
    time::{Duration, Instant},
};

use crate::project::Project;

/// How many steps are kept, each way.
const LIMIT: usize = 100;

/// Changes of the same kind made closer together than this are one step: a slider drag, or
/// typing in a field.
const MERGE_WINDOW: Duration = Duration::from_millis(1500);

/// What a change to the project is, for the history.
pub enum Change {
    /// A change that can be undone, named for the Undo button ("rename “Storm”").
    Edit(String),
    /// Like `Edit`, but merged with the step before it when that has the same `key` and was
    /// made a moment ago: dragging a slider is one step, not a hundred.
    Merge { label: String, key: String },
    /// An undoable change that moved files (`Moved`): undo moves them back, redo again.
    Moves { label: String, moves: Vec<FileMove> },
    /// Not undoable, but the steps before it still are: work done in the background, and
    /// additions (imports, downloads) that undoing past leaves in place (see `restore`).
    Kept,
    /// Can't be undone, and the steps before it can't be either: deleting a file, overwriting
    /// one. The history is cleared.
    ClearsHistory,
}

impl Change {
    /// `Change::Edit` from anything that turns into a `String` (a `&str`, a `format!`).
    pub fn edit(label: impl Into<String>) -> Change {
        Change::Edit(label.into())
    }

    pub fn merge(label: impl Into<String>, key: impl Into<String>) -> Change {
        Change::Merge { label: label.into(), key: key.into() }
    }
}

/// A file a step moved, as paths relative to the project folder.
#[derive(Debug, Clone, PartialEq)]
pub struct FileMove {
    pub from: String,
    pub to: String,
}

struct Step {
    label: String,
    /// The project before the step (in `undo`) or after it (in `redo`).
    project: Project,
    /// The files the step moved, `from` → `to` in the direction the step went.
    moves: Vec<FileMove>,
    /// For merging (`Change::Merge`).
    key: Option<String>,
    at: Instant,
}

pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The project after the last recorded change: the "before" of the next one.
    base: Project,
}

/// What `History::undo` or `redo` hands back to apply.
pub struct Restored {
    pub label: String,
    pub project: Project,
    /// Files to move, in order, before the project is put in place.
    pub moves: Vec<FileMove>,
}

impl History {
    pub fn new(project: &Project) -> History {
        History { undo: Vec::new(), redo: Vec::new(), base: project.clone() }
    }

    /// What Undo and Redo would do now, for their tooltips.
    pub fn labels(&self) -> (Option<String>, Option<String>) {
        (self.undo.last().map(|s| s.label.clone()), self.redo.last().map(|s| s.label.clone()))
    }

    /// Records a change that was just made: `current` is the project after it.
    pub fn record(&mut self, change: Change, current: &Project) {
        let (label, key, moves) = match change {
            Change::Edit(label) => (label, None, Vec::new()),
            Change::Merge { label, key } => (label, Some(key), Vec::new()),
            Change::Moves { label, moves } => (label, None, moves),
            Change::Kept => {
                self.base = current.clone();
                return;
            }
            Change::ClearsHistory => {
                self.undo.clear();
                self.redo.clear();
                self.base = current.clone();
                return;
            }
        };
        let now = Instant::now();
        // The same slider still being dragged: the step already holds the project from before
        // the drag began, so only its time moves on.
        if let (Some(key), Some(last)) = (&key, self.undo.last_mut())
            && self.redo.is_empty()
            && last.key.as_ref() == Some(key)
            && now.duration_since(last.at) < MERGE_WINDOW
        {
            last.at = now;
            last.label = label;
            self.base = current.clone();
            return;
        }
        // `std::mem::replace` puts the new base in and gives back the old one, without a copy:
        // the old base becomes the step's "before".
        let before = std::mem::replace(&mut self.base, current.clone());
        self.undo.push(Step { label, project: before, moves, key, at: now });
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        // A new change makes the undone steps' futures impossible.
        self.redo.clear();
    }

    /// Takes the last step off the undo list. `live` is the project as it is now; the step's
    /// "before" is merged with it (`restore`). Returns `None` when there's nothing to undo.
    pub fn undo(&mut self, live: &Project) -> Option<Restored> {
        let step = self.undo.pop()?;
        // Undoing moves the files back: each move reversed, the last one first.
        let back: Vec<FileMove> = step.moves.iter().rev().map(|m| FileMove { from: m.to.clone(), to: m.from.clone() }).collect();
        let project = restore(&step.project, live, &back);
        self.redo.push(Step { label: step.label.clone(), project: live.clone(), moves: step.moves, key: None, at: Instant::now() });
        self.base = project.clone();
        Some(Restored { label: step.label, project, moves: back })
    }

    /// Takes the last undone step off the redo list, as `undo` does.
    pub fn redo(&mut self, live: &Project) -> Option<Restored> {
        let step = self.redo.pop()?;
        let project = restore(&step.project, live, &step.moves);
        self.undo.push(Step { label: step.label.clone(), project: live.clone(), moves: step.moves.clone(), key: None, at: Instant::now() });
        self.base = project.clone();
        Some(Restored { label: step.label, project, moves: step.moves })
    }

    /// Forgets a step that couldn't be applied (a file couldn't be moved back), so the lists
    /// don't hold a step that would fail again. Called right after `undo` or `redo`.
    pub fn drop_failed(&mut self, live: &Project, was_undo: bool) {
        if was_undo { self.redo.pop() } else { self.undo.pop() };
        self.base = live.clone();
    }
}

/// `snapshot` (the project as it was) with what must survive from `live` (the project now):
/// - each sound's and video's file (path, size, fingerprint, loudness) and video info, which
///   only the background work and the file actions change — except for the files `moves`
///   puts back, which take the snapshot's path;
/// - when scenes, sounds and videos were last used;
/// - sounds and videos that are in `live` but not in the snapshot: added since by imports,
///   downloads, duplicates or the folder scan, none of which is undone.
pub fn restore(snapshot: &Project, live: &Project, moves: &[FileMove]) -> Project {
    let mut project = snapshot.clone();
    // A file is put back by a move of its own, or of the folder it's in (a renamed folder).
    let moved = |path: &str| moves.iter().any(|m| path == m.to || path.strip_prefix(m.to.as_str()).is_some_and(|rest| rest.starts_with('/')));

    for sound in &mut project.sounds {
        if let Some(now) = live.sounds.iter().find(|s| s.id == sound.id) {
            if !moved(&sound.file.path) {
                sound.file = now.file.clone();
            }
            sound.last_used = now.last_used.clone();
        }
    }
    for video in &mut project.videos {
        if let Some(now) = live.videos.iter().find(|v| v.id == video.id) {
            if !moved(&video.file.path) {
                video.file = now.file.clone();
            }
            video.info = now.info.clone();
            video.last_used = now.last_used.clone();
        }
    }
    for scene in &mut project.scenes {
        if let Some(now) = live.scenes.iter().find(|s| s.id == scene.id) {
            scene.last_used = now.last_used.clone();
        }
    }
    let known: HashSet<String> = project.sounds.iter().map(|s| s.id.clone()).collect();
    project.sounds.extend(live.sounds.iter().filter(|s| !known.contains(&s.id)).cloned());
    let known: HashSet<String> = project.videos.iter().map(|v| v.id.clone()).collect();
    project.videos.extend(live.videos.iter().filter(|v| !known.contains(&v.id)).cloned());
    project
}

/// The files whose path differs between two versions of the project (sounds and videos), as
/// moves from `before` to `after`: what a move or a folder rename did.
pub fn file_moves(before: &Project, after: &Project) -> Vec<FileMove> {
    let mut moves = Vec::new();
    let sounds = before.sounds.iter().map(|s| (&s.id, &s.file.path));
    let videos = before.videos.iter().map(|v| (&v.id, &v.file.path));
    for (id, old) in sounds.chain(videos) {
        let new = after
            .sounds
            .iter()
            .find(|s| &s.id == id)
            .map(|s| &s.file.path)
            .or_else(|| after.videos.iter().find(|v| &v.id == id).map(|v| &v.file.path));
        if let Some(new) = new
            && new != old
        {
            moves.push(FileMove { from: old.clone(), to: new.clone() });
        }
    }
    moves
}

/// Moves files inside the project folder, in order. Stops at the first that fails, after
/// putting back the ones already moved, so a failed undo leaves the files as they were.
pub fn move_files(dir: &Path, moves: &[FileMove]) -> Result<(), String> {
    for (done, m) in moves.iter().enumerate() {
        if let Err(e) = move_one(dir, &m.from, &m.to) {
            for back in moves[..done].iter().rev() {
                let _ = move_one(dir, &back.to, &back.from);
            }
            return Err(e);
        }
    }
    Ok(())
}

fn move_one(dir: &Path, from: &str, to: &str) -> Result<(), String> {
    let (from_path, to_path) = (dir.join(from), dir.join(to));
    if to_path.exists() {
        return Err(format!("{to} already exists"));
    }
    if let Some(parent) = to_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("could not create {}: {e}", parent.display()))?;
    }
    std::fs::rename(&from_path, &to_path).map_err(|e| format!("could not move {from} back to {to}: {e}"))?;
    // The Library folder it left, if that's now empty. `remove_dir` only removes an empty
    // folder, so this can't lose anything; and only below `audio/<category>/` (or
    // `video/<kind>/`), never a category's own folder.
    if Path::new(from).components().count() > 3
        && let Some(parent) = from_path.parent()
    {
        let _ = std::fs::remove_dir(parent);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectDefaults;

    fn project_with(names: &[&str]) -> Project {
        let mut p = Project::new("P", ProjectDefaults::default());
        for name in names {
            p.scenes.push(serde_json::from_str(&format!(r#"{{"id":"{name}","name":"{name}","music":null}}"#)).unwrap());
        }
        p
    }

    fn names(p: &Project) -> Vec<String> {
        p.scenes.iter().map(|s| s.name.clone()).collect()
    }

    #[test]
    fn undo_and_redo_walk_the_steps() {
        let mut p = project_with(&["a"]);
        let mut h = History::new(&p);
        p.scenes[0].name = "b".into();
        h.record(Change::edit("rename"), &p);
        p.scenes[0].name = "c".into();
        h.record(Change::edit("rename again"), &p);
        assert_eq!(h.labels(), (Some("rename again".into()), None));

        let back = h.undo(&p).unwrap();
        assert_eq!(back.label, "rename again");
        assert_eq!(names(&back.project), ["b"]);
        let p = back.project;
        assert_eq!(h.labels(), (Some("rename".into()), Some("rename again".into())));

        let forward = h.redo(&p).unwrap();
        assert_eq!(names(&forward.project), ["c"]);
    }

    #[test]
    fn a_new_change_forgets_what_was_undone() {
        let mut p = project_with(&["a"]);
        let mut h = History::new(&p);
        p.scenes[0].name = "b".into();
        h.record(Change::edit("rename"), &p);
        let mut p = h.undo(&p).unwrap().project;
        p.scenes[0].name = "z".into();
        h.record(Change::edit("other"), &p);
        assert_eq!(h.labels(), (Some("other".into()), None));
    }

    #[test]
    fn a_drag_is_one_step() {
        let mut p = project_with(&["a"]);
        let mut h = History::new(&p);
        for v in [0.1, 0.2, 0.3] {
            p.master_volume = v;
            h.record(Change::merge("change the master volume", "master"), &p);
        }
        let back = h.undo(&p).unwrap();
        assert_eq!(back.project.master_volume, Project::new("P", ProjectDefaults::default()).master_volume);
        assert_eq!(h.labels().0, None, "the three moves were one step");
    }

    #[test]
    fn kept_changes_survive_an_undo_and_clearing_forgets() {
        let mut p = project_with(&["a"]);
        let mut h = History::new(&p);
        p.scenes[0].name = "b".into();
        h.record(Change::edit("rename"), &p);
        // A scene stamped as used, in the background: undoing the rename keeps it.
        p.scenes[0].last_used = Some("T".into());
        h.record(Change::Kept, &p);
        let back = h.undo(&p).unwrap().project;
        assert_eq!(names(&back), ["a"]);
        assert_eq!(back.scenes[0].last_used.as_deref(), Some("T"));

        h.record(Change::ClearsHistory, &back);
        assert_eq!(h.labels(), (None, None));
    }

    #[test]
    fn moves_are_reversed_for_undo() {
        let p = project_with(&[]);
        let mut h = History::new(&p);
        let moves = vec![
            FileMove { from: "audio/music/a.ogg".into(), to: "audio/music/X/a.ogg".into() },
            FileMove { from: "audio/music/b.ogg".into(), to: "audio/music/X/b.ogg".into() },
        ];
        h.record(Change::Moves { label: "move".into(), moves: moves.clone() }, &p);
        let back = h.undo(&p).unwrap();
        assert_eq!(back.moves[0], FileMove { from: "audio/music/X/b.ogg".into(), to: "audio/music/b.ogg".into() });
        let forward = h.redo(&back.project).unwrap();
        assert_eq!(forward.moves, moves);
    }

    #[test]
    fn moving_files_back_puts_them_in_place() {
        let root = crate::storage::test_support::TempDir::new();
        let dir = &root.0;
        std::fs::create_dir_all(dir.join("audio/music/X")).unwrap();
        std::fs::write(dir.join("audio/music/X/a.ogg"), b"a").unwrap();
        move_files(dir, &[FileMove { from: "audio/music/X/a.ogg".into(), to: "audio/music/a.ogg".into() }]).unwrap();
        assert!(dir.join("audio/music/a.ogg").exists());
        assert!(!dir.join("audio/music/X").exists(), "the emptied folder goes");
    }
}
