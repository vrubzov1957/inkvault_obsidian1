# Iteration 93 report — Git history that belongs to one note, a rename field that warns, and a find readout in the status bar

**Date:** 2026-10-22
**Baseline:** `2bc1113` (iteration 92). The worktree started clean; everything below is uncommitted.
**Status: SUCCESS** — all eleven reader items are implemented and pinned by a test or a source guard.
Item 9 is verified structurally and by a live probe; its visual half is recorded as a manual check.

## 1. What the reader asked for, and what happened

| # | Reader item | Outcome |
|---|---|---|
| 1 | A copied note inherits the donor's history | Fixed. `--follow` is bounded at the newest **copy** commit: the note keeps the commit that created it and loses nothing of its own, while a rename still carries the trail. Probed on the reader's vault (`обс-93.md`) and by a repository test that fails on the old code. (ADR-0171) |
| 2 | The rename field should flag a taken name | Done. While typing, a stem whose target already exists in the folder paints the whole word in the theme's error colour, in all three lanes (tree, flat list, header). Read from the vault tree, one lookup per frame. |
| 3 | Initializing Git should start the hourly auto-commit | Done. The probe records why it ran; only our own `InitRepo` sets 60 minutes and persists it. A vault that already had a repository is untouched. (ADR-0174) |
| 4 | Temporary workspace: one-line rows, no Git prompt | Done. One-line rows come from the resolver rule, the sidebar never asks to initialize, and Settings → Files and links has the Git row (with install guidance when Git is absent). (ADR-0174) |
| 5 | Vault switcher colours from the theme | Done. Active row is `ElementSelected` under `Text`, inactive rows are `TextChrome`; a source guard keeps the accent out of the popup. |
| 6 | Top-left inset is macOS-only | Done. A pure `(platform, fullscreen)` function decides it: windowed macOS keeps 66/70 px, Windows and Linux get 0, macOS fullscreen gets 0. (ADR-0175) |
| 7 | The locked-tab padlock should be grey | Done. It takes the muted icon role through the one `locked_icon_color` helper. (ADR-0170) |
| 8 | Selected empty lines and rules must show the selection | Done. A selected empty row paints a one-space band, a selected rule paints the band across the row, and nothing is painted when nothing is selected. No glyph is invented. |
| 9 | The column correction lags on widening | Fixed structurally. The column is `w_full()` capped by the typographic limit, so layout resolves the width in the frame that first sees the wider container; the measured pixel number is now only used for pixel arithmetic. (ADR-0172) |
| 10 | `Find` should go to the next match below the screen | Done. `find_next_below` is a pure, tested choice; the control wraps to the first match with a message. The steppers keep their one-match-no-wrap meaning. (ADR-0173) |
| 11 | The match counter belongs in the status bar | Done. The panel lost its counter block; the status bar shows the counter (or the find message) only while the find bar is open. The cross-fade state went with the block that needed it. (ADR-0173) |

## 2. Evidence and measurements

- **The history artefact (item 1).** The reader's own vault reproduces it: `git log --follow -- обс-93.md`
  crosses `bb565f8` (R), `7ececdc` (C094 from `обс-92.md`), `c0284be` (R), `08e442b` (C099 from
  `обс-91.md`), … back to 2026-10-14. `git log --follow -M -C --diff-filter=C -n1 --format=%H` on that
  path answers `7ececdc` — exactly the boundary the fix cuts at, so that note now shows its own
  commits and nothing older.
  `a_copied_note_does_not_inherit_the_history_of_its_donor` builds the reader's scenario (copy →
  auto-commit → rename) and asserts the history is exactly the rename and the auto-commit; it fails on
  the old code, which listed the donor's two commits too. The rename test that still finds `baseline`
  through `R100` proves the trail the app owns is unaffected.
- **`--follow` cannot be configured to renames-only.** Measured on git 2.56: without `-C`, with
  `--no-renames` and with `diff.renames=false`, the followed chain still walks into the source of a
  `C100` entry. That is why the boundary is ours and not a Git flag.
- **The reflow lag (item 9).** Probed on macOS with the iteration-92 debug bridge, with the window
  focused: a window resize (900 → 1400) and a sidebar toggle both left every sampled frame reporting
  `painted_viewport_width == viewport_width`, and the settle was inside the same sample (≤ 40 ms).
  Narrowing (1400 → 980) moved `readable_width` 723.76 → 636 and the wrap 83 → 73 columns in that
  same sample. The same run typed a paragraph, opened the find bar, renamed with a conflicting name
  and opened Settings without a panic.
- **Why the probe cannot prove the visual half.** The snapshot exposes the frame's *inputs* (the
  width the rows were built from), not the painted column width, and the driver's screenshot path is
  Win32-only. The structural claim — that no previous-frame measurement participates in this frame's
  geometry — is what the audit guard pins.
- **One test was wrong, not the code.** `a_glyphless_row_knows_when_the_selection_covers_it` asserted
  that a selection *inside* a text row does not cover it; the predicate is an overlap test, and
  overlap is the correct semantics (the renderer only asks about rows with no glyphs). The test was
  corrected and now also asserts the true negative (a selection ending before the row).

## 3. Changed and new files

| Path | What changed, and why |
|---|---|
| `crates/app/src/git/command.rs` | `copy_boundary` + the cut in `history_file`; regression test (item 1) |
| `crates/app/src/ui/window/rename_helpers.rs` | `rename_target_conflicts` over the vault tree (item 2) |
| `crates/app/src/ui/window/mod.rs` | rename lanes use the conflict colour; `render_status` carries the find readout; the switcher row is `TEXT` on `BG_SELECTED`; `EditorColumnWidths` handed to the row builder (items 2, 5, 9, 11) |
| `crates/app/src/ui/window/editor_render.rs` | `EditorColumnWidths` struct; the block is `w_full()` capped by the typographic limit; the selection band for glyph-less rows (items 8, 9) |
| `crates/app/src/ui/editor_block.rs` | `selection_covers_block` and its test (item 8) |
| `crates/app/src/ui/window/find.rs` | `reveal_find_match` asks `find_next_below`; the counter block is gone; `find_status_readout`; the cross-fade comment moved with the block (items 10, 11) |
| `crates/app/src/ui/window/find_helpers.rs` | `find_next_below`, pure and tested (item 10) |
| `crates/app/src/models/find_state.rs` | `event_fade` removed: nothing paints it anymore (item 11) |
| `crates/app/src/ui/shell.rs` | `locked_icon_color` answers the muted icon role (item 7) |
| `crates/app/src/ui/window/chrome_helpers.rs` | `window_control_arrangement`, `landing_top_insets` and their test (item 6) |
| `crates/app/src/ui/window/landing.rs` | asks the inset function once per frame with the window's own fullscreen state (item 6) |
| `crates/app/src/models/git_state.rs` | the probe records why it ran (`RepoProbeOrigin`) (item 3) |
| `crates/app/src/ui/window/git.rs` | the init sets and persists the hourly interval; the temporary workspace is never asked; the settings Git row goes through the same request (items 3, 4) |
| `crates/app/src/ui/window/settings.rs` | Settings → Files and links: the Git row and its install guidance (item 4) |
| `crates/core/src/shell/resolver.rs` | a temporary workspace resolves one-line rows (item 4) |
| `crates/core/src/shell/tests.rs` | the resolver rule test (item 4) |
| `crates/app/src/ui/window/debug.rs` | comment: a click cannot be synthesized here, and what works without a pointer |
| `scripts/source-audit.sh` | guards re-pinned to the new contracts (padlock, readable width, the steppers/`Find`, the panel template, the find readout) |
| `docs/adr/0170…0175` | the six decisions below |

## 4. Important decisions

- **[ADR-0171](../adr/0171-iteration-93-a-notes-history-is-its-own-path-lineage.md)** — a note's
  history is its own path lineage. A rename carries the trail; a copy starts a new one. The boundary
  is one extra `git log --diff-filter=C`, on the worker, only when the popup asks.
- **[ADR-0172](../adr/0172-iteration-93-the-readable-column-is-a-layout-constraint.md)** — the
  readable column is a layout constraint, not a measurement from the previous frame.
- **[ADR-0173](../adr/0173-iteration-93-the-find-readout-lives-in-the-status-bar.md)** — the find
  readout is a status-bar line; `Find` is the coarse "next below the screen" gesture.
- **[ADR-0174](../adr/0174-iteration-93-a-vault-that-gains-a-repository-starts-with-an-hourly-auto-commit.md)**
  — an init turns the hourly auto-commit on; the temporary workspace is never versioned or asked.
- **[ADR-0175](../adr/0175-iteration-93-the-landing-window-reserves-a-corner-only-where-the-app-draws-over-the-system.md)**
  — the landing window reserves the top-left corner only on windowed macOS.
- **[ADR-0170](../adr/0170-iteration-93-a-lock-states-a-property-so-it-is-not-the-accent.md)** — a
  lock states a property, so it is not the accent.

## 5. Checks

| Command | Result |
|---|---|
| `cargo fmt --all --check` (through `scripts/cargo_toolchain.sh`) | pass |
| `cargo check --workspace --all-targets --locked` | pass |
| `cargo clippy --workspace --all-targets --all-features --locked` | pass; the only warning is the pre-existing future-incompat one about `block 0.1.6` / `proc-macro-error2 2.0.1`, which is old and not from this iteration |
| `cargo test --workspace --locked` | pass: 27 suites, 1116 tests, 0 failures |
| `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=954 FAIL=0` (the 954th guard is this iteration's bundled-docs check) |
| `bash scripts/cargo_toolchain.sh --run build -p inkvault-app` | pass |
| Live probe on macOS (`--debug-bridge 7421` on a scratch vault in `/tmp`) | the window painted, typed, resized, toggled the sidebar, opened find, renamed and opened Settings with no panic; every sampled frame after a width change reported `painted == viewport` |
| `cargo deny check` | **not run**: `cargo-deny` is not installed on this host (`error: no such command: deny`) — same as iteration 92 |

Old failures: none were present at the start and none were suppressed. The one failure that appeared
mid-iteration (`a_glyphless_row_knows_when_the_selection_covers_it`) was a wrong expectation in a test
I wrote this iteration, and it was corrected rather than relaxed.

## 6. Build, run and manual verification

```bash
just dev                      # or: bash ./scripts/cargo_toolchain.sh --run run -p inkvault-app
just debug-dev --debug-bridge 7421 <vault>   # the development harness
```

Manual checks the automated ones cannot cover:

1. **Item 9.** In a vault with long paragraphs, hide the sidebar (`Cmd+\\`) and watch the wrap: the
   text should follow the new width in the same frame, with no second step. Then drag the window's
   edge wider and check the same.
2. **Item 8.** Select across empty lines and across a `---` rule: each should paint a band. Deselect
   and confirm nothing is drawn.
3. **Item 2.** In the sidebar, `F2` a note and type the name of a sibling: the word turns red as you
   type; clearing the conflict turns it back.
4. **Item 6.** On Windows, the landing window's list should start at the very top; on macOS
   fullscreen, likewise.
5. **Item 3.** In a vault without a repository, press `Initialize Git` and open Settings → Files and
   links: the auto-commit row should say hourly.

## 7. What was not done, and the limits of what was

- **Item 9's visual half.** The claim that the glyphs follow the container in the first frame is
  structural (layout resolves the width; no previous-frame measurement is used) and was probed for
  the frame numbers, but it cannot be *seen* by a machine on this host: the driver's screenshot path
  is Win32-only and the state channel exposes the frame's inputs, not the painted column width. The
  manual step above is the check.
- **Tables and the minimap still lag one frame on a width change.** Their widths are pixel numbers
  computed from the measured viewport, and the reconciliation frame (ADR-0167) refreshes them. This
  is documented rather than fixed: the text wrap, which is what the reader sees, no longer waits.
- **A click cannot be synthesized on macOS.** The iteration-92 harness refused it on purpose; I tried
  the alternative (`Window::dispatch_event`) and it does not compile from this crate: GPUI 0.2.2's
  `DispatchEventResult` is not exported, so the call is rejected with a private-type error. The
  refusal message now says that, and what works without a pointer on every platform is the whole
  keyboard route (`key` / `type`), which is what the probe used.
- **Linux was not tested.** Item 6 gives Linux the same rule as Windows (no reservation) and says so
  in the ADR; it is a default chosen from gpui's undecorated window path, not a measurement.
- **The temporary workspace was not exercised with a real system vault in this iteration** beyond the
  resolver rule and its test; the sidebar behaviour follows from `is_temporary_workspace`, which was
  already the rule for its other surfaces.

## 8. What the next iteration should know

- The audit guards for the find bar were re-pinned, not just fixed: they now state the status-bar
  contract. A future change to the find bar should read ADR-0173 first, because three of the old
  guards described the panel block that no longer exists.
- `EditorColumnWidths` is the one place a row learns its width. If a new surface needs the readable
  column, it should ask for `cap` (a constraint) or `resolved` (a number) deliberately; the audit
  guard `line-number chrome never expands the authoritative readable editor width` will fail if the
  two are merged again.
- The history boundary lives in `history_file`. Any other surface that wants a history listing should
  go through it rather than calling `git log --follow` directly, or it will inherit the artefact this
  iteration removed.
- The debug bridge can drive the app on macOS with the keyboard; only `click` and `shot` are
  Windows-only. A probe that needs a click can usually be rewritten as `cmd-p`, `cmd-n`, `cmd-\\`,
  `f2`, `cmd-f`.
