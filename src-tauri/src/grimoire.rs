//! The Grimoire's folders (decision 0080): one tree shared by scenes and presets.
//!
//! A folder is a path such as `"Barovia/Village"`, stored in each scene's and preset's `group`
//! field (the name it had when groups were one level deep, so older files load as they are and
//! older versions of the app show a nested folder as a group called "Barovia/Village").
//! `Project::grimoire_folders` keeps the folders that exist even while empty.

use std::collections::BTreeSet;

use crate::project::Project;

/// Tidies a folder path typed or sent by the UI: spaces around each part trimmed, empty parts
/// dropped. `None` for the top level (an empty path).
pub fn normalize(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() { None } else { Some(parts.join("/")) }
}

/// The folder a folder sits in, or `None` at the top level.
pub fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(parent, _)| parent)
}

/// The last part of a path: the folder's own name.
pub fn leaf(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// `parent/name`, or just `name` at the top level.
fn join(parent: Option<&str>, name: &str) -> String {
    match parent {
        Some(p) => format!("{p}/{name}"),
        None => name.to_string(),
    }
}

/// Where `path` ends up when the folder `from` becomes `to` (`None`: the top level). `None` when
/// `path` isn't `from` or inside it. The outer `Option` says whether `path` moves; the inner
/// one is its new place.
fn relocated(path: &str, from: &str, to: Option<&str>) -> Option<Option<String>> {
    if path == from {
        return Some(to.map(str::to_string));
    }
    let rest = path.strip_prefix(from)?.strip_prefix('/')?;
    Some(Some(join(to, rest)))
}

/// A folder's own name, as typed: trimmed, not empty, and without `/` (which would make it a
/// path instead).
fn check_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("the folder needs a name".into());
    }
    if name.contains('/') {
        return Err("a folder's name can't contain /".into());
    }
    Ok(name.to_string())
}

impl Project {
    /// Every folder, sorted by path (so each folder comes right before what's inside it): the
    /// stored ones, the ones scenes and presets name, and the folders above all of those.
    pub fn all_grimoire_folders(&self) -> Vec<String> {
        let named = self
            .grimoire_folders
            .iter()
            .map(String::as_str)
            .chain(self.scenes.iter().filter_map(|s| s.group.as_deref()))
            .chain(self.stack_presets.iter().filter_map(|p| p.group.as_deref()));
        // A BTreeSet is a sorted set without duplicates (like C++'s std::set).
        let mut all = BTreeSet::new();
        for path in named.filter_map(normalize) {
            let mut current = Some(path.as_str());
            while let Some(p) = current {
                all.insert(p.to_string());
                current = parent(p);
            }
        }
        all.into_iter().collect()
    }

    /// Makes sure a folder stays listed after the last thing in it moves out.
    pub fn remember_grimoire_folder(&mut self, path: &str) {
        if !self.grimoire_folders.iter().any(|f| f == path) {
            self.grimoire_folders.push(path.to_string());
        }
    }

    /// Files from before decision 0080 kept preset groups in a list of their own.
    pub fn merge_preset_groups(&mut self) {
        for group in std::mem::take(&mut self.preset_groups) {
            if let Some(path) = normalize(&group) {
                self.remember_grimoire_folder(&path);
            }
        }
    }

    /// Creates `name` inside `parent` (`None`: the top level) and returns its path.
    pub fn create_grimoire_folder(&mut self, parent: Option<&str>, name: &str) -> Result<String, String> {
        let path = join(parent.and_then(normalize).as_deref(), &check_name(name)?);
        if self.all_grimoire_folders().contains(&path) {
            return Err(format!("there's already a folder named \"{}\" there", leaf(&path)));
        }
        self.grimoire_folders.push(path.clone());
        Ok(path)
    }

    /// Renames a folder, keeping it where it is. Returns its new path.
    pub fn rename_grimoire_folder(&mut self, path: &str, name: &str) -> Result<String, String> {
        let to = join(parent(path), &check_name(name)?);
        if to != path && self.all_grimoire_folders().contains(&to) {
            return Err(format!("there's already a folder named \"{}\" there", leaf(&to)));
        }
        self.relocate_grimoire_folder(path, Some(&to));
        Ok(to)
    }

    /// Moves a folder, with everything in it, into another one (`None`: the top level).
    /// Returns its new path.
    pub fn move_grimoire_folder(&mut self, path: &str, into: Option<&str>) -> Result<String, String> {
        let into = into.and_then(normalize);
        if let Some(target) = &into
            && relocated(target, path, None).is_some()
        {
            return Err("a folder can't go inside itself".into());
        }
        let to = join(into.as_deref(), leaf(path));
        if to == path {
            return Ok(to);
        }
        if self.all_grimoire_folders().contains(&to) {
            return Err(format!("there's already a folder named \"{}\" there", leaf(&to)));
        }
        self.relocate_grimoire_folder(path, Some(&to));
        Ok(to)
    }

    /// Deletes a folder but nothing in it: its scenes, presets and folders move up a level.
    pub fn delete_grimoire_folder(&mut self, path: &str) {
        let up = parent(path).map(str::to_string);
        self.relocate_grimoire_folder(path, up.as_deref());
        // At the top level there's no parent for the folder itself to become, so it's still
        // listed under its own name.
        self.grimoire_folders.retain(|f| f != path);
    }

    /// Moves the folder `from` (and everything in it) to the path `to`.
    fn relocate_grimoire_folder(&mut self, from: &str, to: Option<&str>) {
        // Store every folder first, so empty ones above or inside it aren't lost.
        self.grimoire_folders = self.all_grimoire_folders();
        for folder in &mut self.grimoire_folders {
            if let Some(Some(new)) = relocated(folder, from, to) {
                *folder = new;
            }
        }
        let items = self
            .scenes
            .iter_mut()
            .map(|s| &mut s.group)
            .chain(self.stack_presets.iter_mut().map(|p| &mut p.group));
        for group in items {
            if let Some(new) = group.as_deref().and_then(|g| relocated(g, from, to)) {
                *group = new;
            }
        }
        self.dedupe_grimoire_folders();
    }

    fn dedupe_grimoire_folders(&mut self) {
        let mut seen = BTreeSet::new();
        self.grimoire_folders.retain(|f| seen.insert(f.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{ProjectDefaults, Scene, StackPreset};

    fn scene(id: &str, group: Option<&str>) -> Scene {
        let mut s: Scene = serde_json::from_str(&format!(r#"{{"id":"{id}","name":"{id}","music":null}}"#)).unwrap();
        s.group = group.map(str::to_string);
        s
    }

    fn preset(id: &str, group: Option<&str>) -> StackPreset {
        StackPreset { id: id.into(), name: id.into(), group: group.map(str::to_string), stack: Vec::new() }
    }

    fn sample() -> Project {
        let mut p = Project::new("P", ProjectDefaults::default());
        p.scenes = vec![scene("gate", Some("Barovia")), scene("crypt", Some("Ravenloft/Crypts")), scene("loose", None)];
        p.stack_presets = vec![preset("night", Some("Barovia")), preset("s3", Some("Sessions"))];
        p.grimoire_folders = vec!["Empty".into()];
        p
    }

    #[test]
    fn lists_stored_named_and_parent_folders_once() {
        assert_eq!(sample().all_grimoire_folders(), ["Barovia", "Empty", "Ravenloft", "Ravenloft/Crypts", "Sessions"]);
    }

    #[test]
    fn normalizes_paths() {
        assert_eq!(normalize(" a / /b/ ").as_deref(), Some("a/b"));
        assert_eq!(normalize(" / "), None);
    }

    #[test]
    fn old_preset_groups_become_folders() {
        let mut p = sample();
        p.preset_groups = vec!["Later".into()];
        p.merge_preset_groups();
        assert!(p.preset_groups.is_empty());
        assert!(p.all_grimoire_folders().contains(&"Later".to_string()));
    }

    #[test]
    fn renaming_moves_what_is_inside() {
        let mut p = sample();
        assert_eq!(p.rename_grimoire_folder("Ravenloft", "Castle").unwrap(), "Castle");
        assert_eq!(p.scenes[1].group.as_deref(), Some("Castle/Crypts"));
        assert!(!p.all_grimoire_folders().contains(&"Ravenloft".to_string()));
        assert!(p.rename_grimoire_folder("Castle", "Barovia").is_err(), "names are unique in a folder");
        assert!(p.rename_grimoire_folder("Castle", "a/b").is_err());
    }

    #[test]
    fn moving_into_another_folder() {
        let mut p = sample();
        assert_eq!(p.move_grimoire_folder("Barovia", Some("Sessions")).unwrap(), "Sessions/Barovia");
        assert_eq!(p.scenes[0].group.as_deref(), Some("Sessions/Barovia"));
        assert_eq!(p.stack_presets[0].group.as_deref(), Some("Sessions/Barovia"));
        assert!(p.move_grimoire_folder("Sessions", Some("Sessions/Barovia")).is_err(), "not inside itself");
        assert_eq!(p.move_grimoire_folder("Sessions/Barovia", None).unwrap(), "Barovia");
    }

    #[test]
    fn deleting_keeps_the_contents_one_level_up() {
        let mut p = sample();
        p.delete_grimoire_folder("Ravenloft");
        assert_eq!(p.scenes[1].group.as_deref(), Some("Crypts"));
        p.delete_grimoire_folder("Barovia");
        assert_eq!(p.scenes[0].group, None);
        assert_eq!(p.stack_presets[0].group, None);
        assert_eq!(p.all_grimoire_folders(), ["Crypts", "Empty", "Sessions"]);
    }

    #[test]
    fn creating_inside_a_folder() {
        let mut p = sample();
        assert_eq!(p.create_grimoire_folder(Some("Barovia"), "Village").unwrap(), "Barovia/Village");
        assert!(p.create_grimoire_folder(None, "Barovia").is_err());
        assert!(p.create_grimoire_folder(None, "  ").is_err());
    }
}
