# InkVault iteration 106 report: hover has an owner, a staged rename keeps its history, and a table cell reveals and selects its own text

**Project:** InkVault · **Date:** 2026-10-31 · **Working document:** `docs/working/inkvault-iteration-106-worklog.md`

## Status

**SUCCESS**

All four items are implemented, tested and documented, and every gate that can run on this host is
green: `just fmt-check`, `just clippy` (`-D warnings`, workspace, all targets, all features), `just test`
(30 test binaries, exit 0, 0 failures — 809 app tests and 254 core tests among them), `just audit-source`,
the i18n catalog check (772 ids, every catalog complete) and `just version-check` (`0.1.0-106`).

Every gate was run through `just`, because the recipes resolve cargo and rustc through
`scripts/cargo_toolchain.sh` (`rustup which cargo --toolchain 1.99`): a host with Homebrew's rust on
`PATH` builds the gates with the pinned compiler rather than with whichever `cargo` happens to be first.

`cargo deny` was not run — it is absent from this host, as iterations 100–105 also reported.

The one limitation is that the **GUI was not driven live** in this session: there was no window and no
pointer, so the hover and the third click are verified by unit/integration tests and by the manual
steps in "Commands and manual verification" rather than by observation. Nothing in this report claims
a pixel-level check.

## What was done

1. **The Git sidebar's hover is a row identity, not a list position — done (item 1).** The
   `+`/`−`/revert controls are hover-only, and the state behind them was an index into the rendered
   list. That list is a pure function of `git.changes` and the filter, and `git.changes` is replaced
   on every 2 s status refresh and after every stage/unstage/revert/commit. Staging one file moves it
   from Changes to Staged and shifts every row below it, so the remembered index named a **different
   row** — the controls appeared on a file the pointer was not over, or on none, and nothing re-fires
   `on_hover` because the pointer never moved. `GitHoverTarget` is now `Section(GitSection)` or
   `File { section, path }`; `GitChangeRow::hover_target` derives it, `next_git_hover` is the whole
   transition (an enter claims, a leave clears only its own row), and a row whose change has left the
   list drops its hover instead of keeping a `+` that outlives the file (ADR-0230).
2. **A rename or move is staged as a pair — done (item 2).** Two defects, one root.
   `set_all_staged` (the section header's `+`) passed the destination alone to `git add -A`; and a
   filesystem move is not even reported as `renamed_from` — `git status` pairs an index entry with a
   working-tree entry, so a move made in Finder arrives as **two** rows (`D old` + `?? new`), and
   staging one half is what split the history: the commit recorded an addition, the deletion stayed
   in the working tree, and `git log --follow` stopped at the move. `rename_partner` answers the
   other half by the rule the trash rescue already used to recognise an external move — bytes equal
   to `HEAD`, size compared first — and both `set_staged` and `set_all_staged` stage it in the same
   `git add` they already run. The auto-commit path was **measured rather than assumed**: a test
   proves `commit_all` already recorded `R100` with one `git add -A`, which is the developers' claim
   now pinned instead of trusted (ADR-0231).
3. **A table cell reveals its own emphasis markers — done (item 3).** Every cell was projected with
   `RevealMode::inactive`, and `project_table_row` was not given the caret at all, so `**bold**` in a
   cell could not be reached the way `**bold**` in a paragraph can. The caret is now passed into the
   row projection, the cell that owns it is resolved by the same rule the table's keys use (the last
   cell that starts at or before the caret), and only that cell is projected with
   `RevealMode::active`. Its neighbours stay collapsed, so a table keeps one shape while the reader
   types in one cell (ADR-0232).
4. **A revealed cell keeps its collapsed constructs — done (item 3, the trap).** Revealing a cell also
   revealed the backslash of `\|`, which removes the hidden-backslash-then-pipe shape iteration 105's
   atomic delete reads: one `Backspace` would have split `\|` into a bare pipe and ended the row.
   `collapse_escaped_pipes` restores the collapsed shape, and `<br>` was never at risk because
   `table_cell_marker` still replaces it. The atomic rule and the reveal therefore coexist.
5. **A third click in a table cell selects the cell — done (item 4).** A pipe-table row *is* one
   source line, so the third click's `select_line_at` selected every cell of the row, pipes included.
   `table_keys::table_cell_range_at` answers the cell a gesture on that source byte covers, and
   `begin_editor_click_selection` selects it; prose, the delimiter row and a padded cell that holds no
   text keep the line gesture. The projection on screen answers — there is no second pipe splitter.

## Changed and new files

| File | Change |
|---|---|
| `crates/app/src/ui/window/git.rs` | **`GitHoverTarget`**, **`next_git_hover`**, **`GitChangeRow::hover_target`**; `set_git_row_hovered` takes an identity; the list closure compares identities; a vanished row drops its hover; `GitSection` is `pub(super)`; 3 new tests (`hover_tests`) |
| `crates/app/src/ui/window/mod.rs` | `git_hovered_row: Option<usize>` → `git_hovered: Option<GitHoverTarget>`; `begin_editor_click_selection` takes the projection and resolves a table cell for the third click |
| `crates/app/src/ui/window/shell_policy.rs` | the shell reset clears `git_hovered` |
| `crates/app/src/git/command.rs` | **`rename_partner`**, **`head_blob`**; `set_staged` and `set_all_staged` stage both halves of a move (and still expand a `renamed_from` pair first); 4 new integration tests (`rename_staging_tests`, `rename_autocommit_tests`) |
| `crates/core/src/display_map/builder.rs` | **`project_table_row(.., caret)`**, `project_table_cell(.., reveal)`, **`collapse_escaped_pipes`**; 2 new tests (`cell_reveal_tests`) |
| `crates/app/src/ui/window/table_keys.rs` | **`table_cell_range_at`**; 2 new tests |
| `docs/adr/0230-…`, `0231-…`, `0232-…` | **new** — the three decisions |
| `docs/adr/README.md` | the three entries |
| `CHANGELOG.md` | the iteration 106 section |
| `Cargo.toml` | iteration 105 → 106 (the version string is derived, `0.1.0-106`) |
| `docs/working/inkvault-iteration-106-worklog.md` | **new** — the iteration's memory |
| `docs/iteration_reports/inkvault-iteration-106-report.md` | **new** — this report |

## Key decisions

- **A hover names the row it is on, not the position the row occupied** — a path cannot move when the
  list rebuilds; an index always can (ADR-0230).
- **A rename is staged as a pair, by bytes equal to `HEAD`** — the same rule the trash rescue already
  used to recognise an external move, now applied where the reader actually stages (ADR-0231).
- **The auto-commit's behaviour is a test, not a claim** — the developers said the timer detects a
  move; the test now proves it, so a future change cannot quietly remove it.
- **A table cell is the unit of the caret's reveal and of the third click** — and a collapsed construct
  stays collapsed inside a revealed cell, or the reveal would silently undo the atomic delete
  (ADR-0232).

## Checks

| Gate | Command | Result |
|---|---|---|
| Formatting | `just fmt-check` | **passed** (clean) |
| Lints | `just clippy` | **passed** — one real finding fixed (`GitSection` had to be `pub(super)` because the identity carries it to the window); no suppressions added |
| Tests | `just test` | **passed** — 30 test binaries, exit 0, 0 failures (809 app tests, 254 core tests, every integration suite) |
| Source audit | `just audit-source` | **passed** (exit 0; all guards, no failures) |
| i18n | `scripts/i18n_catalog.py --check --coverage` | **passed** — 772 ids, every catalog complete; no new interface strings |
| Version | `just version-check` | **passed** — `ok: 0.1.0-106 (release 0.1.0, iteration 106)` |
| Focused per item | `cargo … test -p … <filter>` via the pinned toolchain | `cell_reveal_tests` 2, `hover_tests` 3, `table_keys` 21, `rename_staging_tests` 1, `rename_autocommit_tests` 2 — all passed |
| `cargo deny` | — | **not run**: absent from this host |

Old errors: none found. The only failures during the iteration were two wrong expectations in tests
written in this iteration (a `40..40` range that is `40..41`, and `renamed_from` before staging, which
Git does not report); both expectations were corrected against real behaviour, not the code weakened.
No pre-existing gate failed at any point.

## Commands and manual verification

Build, run and all gates (the pinned toolchain is resolved by the recipes):

```bash
just dev            # run the application
just check-compile  # cargo check --workspace --all-targets
just clippy         # -D warnings, all targets, all features
just test           # the whole workspace
just audit-source
just fmt-check
```

Manual steps for the behaviour a test cannot see (also in the worklog §8):

1. **Hover (item 1).** Open a vault with several changed files and the Git panel. Hover the Changes
   header and its rows while the 2 s status refresh runs: the `+`/`−`/revert controls must stay on the
   row under the pointer and must never appear on another file. Press `+` on one file: its row moves to
   Staged and no other row shows controls.
2. **Rename (item 2).** Move `a.md` into a folder in Finder. The panel shows the deletion and the new
   file. Press `+` on the new file (or on the header), press Commit, then in a terminal
   `git log --follow --oneline -- <new path>`: the history must reach the commit before the move, and
   `git status` must be clean.
3. **Cell reveal (item 3).** Click inside `**bold**` in a table cell: the four asterisks appear, the
   neighbouring cells keep their collapsed text, and `Backspace` next to a `<br>` still removes the
   whole tag in one press.
4. **Third click (item 4).** Triple-click a table cell: only that cell's text is selected — no pipes,
   no neighbouring cells. Triple-click prose: the line is selected as before.

## Not done and limitations

1. **No live GUI verification.** The hover and the pointer gesture were verified by tests and by the
   geometry they share with the keyboard path; the manual steps above are the confirmation that
   remains. No screenshots were taken.
2. **A revealed cell reflows its column.** Column widths are measured from the cell's drawn text, so a
   cell that shows its markers is four characters wider and the column follows for that revision. This
   is deliberate (the alternative is clipped text) and is named here so it is not read as a defect.
3. **The Git panel still shows a rename as its destination only.** `renamed_from` is available; the
   `old → new` label is cosmetic and was not part of the report.
4. **`cargo deny` not run** — absent from this host.

## Notes for the next iteration

1. **The Git panel could paint a rename as `old → new`**, and the section header could offer a
   two-section "stage all"; both are cosmetic and were not asked for.
2. **A copy is not a move, and the panel does not say so.** Staging a file whose bytes match a deletion
   *while the old path still exists* is a copy, and `rename_partner` correctly refuses it. If the reader
   ever asks for "stage both halves of a copy", that is a different rule with a different name.
3. **The hover model has no delay.** It appears and disappears immediately; if the reader reports it
   feeling jumpy on fast pointer movement, a small leave delay is the usual answer, and the pure
   `next_git_hover` is where it would live.
