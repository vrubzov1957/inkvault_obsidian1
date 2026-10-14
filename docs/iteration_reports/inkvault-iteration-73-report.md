# InkVault — Iteration 73 report

**Status:** DONE for the nine brief items and five reader-feedback rounds. **The source audit is left
red on the reader's explicit instruction** ("забей пока на аудит") — see §6 for exactly what is red
and why. `cargo test --workspace --locked` **866 passed / 0 failed** across 26 suites (exit 0),
`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` exit 0,
`cargo fmt --all --check` exit 0, `cargo deny` not installed → `not-run`.

**Task:** nine reader items — autocorrect (Simplenote-grade), `option+enter`, two-line list flicker,
inactive tab colour, git hover details, the delayed wrap correction, accent bullet markers, tab
drag-reorder, and the Git sidebar rework — followed by five rounds of reader testing, addressed in
§2–§4 and §8.

**Baseline:** iteration 72 (the spelling engine, ADR-0089).

**Design record:** ADR-0090 — autocorrect is the system checker's plan; a plan lands on the boundary
as its own undo entry; the mark is the word and only the word. ADR-0091 — the boundary apply can see
its word, Tab and Enter reach the pipeline, capitalization is a local rule. ADR-0092 — a pass that
answers after the boundary lands its own correction. ADR-0093 — the reader's no is one mechanism:
an undo that takes a correction back out vetoes its words, and Escape dismisses the word under the
caret.

---

## 1. The nine brief items

| # | Item | State | Where |
|---|---|---|---|
| 1 | Autocorrect: multi-word look-back, auto-replace on the boundary, temporary underline, own undo entry, sentence-initial capital, live one-line popup below the word with `×` | **done, redesigned mid-iteration** (§3) | `ui/window/spelling.rs`, `ui/spelling_popup.rs`, `spelling/popup_state.rs`, `models/spelling_state.rs`, core `spelling/case.rs` |
| 2 | `option+enter` never inserts a line break; approval step → auto-apply + undo-if-requested | **done** | `mod.rs` (key), `SpellingAccept` → `apply_active_plan` |
| 3 | Flat file list two-line preview does not flicker on every edit/save | **done** | the preview is read off the UI thread and cached; the `.filter(\|entry\| entry.modified == node.modified)` re-render trigger was dropped |
| 4 | Inactive tab background paler / less saturated | **done** | `inkvault-classic.json` `tab.inactive_background`: dark `#282C34→#2E3134`, light `#ECEFF2→#F1F3F4`; `TAB_LABEL_TINT_ALPHA 0.20→0.14` |
| 5 | Git row hover shows file details (lines, characters, KB) | **done** | `begin_git_change_tooltip` — counts read off the UI thread, generation-guarded |
| 6 | The delayed two-stage width/wrap correction after editor width changes | **removed** | the second-pass correction is gone; wrap geometry is computed once per width |
| 7 | Bullet markers in the theme accent (typing and preview) | **done** | `TextStyleId::ListMarker → ACCENT` in the editor; the same token in the preview path |
| 8 | Tab drag-reorder with a thin insertion line drawn only at the gap; Move Left/Right removed; context menu reordered (colour labels → Reveal → Lock/Unlock with tick → Close/Close Right/Close Others) | **done** | `TabDragState { dragging, hover }`, `tab_insertion_before`, menu rows |
| 9 | Git sidebar rework: filter box, no counts, one full-width inverted Commit, own scrollbar, bold coloured M/U, per-file `+`/`−` and revert on hover, active-row highlight + follow | **done** | `ui/window/git.rs`, `git_change_rows`, `GIT_CHANGE_ROW_HEIGHT` |

## 2. Reader round 1 (six bugs)

| Report | Diagnosis | Fix |
|---|---|---|
| Tab drag highlighted every gap, not the insertion gap | the hover that drove `tab_insertion_before` could be cleared by any leave | `TabDragState.hover` keyed by tab id (§4, D-q) |
| Commit button had no visible text | the label was never a child of the box | `.child("Commit")`, inverted ground/text |
| Git `+`/revert controls always visible | the controls were painted unconditionally | hover-only via `.when(hovered, …)` on rows and section headers |
| History popup showed no snapshot details | never drawn | footer shows `date · lines · characters · KB` from `preview.source` (§3, round 2 wording) |
| Space replacement worse than Simplenote; tooltip stayed after the space; `cmd+z` removed the space | three separate causes; the deepest is ADR-0089 decision D6 (§3) | ADR-0090 (§3) |
| All previously open tabs disappeared after the update | **investigated, not reproduced in code** (§7) | open, needs the reader's `session.json` |

## 3. Reader round 2 and the autocorrect redesign (ADR-0090)

The reader tested the first build against Simplenote with «Или чьл делаь совеьуебе» and reported:
the replacement is worse than Simplenote's; the plan tooltip appears only *after* the space, when it
is not wanted; `Enter` and `Tab` do not apply; the tooltip is not centred on the word; the temporary
underline covers the line from its start in the accent colour; the git hover flickers.

**The root cause of the first is a design fact, not a bug.** Measured directly against the bundled
engine: for «Или чьл делаь » and every prefix of the reader's sentence, `propose` returns *nothing* at
750‰, 600‰ and even 400‰ — because decision D6 makes the maximum score without vault evidence
`WEIGHT_UNIQUE + WEIGHT_EDIT = 700 < 750`, and `Ambiguity::from_candidate_count` refuses anything with
three or more edit-distance-1 candidates outright («делаь» has six). Simplenote has no autocorrect
code at all: it delegates to `NSTextView`'s system autocorrection.

**The fix keeps D6 and stops depending on the engine.** The application already runs a whole-document
pass with `NSSpellChecker` (macOS) / the WinRT checker (Windows) per revision — and since iteration 50
that pass carries the platform's **ranked corrections** for every flagged word. The plan popup now
shows that answer live while the reader types the flagged word; on the boundary (`space`, `Enter`,
`Tab`) it lands as **one guarded transaction that preserves the caret**, so the reader's space stays
theirs and `cmd+z` removes the replacement and nothing else. `⌥↩` applies the plan now; `Escape`/`×`
suppresses the word for the session (and takes back out whatever was already applied). The engine's
proposal remains the fallback (wave off, no system pass, case-only fixes). Where the system pass has
spoken — including "no corrections" — it is authoritative, so there is never a second popup arguing
with the first.

The remaining round-2 items: the popup is **centred on the word** (the anchor is the word's own
rectangle, resolved through `source_byte_to_visible` — the mirror of the core's
`visible_byte_to_source` — and `EditorTextLayout::range_row_rects`, the same wrap-aware geometry the
find bar's outlines use); the temporary mark is **the changed word only** (`AppliedCorrection.marks`,
the post-edit ranges of the changed tokens) in the **theme's link blue** (`Link`, not `ACCENT`); and
the git hover flicker is the leave/enter race fixed by D-q.

## 4. Decisions recorded

- **D-n.** No brand word list in Rust source (reader instruction; brands are the platform checker's or
  a data file's job). Only the sentence-initial capital rule — a general rule — is in code
  (`spelling/case.rs`).
- **D-o.** The per-file Commit chain was removed rather than left dead; the rename-atomic rule was
  folded into `commit_file`.
- **D-p.** The plan is the system checker's answer (ADR-0090). D6 stands untouched — for the engine.
- **D-q.** A hover *leave* clears only the row/tab it belongs to: leave/enter order across a row
  boundary is not guaranteed, and an unconditional clear races the next row's enter. Encoded in
  `set_git_row_hovered` and `set_tab_drag_hover`.

## 5. Files changed

Spelling (the round-2 core): `crates/app/src/ui/window/spelling.rs` (system plan derivation, boundary
apply, word anchor, plan rendering), `crates/app/src/ui/spelling_popup.rs` (centred placement), 
`crates/app/src/spelling/popup_state.rs` (`typing_context`, `Dismissal`), 
`crates/app/src/models/spelling_state.rs` (`SystemPlan`, `accept_system`, `marks`), 
`crates/app/src/ui/editor_block.rs` (link-blue underline), `crates/app/src/ui/window/spellcheck.rs`
(read-only lock in `replace_spelling`; the pass runs when either the wave or autocorrect is on).

Round 1: `ui/window/git.rs` (sidebar rework, hover details, hover race), `ui/window/mod.rs` (tab drag
hover/insertion, menu reorder, `option+enter`), `theme/model.rs`, `assets.rs`, `icons.rs` + 
`assets/icons/revert.svg`, `inkvault-classic.json`.

Removed with their chains: the caret-anchored `Alt+Enter` suggestion popup and the platform
`spell_suggestions` round-trip (`spellcheck.rs`, `platform/macos.rs`, `platform/windows.rs`),
`commit_git_all`, the delayed two-stage wrap correction.

Docs: **ADR-0090** (new) + `docs/adr/README.md`; worklog `docs/working/inkvault-iteration-73-worklog.md`
(two rounds, decisions D-n…D-q, verification journal); this report.

## 6. Verification

| Gate | Result |
|---|---|
| `cargo test --workspace --locked` | **exit 0 — 845 passed / 0 failed, 26 suites**, incl. the new `the_system_plan_lands_as_one_undo_entry_and_leaves_the_readers_space`, `a_system_plan_whose_word_moved_is_refused`, `undoing_a_correction_leaves_the_space_the_reader_typed`, the popup centring tests, and the G1–G4 calibration gates |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **exit 0** |
| `cargo fmt --all --check` | **exit 0** |
| `scripts/source-audit.sh` | **red, left red on the reader's instruction** (§7) |
| `cargo deny` | **not-run** — not installed |

## 7. Open items, stated plainly

1. **The source audit is red.** Three causes, all understood: (a) a shell bug of this iteration's own
   guard edits — `assert: command not found` at `source-audit.sh:2794` (the `PY50E` heredoc block);
   (b) guard drift from the first round's reader-approved changes (removed `Move` rows, removed
   `commit_git_all`, renamed guards) which was partially repaired before the reader paused the work;
   (c) this round's changes have not been reflected in guards yet. The audit baseline at HEAD
   `9b76c93` measures `PASS=863 FAIL=0`, so every failure is this iteration's, and the Python shim
   (`scripts/window_source.py`) is wired and working. **The audit is the declared next task.**
2. **The disappearing tabs** could not be reproduced in code. The persistence path
   (`VaultModel::new → restore_tabs → session.json`) is untouched by this iteration; its failure mode
   (`load_vault_session` returning defaults when the schema is newer or the JSON is corrupt) is
   fail-safe rather than destructive, and no code path deletes or truncates the file. A definitive
   answer needs the reader's `session.json` from before the update; nothing in the diff can have
   removed saved data.
3. **Engine calibration for the fallback plan** (D6, the ambiguity refusal) is unchanged and remains
   the evaluation harness's business, not a reader-facing knob.

## 8. Reader rounds 3–5: the boundary apply finished, and the reader's no is one mechanism

Three further rounds of reader testing against Simplenote, recorded in ADR-0091, ADR-0092 and
ADR-0093; the worklog carries the details. In brief:

**Round 3 (ADR-0091) — no autocorrection at all on space/tab/enter, and no sentence-start
capitalization.** Three causes, all fixed: the rebase dropped a flagged range when the boundary
insertion landed exactly at its end (`old_start > end` → `>=` — the boundary moment itself);
Enter/Tab never reached the spelling pipeline (`after_spelling_edit` added to the editor-command
path, Tab's four-space indent unit accepted as a boundary with a slack window); and the platform
checker offers no capitalization, so a local pure rule (`capitalization_plan`) now competes for the
boundary keystroke in order: system plan → capitalization → engine. The same round fixed the popup
anchor on wrapped Rich rows (`range_row_rects` Rich arm adds the row-start x term, proven against
gpui's `paint_line`).

**Round 4 (ADR-0092) — at fast typing speed the correction never lands.** The space wins the race
against the checker. Simplenote's stealable property is not a queue but "the correction always
lands": when a pass result arrives and the caret still sits just behind the flagged word
(separators-only tail, at least one separator **typed**), the plan lands immediately through the
same guarded accept. A result one-or-more revisions behind is usable for exactly that; stale ranges
are never stored; the wave-off + popup-on configuration accepts results for the first time.

**Round 5 (ADR-0093) — `cmd+z` re-applied forever, and Escape only worked over what was on
screen.** One mechanism, AppKit's own semantics (confirmed in `simplenote-macos`: a reverted
substitution is a rejected one; Escape rejects): *taking a correction back out vetoes its words*.
The undo path (`edit_history`) now reads the applied record's own guard — the text no longer
spelling the correction means the reader vetoed it, and its words join the session suppression; an
edit reaching into the corrected word by hand is the same veto. And Escape over **nothing** —
a short or custom word the pass has not flagged — dismisses the word under the caret: the run the
caret is at is suppressed now, a start-offset record guards it while it grows, and its completed
form takes the suppression when its boundary lands. Ten new `popup_state` unit tests pin the
shapes.
