# Cross-platform packaging and portable install

Iteration 23 keeps release automation **manual-only** while the packaging matrix is being validated.

## Local package recipes

All Rust commands use the committed lockfile.

```bash
# Current host
just package-current

# macOS host: .app + .dmg + portable .zip, all in dist/
just package-macos
just dmg-macos     # disk image only
just app-macos     # application bundle only
just verify-macos  # re-verify what is already in dist/

# Linux host: portable .tar.gz
just package-linux

# Windows host (Git Bash / just): program folder + portable .zip
just package-windows
just verify-windows  # re-verify what is already in dist/windows-<arch>/
```

## macOS packaging

`just package-macos` runs `scripts/package_macos.sh`, which drives Cargo Packager with the
committed `packager.json`, then signs, verifies, builds the disk image, checksums and stages the
result.

1. `scripts/packager_config.py` resolves the configuration, folding the environment into
   `packager.json`, and passes the result to `cargo packager --config <json string>`. Passing
   a JSON string rather than a file path matters twice over: it is the only way to set the
   signing identity, because Cargo Packager 0.11.x reads `macos.signingIdentity` from the
   configuration and never from the environment; and it keeps the working directory at the
   repository root, so every repository-relative path keeps resolving.
2. `cargo packager` builds the release binary and the `.app` bundle, signing the bundle as it
   goes. `packager.json` asks for the `app` format only, because the disk image is written by the
   script in step 3 from that bundle.
3. The script verifies the signature, writes the disk image with `hdiutil create -srcfolder` from
   the bundle it just verified, checks the image checksum, the Gatekeeper assessment and the
   notarization tickets, writes `.sha256` sidecars next to the artifacts, and leaves `INSTALL.txt`
   and the third-party notices beside them.

Every artifact is written straight into `dist/` at the repository root, under the name a recipient
sees, and nothing is copied there from a second location. `dist/` is therefore both the build output
directory (`outDir` in `packager.json`, and the default `--out-dir` of
`scripts/package_portable.py`) and the folder that gets handed over — an earlier revision built into
`target/packages` and then copied the results into a renamed `target/dist/macos-<arch>/`, which meant
every deliverable existed twice and the two copies could drift. `dist/` is ignored by git, and
`just clean-full` removes it.

```
dist/
  InkVault.app
  InkVault-<version>-macos-<arch>.dmg   + .sha256
  InkVault-macos-<arch>.zip             + .sha256
  INSTALL.txt
  THIRD_PARTY_NOTICES.html              (when `just licenses` has been run)
```

The `.zip` keeps its unversioned release name because `scripts/install-portable.sh` and
`install-portable.ps1` fetch `InkVault-<os>-<arch>.<ext>` from a GitHub release by exactly that
name. The `.dmg` carries the version, so two releases cannot collide in `dist/` or in a release
upload.

The disk image is deliberately not produced by Cargo Packager. Cargo Packager delegates to the
upstream `create-dmg` script, which mounts the image, drives Finder over AppleScript to place the
icons and unmounts it again. That needs a Finder automation grant, and it leaves the volume
mounted whenever any step fails — after which every later run dies in
`hdiutil: couldn't unmount "disk5" - Resource busy`, because the stale mount is precisely what
blocks the retry. `hdiutil create -srcfolder` writes the image without mounting anything, so there
is no volume to leak and no Finder dependency; the only thing given up is the scripted icon
layout. The image holds `InkVault.app` beside an `Applications` symlink.

Building the image here also keeps the artifact honest: Cargo Packager would construct a *second*
bundle for the image, so the bytes a recipient opens would not be the bytes that were verified.

`cargo-packager` is located through `cargo packager` rather than by probing for a `cargo-packager`
binary on `PATH`. Cargo resolves external subcommands through `$CARGO_HOME/bin` as well as through
`PATH`, so this works when `PATH` points straight at a rustup toolchain directory and `~/.cargo/bin`
was never added to it. Any version other than the `0.11.8` that `just bootstrap` installs is
refused, because the packaging behaviour this pipeline depends on is version-specific.

The `name` field in `packager.json` is required. Without it Cargo Packager 0.11.x tries to
derive the app name by changing into the config file and fails with
`I/O Error (…/packager.json): Not a directory (os error 20)`, which says nothing about the
real cause.

Signing is opt-in and driven entirely by the environment:

| Environment | Result |
| --- | --- |
| *(nothing set)* | ad-hoc signed bundle, and a disk image written from that sealed bundle |
| `INKVAULT_SIGNING_IDENTITY` or `APPLE_SIGNING_IDENTITY` | Developer ID signed, hardened runtime, entitlements from `crates/app/assets/entitlements.plist` |
| …plus `APPLE_KEYCHAIN_PROFILE`, or `APPLE_ID` + `APPLE_PASSWORD` + `APPLE_TEAM_ID` | additionally notarized and stapled — the bundle by Cargo Packager, the disk image by the script |
| `INKVAULT_REQUIRE_NOTARIZATION=1` | fail unless the result is a stapled Developer ID build |

Ad-hoc signing is not a substitute for notarization: Gatekeeper still refuses the first
launch, and the generated `INSTALL.txt` documents the one-time "Open" step for the recipient.

## Windows packaging

`just package-windows` runs `scripts/package_windows.sh`, which builds the release executable, verifies
it is a Windows PE image for the architecture it is about to be named after, and stages the
deliverables in one platform folder inside `dist/`:

```
dist/windows-<arch>/
  InkVault/                            the ready-to-run program folder
    InkVault.exe
    README.md
    THIRD_PARTY_NOTICES.html           (when `just licenses` has been run)
    INSTALL.txt
    install-associations.ps1
  InkVault-windows-<arch>.zip          the same folder, zipped
  InkVault-windows-<arch>.zip.sha256
  INSTALL.txt
```

The folder and the archive are one payload: `scripts/package_portable.py` stages the program once and
writes the archive from that tree, so the two cannot drift. `--no-folder` delivers only the archive;
`--verify-only` re-checks the SHA-256 sidecars and the folder without rebuilding anything.

`InkVault.exe` is the binary under its product name. The build emits no asset folders, because the
fonts, themes and SVG icons are `include_bytes!`-ed into the executable and loaded through GPUI's
asset source — a portable InkVault is a single file. Everything it *writes* (settings, session state,
the rolling log and each vault's search index) goes to the per-user application data directory via the
`directories` crate, never next to the executable, so the folder can be moved or deleted without
touching a vault.

Three things are Windows-specific and none of them exists on the macOS path:

- **The icon and the version block.** `crates/app/build.rs` compiles a `VERSIONINFO` resource and the
  application icon into the executable with `rc.exe`, and does nothing at all when the target is not
  Windows — the `.app` bundle keeps taking its icon from `packager.json`. The `.ico` is generated from
  the same 1024px PNG the macOS icon derives from, by
  `cargo run -p inkvault-app --example generate_windows_icon`, and is committed because every build
  needs it.
- **No console window.** A release build carries
  `#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]`, so
  Explorer does not open a terminal next to the editor. Debug builds keep the console, because
  `just debug-dev`, `--diagnostics` and the render telemetry are read from a terminal; a release build's
  error output goes to `inkvault.log` in the local application data directory instead.
- **The architecture comes from the executable.** `scripts/windows_artifacts.py arch` reads the PE
  machine field rather than trusting `uname -m` (MSYS reports the emulation environment) or
  `%PROCESSOR_ARCHITECTURE` (a stale shell can still hold it), so `dist/windows-x86_64/` can never
  hold an arm64 binary. The same script refuses an MZ-less or implausibly small executable before
  anything is written.

Nothing is signed, because Windows has no equivalent of Gatekeeper for an unsigned portable
executable: SmartScreen may report the download as unrecognised, and `INSTALL.txt` documents the
one-time "More info → Run anyway". There is no installer — a portable folder needs no administrator
rights and no registry changes.

### Shader compilation and the Windows SDK

GPUI's Windows backend (`gpui-pre-windows` 0.3.9) compiles its shaders with `fxc.exe` from the
Windows SDK while building for Windows, and
its own build script only looks in `$GPUI_FXC_PATH`, on `PATH`, and at one hard-coded SDK version. A
normal developer shell has no SDK `bin` directory on `PATH`, so the build fails from inside a
dependency with `Failed to find fxc.exe`, which says nothing about the cause.

`scripts/windows_fxc.sh` does the search properly — `$GPUI_FXC_PATH`, then `PATH`, then every
installed SDK newest-first, in the architecture directory matching the toolchain that is going to
compile (an x64 `fxc.exe` emits shader code an arm64 GPUI cannot use, because GPUI passes no `/Vn`
target). `just dev`, `just debug-dev`, `just perf-dev`, `just build-release` and
`scripts/package_windows.sh` all resolve it through that script; the packaging script additionally
fails with a message naming the Windows SDK when nothing is found. The script prints nothing off
Windows, so every caller stays correct on macOS and Linux without a branch.

### Which shell runs the build

The shell a recipe runs in is not the toolchain it drives, and the packaging pipeline therefore asks
the toolchain rather than the operating system:

| shell | `uname -s` | how it builds |
|---|---|---|
| Git Bash / MSYS2 on Windows | `MINGW64_NT-…` | the Windows `cargo` on `PATH` |
| WSL on Windows | `Linux` | the Windows rustup shims, started through interop |
| macOS / Linux | `Darwin` / `Linux` | its own `cargo` — the Windows paths are never touched |

`scripts/cargo_toolchain.sh` prints the `cargo` (or `rustc`) to use: plain `cargo` when there is one,
otherwise the Windows `~/.cargo/bin/*.exe` found through `cmd.exe` interop. `scripts/package_windows.sh`
additionally refuses to continue when `rustc -vV` reports a non-Windows host triple, because a Linux
toolchain cannot produce `inkvault.exe` at all, and converts `CARGO_TARGET_DIR` into a Windows path
because `cargo.exe` would read `/mnt/d/…` as `\mnt\d\…` on the current drive.

So `just package-windows` and `bash scripts/package_windows.sh` both work from a WSL shell that has
never seen a Rust toolchain of its own. (`just` itself still has to run: if the WSL copy is a Node
build too old for its dependencies, call `scripts/package_windows.sh` directly — it is the whole
implementation.)

### Windows window chrome

The shipped `.exe` has no native title bar, and that is gpui's doing rather than ours: it creates
Windows windows with `WS_SYSMENU | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX` and never sets
`WS_CAPTION` (`gpui/src/platform/windows/window.rs`), so Windows has nothing to draw. The
`TitlebarOptions::appears_transparent` flag only switches `WM_NCCALCSIZE` handling, and switching it
off would not conjure a caption — it would only disable gpui's own hit-test handling, which is what
makes the window draggable at all.

So the app draws its own, in `crates/app/src/ui/window.rs`:

- `windows_caption_cluster` builds an empty drag strip followed by minimize, maximize/restore and
  close. Each button is tagged with a gpui `WindowControlArea`, which gpui turns into
  `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE` from `WM_NCHITTEST`; Windows then performs the action, which
  is where snap layouts, the maximize/restore toggle and the standard button behaviour come from.
  App-side click handlers would reimplement all of that and would still miss the parts only the
  window manager knows.
- `floating_windows_caption` pins the same cluster to the top-right corner of the landing, vault
  manager and settings windows, which have no topbar of their own. Their roots are `relative`, so
  the cluster floats above the content instead of displacing it.
- The maximize glyph follows `Window::is_maximized()`, read per frame: gpui has no window-state
  callback on Windows, but maximizing resizes the client area, and that resize repaints us.

macOS is untouched by all of it. Its traffic lights are drawn by the system inside the 76px pad at
the left of the topbar, `windows_caption_cluster` resolves to `None` there, and every layout keeps the
shape it had before.

## Hand-off

`dist/` is what gets sent, as-is:

- `InkVault.app` — the bundle the disk image and the archive are built from, runnable on its own
- `InkVault-<version>-macos-<arch>.dmg` and `.dmg.sha256`
- `InkVault-macos-<arch>.zip` and `.zip.sha256`
- `windows-<arch>/` — the Windows program folder, its `.zip`, its `.sha256` and `INSTALL.txt`
- `THIRD_PARTY_NOTICES.html`, when `just licenses` has been run
- `INSTALL.txt` — install steps, the Gatekeeper step for a non-notarized build, and the
  checksum commands

Because each artifact is written under its final name instead of being renamed on the way out, its
sidecar is computed once against the file it describes, so `shasum -a 256 -c <name>.sha256` works in
`dist/` directly. `--no-handoff` skips the two written files (`INSTALL.txt` and the notices copy) and
leaves the artifacts untouched.

## Manual GitHub workflows

- **Pull-request CI** — policy, locked workspace tests/clippy/release builds on macOS, Windows and Linux, plus standalone plugin SDK/sample WASIp2 checks.
- **Manual audit and benchmarks** — policy checks and bounded benchmark fixtures.
- **Manual cross-platform packages** — native-runner portable packages on Linux, Windows and macOS; the macOS job runs `scripts/package_macos.sh`, so it also ad-hoc signs and verifies the `.app` and `.dmg` and uploads the contents of `dist/`, and the Windows job runs `scripts/package_windows.sh`, which verifies the PE image before staging the folder and the archive. Architecture follows the selected GitHub runner.
- **Release** — the one release path since iteration 104 (ADR-0223): `.github/workflows/release.yml`, `workflow_dispatch` only. `prepare` reads `scripts/project_version.py`, refuses a requested tag that disagrees with the manifest and refuses a tag that already exists; `gates` runs fmt, clippy, the workspace tests and `cargo deny`; `macos`, `windows` and `linux` build in parallel on native runners and upload artifacts whose names carry the version; `publish` writes the release body from the iteration's CHANGELOG section (`scripts/release_notes.py`), creates the tag `<version>` without a `v` prefix, and creates the GitHub Release only after all three builds succeeded. The macOS job keeps Developer ID signing and notarization through the same script with `INKVAULT_REQUIRE_NOTARIZATION=1` when the secrets are present, and ad-hoc signing with a printed warning when they are not. The Linux job builds the release binary and the portable archive on a native runner.
- **Release macOS** — the pre-iteration-104 macOS-only workflow. Kept in the tree until the unified `Release` workflow has produced a release, then removed; it is no longer the release path.

Packaging, audit and release workflows remain manual-only. Normal `.github/workflows/ci.yml` runs on pull requests; release/package workflows have no push, tag or schedule trigger.

The unified workflow is the only path that publishes. A run is a manifest bump, a commit and the button: nothing in the workflow spells a version, and a tag that disagrees with `Cargo.toml` is refused before anything is built. Every uploaded artifact is named `InkVault-<version>-<os>-<arch>`, so a downloaded file names the build it came from, and the Git tag is `<version>` with no `v` prefix (versions are `0.1.<iteration>`).

The release matrix is deliberately three native packages: macOS arm64 (signed and notarized when the
repository secrets are present, ad-hoc otherwise), Windows x86_64 and Linux x86_64. Windows/Linux
arm64 and macOS x86_64 are later matrix entries, not a hidden promise: the asset names above already
carry the architecture, so adding a runner is additive.

## Portable release asset names

The manual package workflow emits stable latest-release names so the installer can select by OS and architecture:

- `InkVault-linux-x86_64.tar.gz`
- `InkVault-linux-arm64.tar.gz`
- `InkVault-windows-x86_64.zip` (from `dist/windows-x86_64/`)
- `InkVault-windows-arm64.zip` (from `dist/windows-arm64/`)
- `InkVault-macos-x86_64.zip`
- `InkVault-macos-arm64.zip`
- `InkVault-<version>-macos-<arch>.dmg`, the disk image in `dist/`, written by `hdiutil` from the
  verified bundle
- a sibling `.sha256` for every portable archive and DMG

## One-line portable install from GitHub Releases

The supplied source archive has no `.git` metadata, so it does not contain an authoritative GitHub `owner/repository` slug. Replace both placeholders with the real repository and branch after publishing.

Linux/macOS (installs into `./InkVault` by default):

```bash
curl -fsSL https://raw.githubusercontent.com/<owner>/<repo>/<branch>/scripts/install-portable.sh | INKVAULT_REPOSITORY=<owner>/<repo> bash
```

Windows PowerShell (installs into `.\InkVault` by default):

```powershell
$env:INKVAULT_REPOSITORY='<owner>/<repo>'; irm https://raw.githubusercontent.com/<owner>/<repo>/<branch>/scripts/install-portable.ps1 | iex
```

Both installers:

1. detect supported architecture;
2. download only the matching asset from the latest release by default;
3. download its `.sha256` sidecar;
4. verify SHA-256 before extraction;
5. extract a portable `InkVault` directory into the requested/current directory.

Set `INKVAULT_INSTALL_DIR` to change the destination or `INKVAULT_RELEASE_TAG` to pin a release. The Unix script also accepts `--repo`, `--dir` and `--tag` when invoked from disk.

## Markdown file association

Iteration 51 registers `.md` / `.markdown` as a system association, resolving the deferral Iteration 23 recorded (ADR-0044). Opening a Markdown file from the file manager opens it in the managed external-file workspace: an opaque mirror is created with a unique id, the session metadata links it back to the original, and the original is only written on an explicit save. Direct executable file arguments keep working the same way through ADR-0010.

The two pieces the deferral was waiting for now exist. First, the platform callback: GPUI 0.3.9 delivers macOS Finder/LaunchServices file opens through `Application::on_open_urls`, not merely command-line arguments, and it is registered on the `Application` value in `crates/app/src/main.rs` before `run`. The callback is handed no `App` and no window and may run on the platform thread, so it only converts the values to paths and queues them in `crates/app/src/platform/open_requests.rs`. Second, the routing: the workspace pump drains that queue and imports into the live window when it already owns the managed external workspace — the process already holds that vault's lock, so no second lock is acquired — and otherwise hands the request to the ordinary external-file entry point, which still fails closed if the lock is held.

Where the association is declared:

| platform | mechanism | payload |
|---|---|---|
| macOS | `fileAssociations` in `packager.json`, emitted by cargo-packager as `CFBundleDocumentTypes` | `extensions: ["md","markdown"]`, `name: "Markdown Document"`, `role: "editor"` |
| Linux | `inkvault.desktop` + `install-associations.sh` inside the portable archive | `MimeType=text/markdown;text/x-markdown;`, then `xdg-mime default inkvault.desktop` |
| Windows | `install-associations.ps1` inside the portable archive | `HKCU\Software\Classes\.md` → `InkVault.md` → `shell\open\command`, with the executable's own icon as the association icon |

The macOS payload was verified by running the packager against a scratch configuration and reading the emitted `Info.plist`, which contained `CFBundleTypeExtensions = [md, markdown]` and `CFBundleTypeRole = Editor`. The Linux and Windows payloads were verified by building both archives and inspecting their contents. Actually installing an association on a target host and observing the file manager deliver a file to a running instance is still **not** verified here — this environment cannot run the GUI — and remains the target-host smoke test this section has always asked for.
