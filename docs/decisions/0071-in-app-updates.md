# 0071. In-app updates with Tauri's updater plugin, for the AppImage and the MSI

- Status: Accepted
- Date: 2026-12-09

## Context

Since decision 0066, Comilito tells users when a new version is out. They still have to download
it from the website and install it themselves. Updating should take a click, and should cover
the whole app: the Rust code, the interface (built into the binary) and the bundled files.

A portable Windows exe was considered, so that an update could just replace the exe. But Tauri's
updater only installs Windows updates through an installer (MSI or NSIS). Putting a bare exe over
an MSI install would also leave Windows Installer's records out of date (wrong version in
"Installed apps", a repair putting the old file back). So Windows stays on the MSI.

## Options considered

- **Tauri's updater plugin** (`tauri-plugin-updater`): official, cross-platform. It reads a
  `latest.json` manifest, downloads the package for this OS and refuses it unless it's signed
  with our key. It replaces the AppImage file in place, or runs the MSI installer. It needs a
  signing key pair, and a manifest published with each release.
- **Our own updater**: download the release's file from GitHub and swap it in ourselves. That's
  more code to maintain, with no signature check unless we write one.

## Decision

Use Tauri's updater plugin, driven from Rust (`updates.rs`). The webview gets no updater
permissions, and only our two commands go through the usual command surface.

- **Which copies update themselves:** the AppImage and the MSI install, the two packages we
  publish. Tauri writes the package type into the binary, so `can_install` is certain. A .deb or
  .rpm (would need the admin password, and belongs to a package manager), the Flatpak (updated by
  its store) and development builds keep 0066's Download button.
- **The check stays as in 0066** (GitHub's API, once per run, the `checkForUpdates`
  preference). When the copy can install, the notice's button is **Update** instead of Download.
  It asks first, shows the download's progress in the notice, then installs and restarts.
- **Saving:** the project is saved the way quitting saves it. On Linux the AppImage file is
  replaced while the old copy keeps running, then the restart goes through the normal exit
  (`RunEvent::Exit`). On Windows the plugin starts the MSI installer (passive mode: a progress
  bar, no questions) and ends the process itself, so the same shutdown (`shut_down` in lib.rs)
  runs in its `on_before_exit` hook. The window's size and position are also saved there.
- **While busy** (downloads, a backup, conversions, moving the projects folder), it refuses with
  the list, instead of cutting the work off.
- **Signing:** a minisign key pair made with `tauri signer generate`, with a password. The public
  key is in `tauri.conf.json`. The private key and its password are GitHub secrets
  (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), and the owner keeps a
  copy of both. `npm run package` signs only when the key is set (`createUpdaterArtifacts` passed
  on the command line, not in `tauri.conf.json`), so builds without the key keep working.
- **The manifest:** `npm run publish-release` writes `latest.json` from each package's `.sig`
  file and uploads it with the packages. When the other OS published first, it adds to the
  release's existing manifest. The keys are `linux-x86_64-appimage` and `windows-x86_64-msi`.
  The URLs point to that version's files, not `latest/download`. The app reads the manifest
  from `…/releases/latest/download/latest.json`.

## Consequences

- One click updates everything, and an update that isn't signed with our key is refused.
- **Losing the private key (or its password) means installed copies can never update
  themselves again.** Users would have to download a version with a new key by hand. A leaked
  key would let someone sign a fake update, but they'd also need to publish it where the app
  looks (our GitHub releases).
- Copies from before this (1.0.x) have no updater. They see 0066's notice and update by hand
  once.
- An AppImage in a folder the user can't write to can't be replaced. The error is shown, with
  the website as the way out.
- A release published without `latest.json`, or before both OSes are in it, gets "the new
  version isn't ready to install yet" on the OS that's missing.
- New dependency: `tauri-plugin-updater` (official; it brings `reqwest` with rustls), without
  its `zip` feature, since our update files aren't archives.
