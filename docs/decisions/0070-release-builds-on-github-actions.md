# 0070. Build and publish release packages on GitHub Actions, from tags on main

- Status: Proposed
- Date: 2026-12-09

## Context

A release needed both of the owner's computers: `npm run release` and `npm run publish-release`
on Linux for the AppImage, then the same on Windows for the MSI (decisions 0061, 0063). Until
both had published, the newest release lacked one file and that website button gave "Not
Found". Cross-compiling Windows packages from Linux was looked at: Tauri supports it only
experimentally, and only for the NSIS installer (WiX, which makes the MSI, runs only on
Windows), so the website's MSI link and the 1.0.0 installs would have to change.

## Options considered

- **Keep building by hand on both computers:** works, but slow, and a release can sit half
  published.
- **Cross-compile on Linux (cargo-xwin, NSIS):** one computer, but experimental, a different
  installer, and Windows still needs testing on Windows.
- **GitHub Actions:** a Linux and a Windows runner build on a tag push and publish together.
  Free for public repositories. Keeps the MSI and the file names.

## Decision

GitHub Actions, in `.github/workflows/release.yml`:

- **Trigger:** pushing a tag `vX.Y.Z`. A first job checks that the tagged commit is on main and
  that the tag is the version in `tauri.conf.json`, so only releases made with
  `npm run release` and pushed with main get built. It can also be run by hand for a tag, to
  build it again, or only build it (without publishing) as a test.
- **Builds:** the same scripts as by hand: `npm run package -- --docker` on Linux (the Ubuntu
  22.04 container, decision 0046) and `npm run package` on Windows (the MSI).
- **Publishing:** once both have built, `npm run publish-release` with the workflow's token
  creates the release and uploads both files with their version-free names (decision 0063). If
  either build fails, nothing is published.
- `npm run release` doesn't change: it still builds this computer's package before committing,
  as a check that the release builds. The manual path (building and publishing on both
  computers) still works, for when Actions isn't available.

## Consequences

- A release is: `npm run release -- v1.1.0` on one computer, `git push origin HEAD v1.1.0`, then
  wait for the workflow (about 15 to 30 minutes).
- The packages are built on GitHub's machines, not the owner's. They're unsigned, as before.
- The workflow uses GitHub's own actions only (checkout, setup-node, upload and download
  artifact); no third-party ones.
- Builds aren't cached between runs, so each takes the full compile time; caching can come
  later if it matters.
- Untested until the first tag is pushed; a run by hand with "publish" unticked tests it without
  touching a release.
