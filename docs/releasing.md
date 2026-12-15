# Releasing

A release is a version number, a git tag and a page on GitHub's releases with the packages:
the **AppImage** (built on Linux) and the **MSI** installer (built on Windows). The website's
buttons download the newest release's files
([decisions 0061](decisions/0061-flatpak-builds-and-releases.md),
[0063](decisions/0063-flatpak-on-github-releases.md), [0064](decisions/0064-drop-flatpak-for-now.md),
[0070](decisions/0070-release-builds-on-github-actions.md)):

1. `npm run release -- v1.1.0` on one computer: sets the version, builds this computer's
   package (as a check), commits and tags.
2. `git push origin HEAD v1.1.0`: the tag, on main, starts the **Release** workflow on GitHub
   Actions (`.github/workflows/release.yml`). It builds the AppImage and the MSI on GitHub's
   machines and, once both have built, publishes them together on the GitHub release.

Without GitHub Actions, the packages can still be built and published by hand on both OSes:
run `npm run release -- v1.1.0` on the other OS too (it builds its package for the existing tag),
then `npm run publish-release -- v1.1.0` on both ([below](#publishing-a-release)).

## The Release workflow

- It only builds a tag that's on main and matches the version in `tauri.conf.json`; push main
  with the tag (`git push origin HEAD v1.1.0`). A tag pushed before main fails the first job;
  push main, then run the workflow again by hand.
- It builds with the same scripts as by hand: `npm run package -- --docker` on Linux (Ubuntu
  22.04 container) and `npm run package` on Windows. Then `npm run publish-release` uploads both.
  If either build fails, nothing is published.
- **Run by hand** (Actions › Release › Run workflow) with a tag: builds it again and publishes,
  replacing the release's files of the same name. Untick "publish" to only build: the packages
  are then on the run's page as artifacts, and no release changes. A safe way to test it.
- The workflow asks for the right to write releases itself (`permissions: contents: write`), so
  no repository setting needs changing.
- It signs the packages for in-app updates with the repository secrets
  `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` ([below](#signing-for-in-app-updates)).
  Without them it still builds and publishes, but the release has no `latest.json`, so no copy
  updates itself to it.

The Flatpak isn't part of releases for now; `--flatpak` on both commands brings it back
([flatpak.md](flatpak.md#releases-with-the-flatpak)).

## Releasing a version

```bash
npm run release -- v1.1.0 --dry-run   # what it would do
npm run release -- v1.1.0
npm run release -- v1.1.0 --no-build  # without building this computer's package
```

`scripts/release.mjs` refuses to start if tracked files have uncommitted changes. For a new
version (no tag `v1.1.0` yet, and newer than the current one) it:

1. sets the version in `package.json` and `package-lock.json`, `src-tauri/Cargo.toml` and
   `Cargo.lock`, and `tauri.conf.json`; adds a `<release>` to the metainfo; and turns what's
   under **Unreleased** in CHANGELOG.md into the version's section;
2. builds this computer's package: the **AppImage** on Linux (as `npm run package`, in Docker
   when it runs), the **MSI** on Windows. If the build fails, the version changes are undone and
   nothing is committed;
3. commits ("Release v1.1.0") and tags it `v1.1.0`.

If the tag already exists, the version is released: a tag never moves, so it only builds this
computer's package for it. The working copy must be the tagged one; otherwise it says to
`git checkout v1.1.0` first. That's how both packages get made:

- release on Linux (AppImage), pull on Windows and run the same command (MSI);
- or release on Windows (MSI), pull on Linux and run the same command (AppImage).

It never pushes. Check the commits, push (`git push origin HEAD v1.1.0`), then publish.

With `--no-build` it skips step 2: no package is built here, which saves the wait when the
Release workflow on GitHub Actions builds both packages from the pushed tag anyway. The build
is then no longer a check before tagging; a broken build shows up in the workflow instead. For
a version already released there's nothing left to do without a build, so it refuses.

### Releasing a version again (`--force`)

```bash
npm run release -- v1.1.0 --force
```

For a release that was withdrawn (its tag and GitHub release deleted) or needs redoing: the
version is released as if it were new, even though it isn't newer than the current one.

- A local tag `v1.1.0` is deleted, and made again on the new release commit.
- The version's metainfo `<release>` and CHANGELOG section, if they exist, get today's date,
  and what's under **Unreleased** moves into that section, each entry under its heading
  (### Added, ### Changed…), before the ones already there.
- With nothing new to commit, the tag goes on the current commit.
- A tag still on GitHub isn't touched: it warns, and then either delete it
  (`git push origin :refs/tags/v1.1.0`) or replace it (`git push --force origin v1.1.0`). Delete
  the GitHub release on it too, then publish again.

## Publishing a release

```bash
npm run publish-release -- v1.1.0 --dry-run   # which files it would upload
npm run publish-release -- v1.1.0
```

`scripts/publish-release.mjs` puts this computer's package for the version on its GitHub
release, with the [GitHub CLI](https://cli.github.com) (`gh`, logged in with `gh auth login`).
Run it on Linux (AppImage) and on Windows (MSI); the first run creates the release, with the
version's CHANGELOG section as its notes, and the other adds its file to it.

- The tag must be pushed first, and be the same commit on GitHub as here; otherwise it stops
  (`gh` would otherwise create the tag itself, from the default branch).
- It uploads the files without their version (`Comilito_amd64.AppImage`,
  `Comilito_x64_en-US.msi`), so the website's buttons can link to
  `…/releases/latest/download/<name>`, the newest release's file. Don't rename them.
- Running it again replaces the files of the same name (a rebuilt package).
- Until both OSes have published, the newest release lacks one OS's file and its website
  button gives "Not Found"; publish both close together.
- With signed packages (a `.sig` next to each), it also uploads `latest.json`, the manifest the
  app's updater reads. The second OS adds its entry to the one already on the release.

## Signing for in-app updates

The AppImage and the MSI install update themselves from the app
([decision 0071](decisions/0071-in-app-updates.md)). The updater installs only packages signed
with Comilito's private key, which it checks against the public key in `tauri.conf.json`
(`plugins.updater.pubkey`).

- The key and its password are GitHub secrets (Settings › Secrets and variables › Actions):
  `TAURI_SIGNING_PRIVATE_KEY` (the contents of the `.key` file) and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The owner keeps a copy of both.
- To sign a build by hand, set the same two environment variables before `npm run package` (or
  `npm run release`). It then makes a `.sig` file next to each package. Without them the
  packages are built as before, with a note that they can't be in-app updates.
- **Don't lose the key or its password.** Copies already installed only accept updates signed
  with it. A new key means every user downloads one version by hand.
- `latest.json` lists the version, the CHANGELOG section as notes, and each OS's file URL and
  signature, under `linux-x86_64-appimage` and `windows-x86_64-msi`.
