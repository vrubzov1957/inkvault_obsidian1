# InkVault — Iteration 56 report

**Date:** 2026-10-03
**Status: SUCCESS on every gate, and verified on a Windows host.** Iteration 56 did the work the macOS
branch had never needed: it made the project build, package and *run* on Windows, and then fixed the two
window defects the first Windows build exposed — no window controls and no way to drag the window. Final:
audit **`PASS=778 FAIL=0`** (777 guards), `cargo clippy --workspace --all-targets --locked -- -D warnings`
clean, `cargo fmt --all --check` clean, **`cargo test --workspace --locked` 589 passed / 0 failed**, and
`just package-windows` producing the folder, the zip and its SHA-256 sidecar.
**`cargo deny` is not installed in this environment and was NOT run.**

Baseline: the end of iteration 55 (`docs/iteration_reports/inkvault-iteration-55-report.md`, audit
`PASS=763 FAIL=0`, 595 tests). This report is not a field-request iteration: the requests were "make the
Windows branch work" and, afterwards, three defects the user found by using the first Windows build.

## Diagnosis

### What did not build at all

Four separate things stood between the repository and a runnable Windows binary, and only one of them was
a packaging question.

1. **The shader compiler was unreachable.** gpui 0.2.2 compiles its shaders with `fxc.exe` and looks for it
   in three fixed paths, none of which is where a normal Windows SDK install puts it, so the build panicked
   with `Failed to find fxc.exe` before reaching our code. `scripts/windows_fxc.sh` now searches
   `$GPUI_FXC_PATH` → `PATH` → every installed SDK (newest first, architecture directory chosen from the
   machine's own arch), and is wired into `just dev/debug-dev/perf-dev/build-release`, into
   `scripts/package_windows.sh` and into CI.
2. **`clippy -D warnings` failed on Windows only.** `pause_prepared_audio` / `resume_prepared_audio` had no
   callers, and `four_second_wav` existed only for a macOS test.
3. **`just test` failed on three tests**, and the failure was a real bug rather than a platform quirk:
   `to.join("/a.md")` produces `\a.md` on Windows, so renaming a folder rewrote every nested path (session
   entries, tree labels) to the drive root. `VaultRelativePath::replacing_prefix()` fixes it; on Unix the
   behaviour is byte-for-byte what it was.
4. **The release binary opened a console window.** `#![cfg_attr(all(windows, not(debug_assertions)),
   windows_subsystem = "windows")]`.

### The console window that blinked on every keystroke

The spell checker runs a PowerShell bridge on every document pass, and a GUI-subsystem process that starts
a console program gets a console allocated for the child and painted while it lives. `platform::
hide_console_window()` applies `CREATE_NO_WINDOW` (the documented constant from `winbase.h`, inlined so no
new dependency is needed) and is a no-op off Windows, so every call site reads the same on every platform.
It is applied to the spell checker, git, the font catalogue, rich clipboard, the TTS host and Read Aloud.

### The Windows packaging recipe

`just package-windows` builds the release binary, stages `dist/windows-x86_64/InkVault/` (the executable,
`README.md`, `install-associations.ps1`), writes `InkVault-windows-x86_64.zip`, its `.sha256` sidecar and
a top-level `INSTALL.txt`, and verifies the result: PE header and subsystem, architecture read from the
binary rather than from `uname -m`, zip contents against the folder, checksum against the archive.
`just verify-windows` re-runs the checks without rebuilding. Flags `--no-folder` / `--no-handoff` stage
only what is asked for.

Which shell runs the recipe is not the toolchain it drives, so the script asks the toolchain:
`scripts/cargo_toolchain.sh` prints plain `cargo` when there is one and otherwise the Windows rustup shim
found through `cmd.exe` interop; `package_windows.sh` refuses to continue when `rustc -vV` reports a
non-Windows host, and converts `CARGO_TARGET_DIR` to a Windows path because `cargo.exe` would read
`/mnt/d/…` as `\mnt\d\…`. Both `just package-windows` and `bash scripts/package_windows.sh` therefore work
from a WSL shell that has never seen a Rust toolchain of its own.

## What was done

### The window had no title bar and could not be dragged

gpui creates Windows windows with `WS_SYSMENU | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX` and
**never** sets `WS_CAPTION` (`gpui/src/platform/windows/window.rs`), so Windows has no title bar to draw.
`TitlebarOptions::appears_transparent` only switches `WM_NCCALCSIZE` handling, and turning it off would not
conjure a caption — it would only disable gpui's own hit-test handling, which is the whole mechanism.
So the app draws its own caption:

- `windows_caption_cluster` builds minimize, maximize/restore and close, each tagged with a gpui
  `WindowControlArea`. gpui answers `WM_NCHITTEST` with `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE` and
  **Windows performs the action itself**, which is where snap layouts, the maximize/restore toggle and the
  standard button behaviour come from; app-side click handlers would reimplement all of it and would still
  miss the parts only the window manager knows. The maximize glyph follows `Window::is_maximized()`, read
  per frame: gpui 0.2.2 has no window-state callback on Windows, but maximizing resizes the client area
  and that resize repaints us.
- `floating_windows_caption` pins the same cluster to the top-right corner of the landing, vault manager
  and settings windows, which have no topbar of their own; their roots are `relative`, so it floats rather
  than displacing their content.
- Three new bundled glyphs (`window-minimize.svg`, `window-maximize.svg`, `window-restore.svg`), registered
  in `assets.rs`, with the close button reusing the existing `x.svg`.

### The caption did not work, and the reason was ours

The first caption build had hover and nothing else: the snap-assist flyout appeared over the maximize
button (so `WM_NCHITTEST` was answering correctly) but no click did anything and the window could not be
dragged. Three probes against the running binary settled it:

| probe | result | what it ruled out |
|---|---|---|
| `WM_SYSCOMMAND SC_MAXIMIZE` | window maximizes | the window, the thread and gpui's size path are fine |
| `WM_NCHITTEST` over the maximize button | `9` (`HTMAXBUTTON`) | the control areas are painted and hit-tested correctly |
| `WM_NCLBUTTONDOWN` + `WM_NCLBUTTONUP` | nothing | gpui never records the press |

gpui's `handle_nc_mouse_down_msg` treats a mouse-down the app *answered* — `propagate == false` **or**
`default_prevented` — as handled and returns `Some(0)`, which both skips recording the press and suppresses
`DefWindowProc`, so the OS never starts the caption drag either. An instrumented build (temporary
`tracing::warn!` listeners on the caption button) showed the app *does* receive both the synthesized down
and up — so the flag being set was `default_prevented`, and gpui sets it in exactly one place: the
focus-transfer listener it registers for every element with `track_focus`, which fires on mouse-down
whenever that element's hitbox is under the pointer. The workspace root was `size_full()` **and**
`track_focus(&self.focus_handle)`, i.e. a focusable element covering every pixel of the window, so it
answered every mouse-down in the app.

**Fix:** the workspace focus handle moved from the full-window root to the editor, in both of
`render_editor`'s return paths — the surface that is actually typed into. Click-to-type is unchanged,
`window.focus(&self.focus_handle)` still resolves (the handle is rendered), and key actions still bubble
from the focused node up to the root that owns the `on_action` handlers. There is no alternative fix:
gpui cannot move a window from the app side at all (`Window::start_window_move` is a no-op outside X11),
so window dragging can only come from the OS, and the OS only performs it when gpui lets `DefWindowProc`
run.

### Three cosmetic defects the user found on the same build

- The 76 px macOS traffic-light pad was still reserved on Windows, in front of the vault selector. The pad
  exists because macOS draws its lights over the app's own pixels; Windows draws no title bar at all, so
  the pad is now compiled out there and the bar's own padding is the inset. The matching left padding in
  editor-focus mode went with it.
- The caption cluster was separated from the editor controls by a gap that existed only to be a drag
  target. Once dragging worked through the topbar's empty middle (the breadcrumb strip is already a
  `Drag` region), the gap had no job: it is gone, and the cluster sits flush at the right end, which is also
  what shifts the right-hand controls (pane toggle, git, reading mode) left by the cluster's width on
  Windows and by nothing at all on macOS.
- The buttons sat on a slightly different rectangle than the controls beside them: the topbar behind them is
  `TabBarBackground` while `controls` is `SurfaceBackground`. The cluster now paints `BG_TAB`.

## Changed / new files

- `crates/app/build.rs` (new) — compiles the icon and `VERSIONINFO` into the `.exe` on Windows only, with a
  generated `.rc` so no binary blob is committed.
- `crates/app/examples/generate_windows_icon.rs` (new) — renders `InkVault.ico` (16/24/32/48/64/128/256) from
  the same `InkVault.png` the macOS icon uses.
- `crates/app/assets/icons/window-{minimize,maximize,restore}.svg` (new).
- `crates/app/assets/InkVault.ico` (new, generated).
- `crates/app/src/{assets.rs,main.rs,bootstrap.rs,Cargo.toml}` — asset arms, subsystem attribute, window
  bounds, build dependency.
- `crates/app/src/ui/{window.rs,icons.rs}` — the caption, the focus-handle move, the pad and gap.
- `crates/app/src/{platform/mod.rs,platform/windows.rs,spellcheck.rs,font_catalog.rs,git/command.rs,rich_clipboard.rs,plugins/tts_host.rs,plugins/read_aloud.rs}` — `CREATE_NO_WINDOW`.
- `crates/app/src/plugins/tts_host.rs` — dead `pause/resume_prepared_audio` removed.
- `crates/core/src/{paths.rs,session.rs,vault/decorations.rs,external_workspace.rs}` — `replacing_prefix()`.
- `scripts/{package_windows.sh,windows_artifacts.py,windows_fxc.sh,cargo_toolchain.sh,package_portable.py,source-audit.sh}`
  (new and changed), `justfile`, `.github/workflows/{ci.yml,manual-packages.yml}`,
  `docs/release/cross-platform-packaging.md`, `README.md`.

## Checks

| gate | result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | **589 passed / 0 failed** |
| `scripts/source-audit.sh` | **PASS=778 FAIL=0** |
| `just package-windows` | folder + 15.6 MB zip + sha256, `PKG_EXIT=0` |
| zip read back by `System.IO.Compression.ZipFile` | 3 entries, sizes match the folder |
| `InkVault.exe` launched from `dist/windows-x86_64/InkVault/` | starts and stays up |
| caption maximize / restore, minimize, close | act (verified; see below) |
| window drag from the topbar | acts |
| macOS | **not run on a host.** All changes are `cfg`-gated; `packager.json`, `package_macos.sh` and the `.app` build were not touched |

Host evidence for the caption, collected against the running binary rather than asserted: `SC_MAXIMIZE`
maximizes the window; `WM_NCHITTEST` returns `9` over the maximize button; a synthetic
`WM_NCLBUTTONDOWN`/`WM_NCLBUTTONUP` pair was a no-op before the focus fix and maximizes the window
(`rect 72,75 1131x569` → `-7,-7 1293x685`, `zoomed=True`) after it. The user confirmed by hand that
minimize, maximize, close and dragging all work.

## Known limitations

1. **`cargo deny` was not run** — not installed in this environment, and that was true before this iteration.
2. **No NSIS installer.** The request was a portable folder plus a zip; file association is a separate
   optional PowerShell script the user runs deliberately.
3. **macOS was not run.** The claim is structural (`cfg`-gated changes, `replacing_prefix` is byte-identical
   on Unix, the traffic-light pad and the macOS padding path are untouched), not observed.
4. **The maximize glyph has no state callback behind it.** It is read per frame, which is correct because
   maximizing resizes the client area and repaints, but a future gpui with a window-state callback would be
   the cleaner source.
5. **`WINDOW_MINIMIZE` / `WINDOW_MAXIMIZE` / `WINDOW_RESTORE` are `cfg(windows)`-only constants.** That is
   deliberate — unused constants are warnings and this crate builds with `-D warnings` — so the Linux and
   macOS test run of `icons::ALL` does not cover those three files. Their registration in `assets.rs` is
   unconditional, and `every_bundled_icon_file_is_registered` walks the icon directory on every platform, so
   the files themselves are still covered there.
6. **The window-position bug fixed in `crates/core` was found by a test, not by a report.** Nothing in the
   field had hit it yet; it is recorded here because a Windows-only path bug that a macOS-only team cannot
   reproduce is exactly the class this iteration exists to catch.

## What matters next

1. **Run the macOS build once.** Every claim about it in this report is a source-level argument. The
   traffic-light pad is the one thing that changed shape, and only on Windows.
2. **Decide whether the caption should follow the platform.** Right now macOS gets system lights and Windows
   gets drawn ones, which is correct and is what the code does. If the product ever wants one look across
   both, that is a design decision, not a bug fix, and it would mean drawing the caption on macOS too.
3. **The next platform-shaped bug will be another `#[cfg]`-only path.** Iteration 56 found one real data
   bug (nested paths on rename) hiding behind a platform difference. The audit now has Windows guards, but
   the general lesson is that the Windows build needs a routine smoke pass, not a one-off.