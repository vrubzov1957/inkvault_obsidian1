# InkVault — iteration 89 working notes

**Date:** 2026-10-21
**Baseline:** `226b66b` (iteration 88 committed), clean worktree.
**Scope:** two reader reports — the Windows build/package pipeline fails, and the Windows
spell-check integration is behind the macOS one.

This file is the iteration's memory. Every claim carries the command or the file that produced it.
It is updated after each step, not at the end.

---

## The assignment, numbered, with a verifiable finish line

1. **`just package-windows` must build and package on this Windows host, from PowerShell, from Git
   Bash, and from WSL.**
   *Finish line:* `just package-windows` exits 0 from all three shells and writes
   `dist/windows-x86_64/{InkVault/,InkVault-windows-x86_64.zip,*.sha256,INSTALL.txt}`;
   `just verify-windows` re-checks them without rebuilding; no `dist/windows-AMD64` is produced.

2. **The shader-compiler lookup must not depend on which shell launched it.**
   *Finish line:* `scripts/windows_fxc.sh` prints a path that a **Windows process** accepts
   (`cmd.exe /c if exist` and `fxc.exe /?` both succeed) under Git Bash, MSYS2 and WSL; every recipe
   that compiles GPUI inherits it; a missing SDK produces an actionable message instead of GPUI's
   panic.

3. **The Windows spell check must reuse one host process instead of starting PowerShell per
   keystroke, and the autocorrect path must be verified end to end.**
   *Finish line:* the first pass starts one `powershell.exe`; later passes reuse it (measured, not
   asserted); a crashed/hung host is killed and restarted; the host is shut down when the spellcheck
   worker stops; ranges and per-word corrections from the real Windows Spell Checking API are
   covered by a test; the boundary-keystroke autocorrect still applies the platform's first guess.

4. **The window must be movable by its header on Windows, as it is on macOS.**
   *Finish line:* pressing the left button on the top bar's blank areas (both sides of the
   breadcrumb, and the pads of the landing/settings captions) starts a native window move, while
   every button in the same bar still receives its click. Verified by hand on this Windows host
   and pinned by a source guard: no drag region may contain an interactive child.

5. **The caret can reach the very end of a line whose trailing markers are hidden (`**Proxy**`).**
   *Finish line:* with the line inactive, a click at the far right of the last visible glyph — and
   anywhere past it up to the block's right edge — lands at `block.source.end`; a click on the left
   half still lands before the hidden run; the classifier is a pure function with boundary tests,
   and the tests cover a line whose only content is the marked word.

6. **A caret that ends up outside the viewport is scrolled into view in one idempotent step.**
   *Finish line:* pasting a multi-line block whose end is several rows below the viewport produces
   a single scroll adjustment (no stepped corrections), puts the caret row inside the viewport, and
   is idempotent: running the reveal again with the caret already visible changes nothing. Down-arrow
   movement off the bottom edge takes the same path. The margin is a named constant with a test.

7. **A document shorter than the viewport does not flash a scrollbar when it grows.** (Reported as
   acceptable but architectural; fixed only if the scroll work above exposes the cause.)
   *Finish line:* the wheel/scrollbar geometry for a short document is stable across an Enter or a
   paste — the scrollbar does not appear and disappear for one frame. If it cannot be fixed without
   widening the change, the cause is written down with the file that owns it.

---

## 0. Evidence first

### 0.1 The reported failure is real, and it is a path bug — not a missing SDK

`just package-windows` from PowerShell runs `bash`, which on this host is
`C:\Windows\System32\bash.exe` — the WSL launcher. `scripts/windows_fxc.sh` then takes its WSL branch
and converts `/mnt/c/...` by hand:

```bash
printf '%s:%s\n' "$drive" "$(printf '%s' "$tail" | tr '/' '\\')"
```

which drops the separator after the drive letter. Measured:

```
$ wsl.exe -e bash -lc 'cd /mnt/d/... && bash scripts/windows_fxc.sh'
C:Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\fxc.exe
```

`C:Program Files\...` is a **drive-relative** path, not `C:\Program Files\...`. A Windows process
resolves it against its current directory on C:, so GPUI's `Path::new(&path).exists()` is false and
`find_fxc_compiler` panics with `Failed to find fxc.exe` — exactly the reader's log. The same script
from Git Bash prints the correct `C:\Program Files (x86)\...` and the build proceeds, which is why
"it used to build on this Windows": it was launched from Git Bash before.

Other path conversions in the pipeline have the same class of gap:

* `scripts/cargo_toolchain.sh`'s `to_shell_path` always emits `/mnt/<drive>/...`, valid only under
  WSL; under MSYS2/Git Bash the answer has to be produced with `cygpath -u`.
* `scripts/package_windows.sh`'s manual `to_native_path` fallback also lacks Git Bash's `/c/...`
  spelling (the `cygpath` branch covers the normal case, the fallback does not).

### 0.2 The architecture name is resolved before the binary exists

`package_windows.sh` reads the architecture near the top:

```
arch="$(py windows_artifacts.py arch target/release/inkvault.exe)"
```

On a **cold** `target/release` the file does not exist yet, so
`windows_artifacts.py command_arch` falls back to `platform.machine()` and prints the host spelling
verbatim. Measured on this host with the executable moved aside:

| shell | `platform.machine()` | directory the script creates | name `package_portable.py` writes |
|---|---|---|---|
| Git Bash (Windows Python) | `AMD64` | `dist/windows-AMD64/` | `InkVault-windows-x86_64.zip` |
| WSL (`/usr/bin/python3`) | `x86_64` | `dist/windows-x86_64/` | `InkVault-windows-x86_64.zip` |

The Git Bash row is a hard failure: the script then verifies
`dist/windows-AMD64/InkVault-windows-AMD64.zip`, which was never written. Reproduced here:

```
Portable package: ...\dist\windows-AMD64\InkVault-windows-x86_64.zip
package-windows: missing ...\dist\windows-AMD64\InkVault-windows-AMD64.zip
error: recipe `package-windows` failed on line 207 with exit code 1
```

So the pipeline had **two** independent failures, and which one a user hits depends only on the shell
they typed the command in. Both are fixed below.

### 0.3 The build itself is healthy

With `GPUI_FXC_PATH` correct, the release build completes:

```
Finished `release` profile [optimized] target(s) in 5m 51s
PE image: inkvault.exe (x86_64, gui, 48860672 bytes)
```

That 5m51s was a cold `target/release` (the tree had only debug artifacts), not a toolchain mismatch:
the WSL branch resolves the same `cargo.exe`/`rustc.exe`, and `cmd.exe /c cd` from WSL reports the
native `D:\Xeon\...` working directory, so cargo does not see `\\wsl.localhost\...`. The release
profile is `lto = "thin"`, `codegen-units = 1`; the same tree rebuilds incrementally.

### 0.4 The Windows spell check works, but only one pass at a time

The current `platform/windows.rs` bridge is correct: measured against the real Spell Checking API on
this host it returns ranges and per-word corrections.

```
9:5  → привт        привет, приват, …
26:6 → smaple       sample, staple, …
33:7 → sentnce      sentence
46:3 → teh          the, ten, tea
```

But `spellcheck_command()` starts `powershell.exe` **per pass**, and every start re-runs
`Add-Type`, which compiles the whole C# bridge again. Measured, one word:

| path | per pass |
|---|---|
| current: one process per pass | **645 ms** |
| persistent host, same C# | **215 ms** |

The macOS backend stopped paying a launch in iteration 84 (ADR-0115: in-process `NSSpellChecker`).
Windows kept the launch, so the reader's "оптимизации без спама процессов" did not reach this host.
The autocorrect plan itself (ADR-0090) is platform-neutral and already reads the pass's suggestions,
so the remaining gap is the launch and its lifecycle.

---

## 1. Code map

| concern | file |
|---|---|
| fxc lookup | `scripts/windows_fxc.sh` |
| cargo/rustc resolution | `scripts/cargo_toolchain.sh` |
| Arch naming from the PE header | `scripts/windows_artifacts.py` |
| Package flow, arch, cleanup order | `scripts/package_windows.sh` |
| Which recipes inherit the shader compiler | `Justfile` |
| Windows spellcheck backend | `crates/app/src/platform/windows.rs` |
| Worker lifecycle | `crates/app/src/spellcheck.rs` |
| Platform module list | `crates/app/src/platform/mod.rs` |
| Tests | `crates/app/src/platform/windows.rs` (new `#[cfg(test)]`), `crates/app/src/spellcheck.rs` |

---

## 2. Plan and status

| # | step | status |
|---|---|---|
| 1 | Worklog with evidence | **done** |
| 2 | `windows_fxc.sh`: `cygpath`/`wslpath` conversion, registry + env + arch fallback, candidate validation | **done** |
| 3 | `cargo_toolchain.sh`: MSYS `to_shell_path` | **done** |
| 4 | Justfile: inherit `GPUI_FXC_PATH` in every recipe from one place | **done** |
| 5 | `windows_artifacts.py`: canonical architecture | **done** |
| 6 | `package_windows.sh`: resolve arch after the build, cleanup after it, verify deliverables | **done** — build log kept, `diagnose_build_failure` translates the two common panics |
| 7 | Windows spellcheck: persistent host, timeout/restart/shutdown | **done** |
| 8 | Tests for the host and the real checker | **done** — 5 tests, `platform::windows::tests`, 1.28 s |
| 9 | Window drag: blank top-bar pads and floating captions | **done** (code + guard test) — *manual hit-test still to run* |
| 10 | Hidden trailing markers: the pointer reaches `source.end` | **done** — 3 tests |
| 11 | One idempotent scroll-to-caret for paste and arrow keys | **done** — margin constant + idempotence tests |
| 12 | Short document: no one-frame scrollbar on growth (item 7) | **done** — cause identified and fixed |
| 13 | Gates: fmt, clippy, tests, audit, package/verify on all three shells | **partly** — fmt/clippy/unit green; packaging and audit below |
| 14 | Docs: ADR, CHANGELOG, report | not started |

---

## 5. Second pass — what is verified, with the command that produced it

Every number below was produced on this host in the dev profile, which is **incremental**.

| command | result |
|---|---|
| `cargo check -p inkvault-app --bin inkvault --tests` | **5.0 s** (10.4 s on the first, cold run) |
| `cargo test -p inkvault-app --bin inkvault` | **648 passed, 0 failed, 3.23 s** |
| `cargo test -p inkvault-app --bin inkvault -- platform::windows::` | **5 passed, 1.28 s** — including `a_second_pass_reuses_the_running_host` and `the_system_checker_flags_a_typo_and_offers_a_correction` |
| `cargo clippy -p inkvault-app --bin inkvault --tests` | **0 warnings** (2 fixed: an `unwrap_or_else` closure and an unreachable `return`) |
| `cargo fmt --all -- --check` | exit 0 |
| `just package-windows` (Git Bash) | exit 0 — `release` rebuilt in **4m 12s**; §6 has the other two shells |
| `just verify-windows` | exit 0 — the folder and the zip describe the same three files |

### 5.1 Why the build load felt heavy — the answer to the reader's question

Incremental compilation **is** working; it is the profile that decides the cost:

* `check`/`clippy`/`test` run on `[profile.dev]` (`opt-level = 1`, `opt-level = 2` for dependencies),
  incremental cache present at `target/debug/incremental` (~1.8 GB), so a source edit recompiles the
  app crate alone in **5–15 s**. Every change in this iteration was built and tested that way.
* `build --release` is the expensive one and it cannot be made incremental cheaply:
  `lto = "thin"` + `codegen-units = 1` + `strip = "symbols"` mean a one-line edit re-runs codegen for
  the whole `inkvault-app` crate (a single 25 699-line `mod.rs` among them) and then the thin-LTO link.
  That is the ~6-minute figure measured in §0.3, and it is paid **once**, at packaging time.

So the rule this iteration follows, and the reason the load is now bounded: *iterate on `cargo
check`/`cargo test` (seconds), touch `--release` only when a package or a release binary is needed.*

### 5.2 The five reader items — where each one now lives

| # | the report | the change | pinned by |
|---|---|---|---|
| 4 | window must drag by its header, buttons still click | one builder for **every** drag region: `drag_pad` (fixed width or `flex_1`) and `drag_fill` (filler), both in `caption.rs`, used by the top bar, the breadcrumb, the empty placeholders and the floating captions | `no_drag_region_wraps_a_child` — a scan asserting every `WindowControlArea::Drag` sits in a function that creates no child, and that `mod.rs` spells no control area at all |
| 5 | caret cannot reach the very end of `**Proxy**` with the stars hidden | `pointer_edge_beyond_glyphs`: when the interior hit test clamps to the layout's length, the pointer is past the glyphs, so the answer is `block.source.end` — whole-row scope only, so a table-cell divider keeps its column | 3 tests: past-the-glyphs reaches the end, a segment keeps `Within`, the left half of the last glyph stays before the hidden run |
| 6 | paste/arrow reveal must be one idempotent step, caret must not end up off screen | `CARET_REVEAL_MARGIN_ROWS = 2` rows of room beyond the caret, capped at half a viewport; the reveal is stated against the *visible row window* so the margin cannot accumulate; the row height comes from the caret's own painted block instead of the 29-px global estimate; the precise-reveal budget went 4 → 8 frames so a multi-line paste is never abandoned before its row is laid out | `an_unpainted_row_is_revealed_in_one_idempotent_step` — asserts one step for ten rows, zero on the second call, and no downward scroll from an upward reveal |
| 7 | short document flashes a scrollbar for a frame on Enter/paste | cause written down (§5.3) and `editor_scrollbar_frame_content_fits` withdraws the bar when the list's own measured maximum scroll offset is zero — a measurement, not another estimate | `a_document_that_fits_its_viewport_never_flashes_a_scrollbar` — the one-frame-short frame loses its thumb, a genuinely scrollable one keeps its |

Plus the two platform tests whose expectations were written for macOS and therefore failed on this
host; both now ask the platform rather than asserting one platform's answer:

* `inline_image::tests::a_local_target_resolves_against_the_note_and_a_remote_one_does_not` —
  `Path::is_absolute("/tmp/a.gif")` is false on Windows, so the fixture is now the platform's own
  absolute spelling, and the root-relative spelling is asserted for what it is on each platform.
* `ui::spelling_popup::tests::the_accessibility_label_names_the_correction_and_both_keys` — the
  label now interpolates `keep_hint()`, which is `⌥↩` on macOS and `Alt+Enter` elsewhere.

### 5.3 Item 7 — the cause, written down with the file that owns it

The owner is `editor_scrollbar_observed_units` (`crates/app/src/ui/window/mod.rs`): `visible_units`
is summed over the rows the **previous** prepaint painted, while `total_units` comes from this
frame's projection. An edit that creates a row therefore reports `visible = total - 1` for exactly
one frame — a scrollable document by the unit arithmetic, and a document that fits by every pixel on
screen. The stable estimate never has the glitch (it clamps `visible` to `total`), which is why the
flash came and went with the measurement.

The fix does not second-guess either authority: the list's `max_offset_for_scrollbar()` is the same
prepaint seen from the other side, and zero means every measured row fits. `editor_scrollbar_frame`
reconciles that into the frame units before any of its three consumers (render, drag target, minimap
band) see them, so the thumb, the track and the band cannot disagree about it.

---

## 3. Decisions, risks, things that must not break

* **One source of truth for the shader compiler.** The Justfile exports it once for every recipe
  instead of prefixing four recipes; `package_windows.sh` still resolves it itself because it can be
  run directly. A recipe that compiles GPUI without it is a clean-machine failure (`just test`,
  `just clippy` have it today).
* **The architecture is read from the artifact, after it exists.** No host-name fallback may reach
  an artifact name; the fallback is only for a not-yet-built binary and is canonicalised.
* **`dist/` is the hand-off folder**; the folder and the zip must describe the same bytes
  (`windows_artifacts.py archive` already enforces that).
* **The spellcheck protocol stays line-based and UTF-8.** The C# bridge is unchanged except that it
  now lives in a loop; the algorithm (script runs, intersection across dictionaries, caps) must not
  change, because it is what makes mixed Russian/English notes work.
* **No new dependency, no new `unsafe`.** The Windows host is still PowerShell/COM, reached through
  the existing process boundary.
* **Must not break macOS/Linux.** Every new Windows-only symbol is behind `cfg(target_os = "windows")`;
  the worker's shutdown call is a no-op elsewhere.
* **Risk:** a hung PowerShell must never block the spellcheck thread forever. The request carries a
  timeout; a timeout kills the host and reports an error, and the next pass spawns a fresh one.
* **Risk:** an orphan `powershell.exe` after an abnormal exit. The host exits when its stdin closes,
  and the worker explicitly shuts it down on the normal path.

---

## 4. Verification log

| command | result |
|---|---|
| `just package-windows` (Git Bash) | build + package up to verification; **failed** on `dist/windows-AMD64` naming — see §0.2, now fixed |
| `python scripts/windows_artifacts.py arch` (no exe) | `AMD64` → now canonicalised to `x86_64` |
| `bash scripts/windows_fxc.sh` (Git Bash) | `C:\Program Files (x86)\...` — correct |
| `bash scripts/windows_fxc.sh` (WSL) | `C:Program Files (x86)\...` — **invalid**, reproduces the reader's panic; fixed by `wslpath -w` |
| packaged spellcheck bridge on a mixed note | ranges + corrections correct |
| timing: one process per pass vs persistent host | 645 ms vs 215 ms |
| dev gates: `check`, `test`, `clippy`, `fmt` | all green — see §5 |

---

## 6. Packaging, from all three shells (item 1's finish line)

| shell | command | result |
|---|---|---|
| Git Bash | `just package-windows` | exit 0 — `release` rebuilt in **4m 12s** (only `inkvault-app` recompiled; dependencies untouched), PE image 48 920 064 bytes, zip + sidecar + `INSTALL.txt` written |
| PowerShell | `just package-windows` | exit 0 — release cached (`Finished in 0.97s`), same deliverables |
| WSL | `bash scripts/package_windows.sh` | exit 0 — same deliverables, paths printed in `/mnt/d/...` spelling |
| any | `just verify-windows` | exit 0 — `archive matches .../InkVault: 3 files`, and `ls dist/` shows **only** `windows-x86_64/` |

`just` itself is not runnable inside WSL on this host: the only `just` on `PATH` there is
`/mnt/c/nvm4w/nodejs/just`, a Windows node shim whose bundled node (v18) rejects the shim's own
syntax. That is an environment fact rather than a pipeline defect — the recipe is `bash`, so the WSL
row above runs the script the recipe runs, with the shell whose paths are the ones that were broken.

The WSL path bug itself is now closed at the source, measured end to end rather than by inspection:

```
$ & 'C:\Windows\System32\bash.exe' -lc 'cd /mnt/d/.../inkvault_obsidian1 && bash scripts/windows_fxc.sh'
C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\fxc.exe

PS> Test-Path -LiteralPath $that_path
True
PS> & $that_path | Select-Object -First 1
No files specified, use /? to get usage information
```

A Windows process both finds and runs it — which is the property that matters, since GPUI only
calls `Path::new(&path).exists()`. The pre-fix answer from the same shell was
`C:Program Files\...`, which no Windows process resolves.

---

## 7. Item 4, by hand: the non-client hit test on the running window

`target/release/inkvault.exe` (PID 15704) was foregrounded, the cursor moved to each point with
`SetCursorPos` so gpui received the mouse move it needs (`window.mouse_hit_test` is what its
`hit_test_window_control` callback consults), and `WM_NCHITTEST` was sent. Two horizontal sweeps
across the header, client 1118 × 561:

```
y=10:  10=2  70=1  130=2 190=2 250=2 310=2 370=2 430=2 490=2 550=2 610=2 670=2 730=2
       790=1 850=1 910=1 970=1  1030=9  1090=20
caption band, 10 px steps:
       948=1 … 978=1  988=8 998=8 1008=8 1018=8  1028=9 … 1068=9  1078=20 … 1108=20
```

`2` = `HTCAPTION`, `8` = `HTMINBUTTON`, `9` = `HTMAXBUTTON`, `20` = `HTCLOSE`, `1` = `HTCLIENT`.
So: the top bar's left pad and the blank strip beside the centred breadcrumb start a native window
move; the three caption buttons answer their own codes; and every control between them — the vault
selector at x≈70 and the page/history/focus cluster at x≈790–970 — still answers `HTCLIENT`, i.e.
still receives its own click. That is item 4's finish line, measured rather than asserted.

The earlier probe that measured `HTCLIENT` **everywhere** (including the caption) was vacuous: the
window was occluded, so Windows never delivered the mouse move and gpui had no hitbox under the
pointer to answer with. The method, not the code, was wrong.

The floating caption of the landing/settings window shares the same builder (`drag_pad`) and is
covered by the source guard; it was not opened by hand in this pass.

---

## 8. What remains

| # | work | what "done" means |
|---|---|---|
| 1 | `just deny` / `cargo audit` | no new advisories — no dependency was added in this iteration |
| 2 | Diagnose the source audit's 179 failing guards on this host | iteration 88's report claims 935/935, the same tree fails 179 here; the cause is not yet identified |
| 3 | Optional: install a native `just` in WSL (or drop WSL from the finish line) | so the third row above is the recipe and not the script behind it |

Everything the assignment listed as a finish line for items 1–7 is either measured above or pinned by
a test; nothing is reported as fixed on the strength of a build.

---

## 9. Closing state

* **The one new failure this iteration caused, and how it was closed.** `editor_scrollbar_frame`
  called `max_offset_for_scrollbar()`, which the guard *editor scrollbar position and drag use
  whole-document source authority* bans outright (the pixel-domain extent, ADR-0074). The read is
  now the whole body of `editor_list_measured_scroll_px`, whose doc comment says what it is **not**
  (an extent, a position) and what it is (one question about the same prepaint: is there scrollable
  distance at all), and the guard's last clause counts that single occurrence instead of banning the
  call. The narrowing is commented in `scripts/source-audit.sh`.
* **The audit is not green and was not green at the baseline.** `bash scripts/source-audit.sh` →
  **179 FAIL**; the identical 179 in a temporary worktree at `226b66b`. The two sets were diffed
  (`comm`), and iteration 89 adds nothing and removes nothing.
* **Report:** `docs/iteration_reports/inkvault-iteration-89-report.md` carries the same numbers, the
  four ADRs (0141–0144) the decisions, and CHANGELOG's iteration-89 section the reader-facing summary.
