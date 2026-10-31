# Working document: iteration 106 — hover has an owner, a staged rename keeps its history, and a table cell reveals and selects its own text

> Document status: closed · Completed: 2026-10-31
> This is the iteration's memory. It describes the working tree as it stood when the iteration
> closed, not the plan it started from; every state below has an artefact or a command behind it.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1 | The Git sidebar's hover shows the `+`/`−`/revert controls on the row the pointer is actually over, and keeps them there | The hovered row is named by its **identity** (section + path, or the section header), not by its position in the list; a status refresh, a stage/unstage, or a filter keystroke cannot move the controls to another file; a leave only clears the row it belongs to; a row that leaves the list drops its hover | done | `GitHoverTarget`, `next_git_hover`, `GitChangeRow::hover_target` in `ui/window/git.rs`; 3 tests in `hover_tests`; ADR-0230 |
| 2 | A manual commit from the Git sidebar after a rename/move inside the repository keeps the history | Staging either half of a move stages the other, so the commit records `R100 old → new`; `git log --follow` from the new path reaches the commit before the move; the working tree has no leftover deletion | done | `rename_partner`/`head_blob` in `git/command.rs`, used by `set_staged` and `set_all_staged`; 3 integration tests (bulk stage, deleted half only, auto-commit); ADR-0231 |
| 3 | Bold/italic markers reveal in a table cell when the caret touches them, like everywhere else | A caret inside `**bold**` in a cell projects the four asterisk bytes as visible text; the cell that does not hold the caret stays collapsed; the replacement runs (`\|`, `<br>`) keep collapsing so iteration 105's atomic delete is unchanged | done | `project_table_row(.., caret)`, `project_table_cell(.., reveal)`, `collapse_escaped_pipes` in `display_map/builder.rs`; 2 tests in `cell_reveal_tests`; ADR-0232 |
| 4 | Triple click in a table cell selects that cell's text, not the whole row | A third click with the pointer in a cell selects exactly the cell's source range; outside a table it still selects the line | done | `table_keys::table_cell_range_at`; `begin_editor_click_selection` selects the cell; 2 tests in `table_keys::tests`; ADR-0232 |

States: `not started` · `in progress` · `partial (remaining: …)` · `done` · `unclear (question: …)` ·
`not done (reason: …)`

## 2. Initial repository state

- Branch `main` at `352551a` (iteration 105). `git status` clean, no uncommitted work to continue.
- Cargo named `0.1.0-105`; this iteration moved the manifest to iteration 106.
- The toolchain is pinned in `rust-toolchain.toml` (`channel = "1.99"`) and every gate was run
  through `just`, which resolves cargo/rustc with `scripts/cargo_toolchain.sh` (see §7).

## 3. Code map

| File / module | Responsibility | What changed | What was verified |
|---|---|---|---|
| `crates/app/src/ui/window/git.rs` | the Git sidebar: rows, hover, tooltip | `GitHoverTarget` (section header, or section + path), `next_git_hover` (pure), `GitChangeRow::hover_target`, `git_hovered` replaces the index, the list closure compares identities, a vanished row drops its hover; `GitSection` became `pub(super)` for the identity carried to the window | 3 unit tests |
| `crates/app/src/ui/window/mod.rs` | the window state | `git_hovered: Option<GitHoverTarget>` replaces `git_hovered_row: Option<usize>`; `begin_editor_click_selection` takes the projection and resolves a cell for the third click | `cargo test` (809 app tests) |
| `crates/app/src/ui/window/shell_policy.rs` | the shell policy reset | clears `git_hovered` with the rest of the panel state | compiles, clippy |
| `crates/app/src/git/command.rs` | Git commands | `rename_partner` + `head_blob` — the bytes-against-`HEAD` pairing the rescue already used; `set_staged` and `set_all_staged` stage both halves of a move; `renamed_from` still handled first | 4 integration tests against real repositories |
| `crates/core/src/display_map/builder.rs` | the projection | the caret is passed into the table row projection; only the cell that owns it reveals (`RevealMode::active`); `collapse_escaped_pipes` keeps `\|` one construct in a revealed cell | 2 unit tests |
| `crates/app/src/ui/window/table_keys.rs` | the table key model (pure) | `table_cell_range_at` — the cell a gesture on the source byte covers | 2 unit tests (21 in the module) |
| `docs/adr/0230…`, `0231…`, `0232…` | **new** — the three decisions | | |
| `docs/adr/README.md`, `CHANGELOG.md`, `Cargo.toml` | the index, the changelog and the iteration number | iteration 106 | `just version-check` |

## 4. Hypotheses and checks

| # | Hypothesis | Check | Outcome |
|---|---|---|---|
| H1 | The `+` jumps because the hover is stored as a **list index** and the list is rebuilt on every status refresh and every stage/unstage | read `set_git_row_hovered` + `git_change_rows`: the index is into a list whose sections reorder when a file is staged | **confirmed**. The remembered index keeps pointing at a *position*; the file that moves (Changes → Staged) leaves the controls on whatever now sits at that index. Nothing re-fires `on_hover` because the pointer did not move |
| H2 | A manual section stage drops the rename's other half | read `set_all_staged`: it passed the destination alone to `git add -A`; `set_staged` expanded `renamed_from`, the bulk one did not | **confirmed and extended**: a filesystem move is not even `renamed_from` — `git status` reports it as `D old` + `?? new`, so *both* controls were staging one half. Reproduced in a test before the fix |
| H2b | The auto-commit already records a filesystem move as a rename (the developers' claim) | `the_auto_commit_records_an_external_move_as_a_rename` on a real repository | **confirmed**: `commit_all`'s single `git add -A` stages both halves and the commit is `R100` with `--follow` reaching the baseline |
| H3 | A table cell never reveals because the table projection is always collapsed | `project_table_cell` called `project_inline(..., RevealMode::inactive())`, and `project_table_row` was not given the caret | **confirmed** |
| H4 | The third click selects the line *because* `select_line_at` is what a third click means | `begin_editor_click_selection`, `click_count >= 3` → `select_line_at`; a pipe-table row is one source line | **confirmed** |
| H5 | Revealing a cell is safe for iteration 105's atomic delete | check what `RevealMode::active` does to `\|` and `<br>` | **a real trap**: active reveal shows the escape's backslash as text, which removes the hidden-backslash-then-pipe shape `table_atomic_span` reads — a `Backspace` would then split `\|` into a bare pipe and end the row. `collapse_escaped_pipes` restores the collapsed shape; `<br>` was never at risk because `table_cell_marker` still replaces it |

## 5. Work plan

1. Item 1: identity-keyed hover, pure transition + tests. **Done.**
2. Item 2: pairing both halves of a move at every stage control, with the auto-commit path measured
   rather than assumed. **Done.**
3. Item 3: thread the caret into the table projection, reveal the owning cell, keep the collapsed
   constructs collapsed. **Done.**
4. Item 4: `table_cell_range_at`, wire the third click. **Done.**
5. Close the iteration: ADRs, changelog, version, gates, report. **Done.**

## 6. Decisions, risks, must-not-break

- **The hover is an identity, never a position.** A path cannot move when the list rebuilds; an index
  always can (ADR-0230).
- **A leave only clears the row it belongs to, and an enter always wins.** Hover events arrive in no
  guaranteed order across a row boundary.
- **A row that leaves the list drops its hover.** The pointer never leaves it — it is gone — so
  nothing else would ever clear it.
- **A rename is staged as a pair, by bytes equal to `HEAD`.** Same rule the trash rescue already uses;
  size before content, so a new file is never mistaken for a move (ADR-0231).
- **The `\|` and `<br>` replacement runs keep collapsing even in a revealed cell.** They are one glyph
  standing for several source bytes, and iteration 105's atomic delete reads them as such. Revealing
  them would silently remove the atomic rule (ADR-0232).
- **Column metrics read the cell's drawn text**, so a revealed cell widens its column for that
  revision instead of clipping. Noted so the reflow is not mistaken for a bug.
- **A bulk stage must stay one Git invocation** (iteration 73's rule); the rename halves are expanded
  into the same `git add`.
- **Do not weaken `set_staged`.** The per-row path keeps its `renamed_from` rule; the bulk path and
  the filesystem-move case are brought up to it, not the other way round.

## 7. Verification log

Every gate was run through `just`, whose recipes resolve cargo and rustc with
`scripts/cargo_toolchain.sh` (`rustup which cargo --toolchain 1.99`), so the build uses the pinned
toolchain rather than whichever `cargo` PATH resolves first.

| # | Command | Result |
|---|---|---|
| 1 | `just fmt-check` | passed (clean) |
| 2 | `just clippy` (`-D warnings`, workspace, all targets, all features) | passed — after one real finding: `GitHoverTarget` exposed `GitSection` at a wider visibility, fixed by making the enum `pub(super)` |
| 3 | `just test` (`cargo test --workspace --locked`) | passed — 30 test binaries, `TEST_EXIT=0`, 0 failures; 809 app tests, 254 core tests, every integration suite |
| 4 | `just audit-source` | passed (all guards, audit exit 0) |
| 5 | `scripts/i18n_catalog.py --check --coverage` | passed — every catalog covers all 772 ids (no new interface strings this iteration) |
| 6 | `just version-check` / `just version` | passed — `ok: 0.1.0-106 (release 0.1.0, iteration 106)` |
| 7 | Focused runs done first, per item | `cell_reveal_tests` 2 passed; `hover_tests` 3 passed; `table_keys` 21 passed; `rename_staging_tests` 1 passed; `rename_autocommit_tests` 2 passed |

The one failing state during the iteration was mine and is kept here rather than hidden:
`prose_and_the_delimiter_row_have_no_cell_to_select` asserted a `40..40` range where the cell is
`40..41`, and the first version of the rename test asserted `renamed_from` before staging, which Git
does not report. Both expectations were corrected against the real behaviour — the code was not
weakened to make them pass.

## 8. What the reader should check by hand

The GUI itself was not driven in this session (no live window, no pointer), so `AGENTS`-level
confirmation rests on the unit and integration tests plus these steps:

1. **Hover:** open a vault with several changed files, hover the Changes header and its rows while a
   status refresh happens (2 s). The `+`/`−`/revert controls must stay on the row under the pointer and
   never appear on another file. Stage one file with `+`: the row moves to Staged and no other row
   shows controls.
2. **Rename:** move `a.md` into a folder in Finder, open the Git panel (two rows: the deletion and the
   new file), press `+` on the new file, press Commit, then `git log --follow -- <new path>` in a
   terminal. It must reach the commit before the move, and `git status` must be clean.
3. **Cell reveal:** click inside `**bold**` in a table cell; the four asterisks must appear, the
   neighbouring cells must keep their collapsed text, and `Backspace` next to `<br>` must still take
   the whole tag.
4. **Third click:** triple-click a cell; only that cell's text is selected (no pipes, no neighbouring
   cells). Triple-click prose: the line is selected as before.

## 9. Open questions

- **Should the section header's bulk control also offer "stage all" across both sections?** It stages
  one section at a time today, which is VS Code's shape; not asked for.
- **Should the panel paint a rename as `old → new`?** `GitChange::renamed_from` is available and the
  row currently shows only the destination. Cosmetic, and not what the reader reported.
