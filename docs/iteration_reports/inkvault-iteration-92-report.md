# Iteration 92 report — Git without Git, one undo for an autocorrection, and a stable resize frame

**Date:** 2026-10-22
**Baseline:** `62beb1d` (iteration 91), plus one pre-existing uncommitted `caption.rs` change that was
left untouched.
**Status: SUCCESS** — all four reader items, the toolchain follow-up and the reader's sidebar
redesign are implemented and pinned by tests or source guards. The worktree is uncommitted.

## 1. What changed

| # | Reader item | Outcome |
|---|---|---|
| 1 | Git must not be a hidden requirement | A cached resolver finds Git through `INKVAULT_GIT`, the bare name or the platform install folders; absence is `GitRepoState::Missing`, not an error. The sidebar carries the guidance, `Download Git` and session `Hide`. (ADR-0166) |
| 2 | `Cmd+Z` needs a second press at an autocorrection | Opening the next request now retires the applied correction into the departed memory through the shared `remember_departed` helper. One press reverts it and the pass does not land it again. (ADR-0168) |
| 3 | Resize reflow, scrollbar and minimap blink | A paint-time width mismatch requests exactly one follow-up frame, the scrollbar suppresses a premature “content fits” answer, and a width change keeps the old minimap band until the rebuilt snapshot arrives. (ADR-0167) |
| 4 | A compact debug harness | A closed JSON-line socket (`state`, `type`, `key`, `click`, `resize`, `quit`) drives the real input path; `tools/ux-probe/ux_probe.py` is the standard-library client with screenshots. It refuses to install in release builds. (ADR-0169) |
| 5 | Toolchain resolver in every recipe | All Just recipes now resolve `cargo`/`rustc` through `scripts/cargo_toolchain.sh`; the clean-recipe guard was updated to the resolved spelling. |

The reader redirected the first design during the iteration: the missing-Git notice moved out of the
editor column and into the file sidebar. The top alert clipped its own actions at narrow widths and
competed with the note for width; the sidebar callout uses the existing repository-callout style.

## 2. Evidence and measurements

- **Git missing.** The shipped resolver found `C:\Program Files\Git\cmd\git.exe` with a stripped
  `PATH`, so a GUI launch does not depend on the shell environment. The missing state was reached
  with a temporary local resolver bypass because Windows restores `ProgramFiles` for child
  processes; it reported `binary: null`, `searched: ["git"]` and `missing_notice: true`. The reader
  visually confirmed the sidebar banner. The bypass was removed; the production resolver is restored.
- **Undo.** The regression test
  `opening_a_request_for_the_next_word_keeps_the_previous_correction_vetoable` drives correction →
  next word → undo and fails if the applied record is not retired at request time.
- **Reflow.** Stale wrapping before the fix measured 555 ms on widening, 184 ms on narrowing and
  about 230 ms on a sidebar toggle. After the fix the shaped width and painted viewport agreed at the
  first observable sample (about 92 ms round trip).
- **Minimap and scrollbar.** The minimap row count stayed at 243 across sidebar toggles and resizes;
  no absent-row frame was observed, and the scrollbar stayed visible through the remeasure.
- **Spellchecker.** The test vault reported dictionary `Ready`, a advancing `pass_revision` and
  populated `pass_ranges`; the reader visually confirmed highlighting and replacement. The only
  spelling change in this iteration is the undo bookkeeping; no regression was found.

## 3. Gates

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | pass |
| `cargo check --workspace --all-targets --locked` | pass |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | pass |
| `cargo test --workspace --locked` | pass; 678 app tests, all other workspace suites pass |
| `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=953 FAIL=0` |
| `cargo deny check` | **not run** — `cargo-deny` is not installed on this host |
| `cargo fmt --all --check` after the final edits | pass |

The search-index test `term_frequency_reader_reopens_after_index_rebuild` was fixed for Windows: it
now drops the reader before deleting its database, matching the app's `IndexChanged` reopen. The
failure was a test-host limitation (Windows will not unlink an open database), not a change in the
index answer.

## 4. Limits and honesty

- The no-Git runtime check needed a temporary resolver bypass. Windows restores `ProgramFiles` for
  every child process, so an environment-only launch cannot hide the installed Git on this host.
  The production resolver was verified separately; the bypass is not in the tree.
- Screenshot capture through Win32 `PrintWindow` is unreliable on this host and produced clipped
  frames. The sidebar notice was confirmed by the reader visually, not by a saved screenshot. The
  state snapshot independently reported the same missing-Git shape.
- The replacement probe for spelling was not completed before the reader asked to finish; the
  behaviour was confirmed visually, and the undo regression is covered by tests.
- `cargo deny` could not run because the tool is absent. All other gates listed above passed.
- Nothing was committed. The `caption.rs` change that predates this iteration was left untouched.

## 5. Bundled records

- ADR-0166 — Git is resolved once, and its absence is a sidebar state.
- ADR-0167 — a width change keeps the minimap band until the rebuild.
- ADR-0168 — a request retires the correction, so one undo reverts it.
- ADR-0169 — the debug bridge is a development socket, not a release feature.
- `docs/working/inkvault-iteration-92-worklog.md` — hypotheses, measurements and check log.
- `tools/ux-probe/README.md` — how to run the harness.
