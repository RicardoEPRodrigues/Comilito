// `npm run package`: builds Comilito's release packages (decisions 0046, 0061, 0064).
//
// On Linux it makes an AppImage; with --flatpak, also a Flatpak of this folder
// (scripts/flatpak.mjs, the local manifest), which isn't published any more (decision 0064).
// For the AppImage: glibc can't be bundled, and a program only runs where glibc is
// at least as new as the one it was built against, so when Docker is available the build runs
// in an Ubuntu 22.04 container (scripts/package/Dockerfile) and the AppImage runs on 22.04 and
// anything newer. Without Docker it builds on this computer, and the AppImage then needs this
// computer's glibc or newer; a warning says so.
//
//   npm run package            Docker if it's running, otherwise this computer
//   npm run package -- --local always this computer
//   npm run package -- --docker always Docker (fails if it isn't running)
//   npm run package -- --flatpak        the Flatpak too
//   npm run package -- --flatpak --no-appimage    only the Flatpak
//
// On Windows it builds the MSI installer only; on other OSes it runs `tauri build`.
//
// In-app updates (decision 0071): when TAURI_SIGNING_PRIVATE_KEY (and
// TAURI_SIGNING_PRIVATE_KEY_PASSWORD) are set, each package also gets a .sig file, its signature,
// which `npm run publish-release` puts in the release's latest.json. Without the key the packages
// are built as before, unsigned: fine for testing, but not for publishing.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build as buildFlatpak } from "./flatpak.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const forceLocal = args.includes("--local");
const forceDocker = args.includes("--docker");

if (process.platform !== "linux") {
  process.exit(tauriBuild());
}

if (!args.includes("--no-appimage")) {
  const code = buildAppImage();
  if (code !== 0) process.exit(code);
}
if (args.includes("--flatpak")) {
  // Without Flatpak set up, the AppImage is still made.
  if (spawnSync("flatpak", ["--version"], { stdio: "ignore" }).status !== 0) {
    console.warn("warning: Flatpak isn't installed, so no Flatpak was built (docs/flatpak.md).");
  } else {
    process.exit(buildFlatpak());
  }
}
process.exit(0);

function buildAppImage() {
  if (!forceLocal && dockerRunning()) {
    return buildInDocker();
  }
  if (forceDocker) {
    fail("Docker isn't available (is it installed and running? `docker info` should work)");
  }
  if (!forceLocal) {
    console.warn("note: Docker isn't running, so building on this computer.");
  }
  console.warn(
    `warning: this AppImage needs glibc ${hostGlibc()} or newer to run. Start Docker and run ` +
      "`npm run package` again to build one that runs on Ubuntu 22.04 and newer.",
  );
  return tauriBuild();
}

function buildInDocker() {
  const image = "comilito-package";
  // Cached after the first time, so this is quick unless the Dockerfile changed.
  let code = run("docker", ["build", "-t", image, join(root, "scripts", "package")]);
  if (code !== 0) return code;

  // Same place a local build puts it, so the README can name one path.
  const out = join(root, "src-tauri", "target", "release", "bundle", "appimage");
  mkdirSync(out, { recursive: true });

  code = run("docker", [
    "run", "--rm",
    // The project read-only: the container copies it and builds the copy.
    "-v", `${root}:/src:ro`,
    "-v", `${out}:/out`,
    // Volumes that survive between runs, so a rebuild only compiles what changed.
    "-v", "comilito-package-cargo:/usr/local/cargo/registry",
    "-v", "comilito-package-target:/target",
    "-v", "comilito-package-node-modules:/work/node_modules",
    "-v", "comilito-package-cache:/root/.cache",
    "-e", "CARGO_TARGET_DIR=/target",
    // The signing key, if set here: `-e NAME` alone passes this environment's value without
    // writing it on the command line.
    ...signingEnv().flatMap((name) => ["-e", name]),
    // So the AppImage it copies out belongs to you, not root.
    "-e", `HOST_UID=${process.getuid()}`,
    "-e", `HOST_GID=${process.getgid()}`,
    image, "comilito-build",
  ]);
  if (code === 0) console.log(`\nAppImage (runs on glibc 2.35+, e.g. Ubuntu 22.04): ${out}`);
  if (code === 0) warnUnsigned();
  return code;
}

// Through scripts/tauri.mjs, which picks the GStreamer plugins (decision 0041). Called with
// Node itself rather than `npm` so it works on Windows, where npm is a .cmd file.
function tauriBuild() {
  // Windows: only the MSI. tauri.conf.json's "all" would add the NSIS installer too.
  const bundles = process.platform === "win32" ? ["--bundles", "msi"] : [];
  const code = run(process.execPath, [join(root, "scripts", "tauri.mjs"), "build", ...bundles, ...updaterConfig()]);
  if (code === 0) warnUnsigned();
  return code;
}

/** The signing variables that are set here (the password may be absent for a key without one). */
function signingEnv() {
  return ["TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD"].filter((n) => process.env[n]);
}

/** With the signing key, Tauri also makes the update signatures. Not in tauri.conf.json: there it
 *  would make every build fail without the key. */
function updaterConfig() {
  return process.env.TAURI_SIGNING_PRIVATE_KEY ? ["--config", JSON.stringify({ bundle: { createUpdaterArtifacts: true } })] : [];
}

function warnUnsigned() {
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY) {
    console.warn("note: TAURI_SIGNING_PRIVATE_KEY isn't set, so the package has no update signature (.sig) and can't be offered as an in-app update.");
  }
}

function dockerRunning() {
  return spawnSync("docker", ["info"], { stdio: "ignore" }).status === 0;
}

/** This computer's glibc version, e.g. "2.39". */
function hostGlibc() {
  const r = spawnSync("getconf", ["GNU_LIBC_VERSION"], { encoding: "utf8" });
  return r.stdout?.trim().split(" ")[1] ?? "(this computer's)";
}

function run(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { stdio: "inherit", cwd: root });
  if (r.error) fail(`couldn't run ${cmd}: ${r.error.message}`);
  return r.status ?? 1;
}

function fail(message) {
  console.error(`error: ${message}`);
  process.exit(1);
}
