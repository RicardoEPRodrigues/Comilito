//! New versions. The check (decision 0066) runs once per run, when the preference allows: it
//! asks GitHub's API for the newest release of the repository and compares its version with
//! this one. The UI then tells the user.
//!
//! Where Comilito can replace itself (the AppImage and the MSI install, decision 0071), the user
//! can install it from there: `install_update` downloads the release's package through Tauri's
//! updater plugin, which refuses it unless it's signed with our key, installs it and restarts.
//! Anywhere else (a .deb, the Flatpak, a development build) the notice links to the website.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::state::AppState;

const LATEST_RELEASE: &str = "https://api.github.com/repos/RicardoEPRodrigues/Comilito/releases/latest";
/// Where the UI sends people to download it.
const DOWNLOAD_PAGE: &str = "https://comilito.colorcrow.me/#download";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// The newer version, like "1.1.0".
    pub version: String,
    pub download_page: String,
    /// Whether this copy can install it itself (`install_update`), rather than the user
    /// downloading it from `download_page`.
    pub can_install: bool,
}

/// The newer release, if there is one. `Err` when GitHub can't be reached or answers
/// something unexpected; the UI stays quiet then (offline is normal).
#[tauri::command(async)]
pub fn check_for_update() -> Result<Option<Update>, String> {
    let latest = latest_version()?;
    let current = env!("CARGO_PKG_VERSION");
    Ok(is_newer(&latest, current).then(|| Update {
        version: latest,
        download_page: DOWNLOAD_PAGE.into(),
        can_install: can_install(),
    }))
}

/// Whether this copy can update itself. Tauri writes the package type into the binary when it
/// bundles it, so this is known for sure. Only the two packages we publish update themselves:
/// the AppImage (its file is replaced) and the MSI (the next MSI installs over it). A .deb or
/// .rpm would need the admin password and belongs to a package manager, and a development build
/// (no package) has nothing to replace.
fn can_install() -> bool {
    matches!(tauri::utils::platform::bundle_type(), Some(BundleType::AppImage | BundleType::Msi))
}

/// How much of the update has been downloaded, sent as the `update-progress` event.
#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub downloaded: u64,
    /// The whole size, when the server says it.
    pub total: Option<u64>,
}

/// Downloads the newest release's package, checks its signature, installs it and restarts.
/// Progress arrives as `update-progress` events.
///
/// The project is saved the way quitting saves it: on Linux the AppImage file is replaced
/// while this copy keeps running, then the restart goes through the normal exit
/// (`RunEvent::Exit` in lib.rs). On Windows the plugin starts the MSI installer and ends the
/// process itself, without a normal exit, so the same shutdown runs just before that.
///
/// It's `async` because the plugin is: Tauri runs async commands on its own thread pool, so
/// the download doesn't block anything.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    if !can_install() {
        return Err("This copy of Comilito can't update itself. Download the new version from the website.".into());
    }
    {
        let state = app.state::<Mutex<AppState>>();
        let s = state.lock().map_err(|e| e.to_string())?;
        let work = s.busy_work();
        if !work.is_empty() {
            return Err(format!("Comilito is still busy, so it can't restart yet. {}", work.join(" ")));
        }
    }

    let for_exit = app.clone();
    let updater = app
        .updater_builder()
        // Windows only: runs right before the installer starts and the process ends.
        .on_before_exit(move || {
            crate::shut_down(&for_exit);
            // The window-state plugin saves on a normal exit, which this isn't.
            use tauri_plugin_window_state::{AppHandleExt, StateFlags};
            let _ = for_exit.save_window_state(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED);
        })
        .build()
        .map_err(|e| format!("couldn't update: {e}"))?;
    // Reads latest.json from the release (the endpoint in tauri.conf.json).
    let update = updater
        .check()
        .await
        .map_err(|e| format!("couldn't update: {e}"))?
        .ok_or("couldn't update: the new version isn't ready to install yet. Try again later, or download it from the website.")?;

    let mut downloaded = 0u64;
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                let _ = app.emit("update-progress", Progress { downloaded, total });
            },
            || {},
        )
        .await
        .map_err(|e| format!("couldn't download the update: {e}"))?;
    // Checks the signature first: a package not signed with our key is refused here.
    update.install(bytes).map_err(|e| format!("couldn't install the update: {e}"))?;

    // Only Linux gets here. Through the normal exit, so the project is saved; Tauri starts the
    // AppImage's path again, which now holds the new version.
    app.request_restart();
    Ok(())
}

/// The newest published release's version (its tag without the `v`). Drafts and pre-releases
/// aren't "latest" on GitHub, so they're never offered.
fn latest_version() -> Result<String, String> {
    // A short timeout: this runs in the background, and a slow network mustn't keep a thread
    // waiting for minutes.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let body = agent
        .get(LATEST_RELEASE)
        // GitHub's API refuses requests without a User-Agent.
        .header("User-Agent", concat!("Comilito/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("couldn't check for a new version: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("couldn't check for a new version: {e}"))?;
    tag_version(&body).ok_or_else(|| "couldn't check for a new version: unexpected answer from GitHub".into())
}

/// The version in a release's JSON: `tag_name` "v1.1.0" → "1.1.0".
fn tag_version(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = value.get("tag_name")?.as_str()?;
    let version = tag.strip_prefix('v').unwrap_or(tag);
    parse(version).map(|_| version.to_string())
}

/// "1.2.3" → [1, 2, 3]. Anything else (a pre-release suffix included) is `None`.
fn parse(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
    let v = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(v)
}

/// Whether version `a` comes after `b`. Arrays compare element by element, like versions.
fn is_newer(a: &str, b: &str) -> bool {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("1.1.0", "1.0.0"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
        assert!(!is_newer("1.1.0-beta", "1.0.0"));
    }

    #[test]
    fn reads_the_tag() {
        assert_eq!(tag_version(r#"{"tag_name":"v1.2.3","name":"x"}"#).as_deref(), Some("1.2.3"));
        assert_eq!(tag_version(r#"{"tag_name":"1.2.3"}"#).as_deref(), Some("1.2.3"));
        assert_eq!(tag_version(r#"{"tag_name":"nightly"}"#), None);
        assert_eq!(tag_version(r#"{"message":"Not Found"}"#), None);
    }
}
