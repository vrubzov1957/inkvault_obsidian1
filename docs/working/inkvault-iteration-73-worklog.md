# InkVault — iteration 73 worklog

**Date:** 2026-10-14
**Status:** in progress
**Baseline:** iteration 72 (`f8fd4f6`). The spelling/autocorrect subsystem exists (ADR-0089);
`ui/window.rs` is the `ui/window/` module directory (31 files, `mod.rs` ~23 300 lines).

**Task source:** the user's nine-item brief for iteration 73. Item 1 continues the iteration-72
autocorrect work; items 2–9 are UI/UX corrections and features.

**Reference material (read, not modified):** `/Users/user/Dev/simplenote-macos` — read to learn *why*
Simplenote's correction feels strong. Finding: Simplenote ships **no** autocorrect code of its own
(no `NSSpellChecker`/`correction`/`autocorrect` symbol anywhere in the tree). It relies on AppKit's
`NSTextView` **system** autocorrection, i.e. the macOS `NSSpellChecker` engine, which corrects on the
space with a temporary blue underline and `Cmd+Z` undo. The principle to port is therefore *the
platform dictionary as the authority*, not a private algorithm — and InkVault already has that
authority behind the JXA `NSSpellChecker` bridge in `platform/macos.rs` (used today for the highlight
pass). The bundled `spellbook` engine stays the cross-platform fallback. **The brief's
`simplenote → Simplenote` example is an illustration of that behaviour, not a request to bake a brand
list into Rust source** (see §4, D-n).

---

## 1. Task, split into numbered items with a verifiable done-criterion

| # | Item | Done-criterion | State |
|---|---|---|---|
| 1 | Strengthen autocorrect: multi-word look-back, capitalisation from a new sentence, brand-name capitalisation, compact one-line popup **below** the word showing only the replacement, live update, `×` cancels | engine tests for the rules; auto-apply on space; popup below the word; `×` dismisses | **partly** — sentence-initial capital done; popup/auto-apply pending; brand list deliberately **not** hardcoded (D-n); 3-word look-back already existed (§5) |
| 2 | `option+enter` must not insert a line break; move from an approval step to auto-apply + undo | the `alt+enter` branch consumes the keystroke unconditionally | **done** (keystroke); auto-apply is item 1 |
| 3 | Flat file list two-line preview must not flicker on every edit / on save | the row no longer blanks when the file's mtime stamp changes | **done** |
| 4 | Inactive tab background paler and less saturated | `TabInactiveBackground` default moves; inactive label tint alpha drops | **done** |
| 5 | Hover on a git item shows file details (lines, characters, KB) | a hover tooltip appears over a git row | **done** |
| 6 | No delayed second width correction after the editor width changes | the minimap reservation is a pure function of the document, not of the async snapshot | **done** |
| 7 | Bullet markers (`*`/`-` at line start, and the preview circle) use the theme accent | a `TextStyleId::ListMarker` resolves to `ACCENT` in both the raw and the collapsed path | **done** |
| 8 | Tab drag-reorder with an insertion line; drop Move Left/Right; reorder the context menu; tick to the right of Lock | drag over the strip paints a vertical line and reorders on release; menu order changed; the lock tick trails the label | **done** |
| 9 | Git sidebar rework (search filter, single inverted Commit, scrollbar, status colours, per-file `+`, Staged/Changes separators with `+`/`−`, revert, active highlight + follow) | each sub-item present and wired | **done** |

## 2. Code map (what changed)

| Area | Path | Change |
|---|---|---|
| Autocorrect engine | `crates/core/src/spelling/case.rs` (**new**), `proposal.rs`, `policy.rs`, `mod.rs` | sentence-initial capital rule, `CASE_FIX_SCORE_PERMILLE` |
| option+enter | `crates/app/src/ui/window/mod.rs` (the `alt+enter` branch) | consume unconditionally |
| Flat preview | `crates/app/src/ui/window/mod.rs` (the two-line row read) | drop the mtime filter |
| Tab colour | `crates/app/src/theme/model.rs`, `ui/window/mod.rs` (tint constants) | `TabInactiveBackground`, inactive tint alpha 0.20 → 0.14 |
| Git hover | `crates/app/src/ui/window/{git,overlays}.rs`, `ui/window/mod.rs` (field) | late-attachable tooltip details |
| Editor width | `crates/app/src/ui/window/mod.rs` (`minimap_should_reserve`) | deterministic line count |
| Bullets | `crates/core/src/display_map/{model,builder,mod}.rs`, `crates/app/src/ui/editor_block.rs`, `minimap/worker.rs` | `ListMarker` + `LIST_BULLET_LABEL` |
| Tabs | `crates/app/src/ui/window/{mod,overlays}.rs` | drag reorder, menu |
| Git sidebar | `crates/app/src/ui/window/git.rs`, `git/{worker,command}.rs`, `ui/filter_field.rs`, `ui/icons.rs`, `assets.rs`, `assets/icons/revert.svg` (**new**) | full rework + revert + bulk staging + a new filter target and icon |

## 3. Plan and progress

| Step | State |
|---|---|
| Recon | done |
| Worklog | done |
| Items 2–9 | **done** |
| Item 1 — sentence-initial capital | **done** |
| Item 1 — popup redesign + auto-apply on space | in progress |
| Gates + report | pending |

## 4. Decisions

- **D-n. No brand word list in Rust source.** The brief's `simplenote → Simplenote` example is a
  description of how the reference app behaves, and the reader's clarification is explicit: nothing of
  that kind is to be baked into the Rust code outside tests. A brand table in the binary is data the
  reader cannot correct, which is the same reason the user dictionary is a file. Brand/proper-noun
  capitalisation is therefore **deferred** to a data source: the platform spell checker (which already
  knows proper nouns) or a user-editable list next to `spelling-user-dictionary.json`. The
  sentence-initial capital rule is a *general* rule, not a word list, and stays.
- **D-o. The per-file Commit was removed with its whole chain.** The reader asked for `+`/`−` only on
  a row, which left `commit_git_change`/`GitRequest::CommitChange`/`command::commit_change` with no
  caller. Rather than leave dead code, the chain is gone and `commit_change`'s rename-atomic rule —
  a path-limited commit must name both sides of a detected rename — was folded into `commit_file`,
  which is the per-file commit path that still exists (the "commit active note" command). Its test now
  exercises `commit_file` and still proves the rename stays atomic.

## 5. What already existed (so it is not reported as new)

- **Multi-word look-back.** `WINDOW_MAX_TOKENS = 5` and `extract_window` already walk up to five
  tokens of one script, and `propose` already judges **every** token in that window and emits one
  change per bad token. "Correct up to three words" is therefore not new machinery; what the window
  already does is correct up to five, subject to each token passing the confidence gate.
- **One-undo replacement.** `EditorAdapter::apply_ranged_edits_as_transaction` already lands the whole
  correction as a single undo entry (handbook SP2, ADR-0089).

## 6. Verification journal

(filled in as commands run — see the report)

---

## Second reader round (six bugs + six new asks)

The reader tested the first build against Simplenote and reported eleven concrete failures across two
messages. What each one turned out to be, and what was done:

| # | Report | Diagnosis | Fix |
|---|---|---|---|
| 1 | Tab drag highlights every gap, not the insertion gap | `tab_insertion_before` was driven by a hover that any leave could clear | `TabDragState.hover` keyed by tab id; a leave only clears its own tab |
| 2 | Commit button has no visible text | the label was missing, only the box painted | `.child("Commit")`, inverted ground/text colours |
| 3 | Git `+`/revert controls always visible | (fixed in round 1) | hover-only via `.when(hovered, …)` |
| 4 | Git row controls flicker on hover | hover **leave** events race the next row's **enter**; an unconditional clear wiped the row the pointer had just entered | a leave only clears the row it belongs to, in `set_git_row_hovered` and `set_tab_drag_hover` alike |
| 5 | History popup shows no snapshot details (KB, characters, lines) | the popup never drew them | footer now shows `date · lines · characters · size` from the preview's own `source` when a snapshot is selected |
| 6 | Space replacement worse than Simplenote | **decision D6**: with `F = 0` no score can reach 750‰, and ≥3 candidates are refused — the bundled engine structurally cannot autocorrect the reader's example | the plan now comes from the **system spellcheck pass** (ADR-0090): the platform's ranked corrections, already fetched per revision for the red wave |
| 7 | Plan tooltip shows only after the space | the request fired at boundaries and the answer was applied, so the popup was a post-apply affordance | the plan is derived live from the pass while typing; `typing_context` inverts the old trigger |
| 8 | Apply on `Enter` and `Tab` too | only the space was a trigger | `boundary_inserted` accepts `" "`, `"\n"`, `"\t"` — a pure one-character insertion of one of the three |
| 9 | Popup not centred on the word | the anchor was the whole line's rect | the anchor is the word's own rectangle (source→visible mapping + `range_row_rects`); `place_popup` centres on it |
| 10 | Underline covers the line from the start, in the accent colour | the mark reused the revert's whole-window range; the colour was `ACCENT` | `AppliedCorrection.marks` — the changed tokens only; the colour is the theme's `Link` blue |
| 11 | `cmd+z` removed the space, not the replacement | (round 1) | already proven by `undoing_a_correction_leaves_the_space_the_reader_typed`; `accept_system` keeps the same transaction shape, caret preserved |

## Second-round decisions

- **D-p. The plan is the system checker's answer.** ADR-0089's D6 stands untouched — for the engine.
  Autocorrect stops depending on the engine: the popup's plan and the boundary apply read the pass the
  app already runs, which is the same machinery Simplenote inherits from `NSTextView`. The engine's
  proposal remains the fallback (wave off, no system pass, case-only fixes). Recorded as ADR-0090.
- **D-q. A leave clears only its own hover.** Hover leave/enter order across a row boundary is not
  guaranteed, so any "clear on leave" that does not name its row races the next row's enter and
  flickers. Both the git list and the tab strip now encode that rule.

## Verification (second round)

- `cargo test --workspace --locked` — 26/26 suites green (476 app, 181 core + integration).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — clean.
- `cargo fmt --all --check` — clean.
- `scripts/source-audit.sh` — **left red on the reader's instruction** ("забей пока на аудит"). One
  shell bug of the round's own edits is known (`assert: command not found`, line 2794 of the script);
  the remaining guard drift from this round is *not yet written* — the audit is the next task, not
  this one.
- `cargo deny` — not installed; not run.

---

## Report

`docs/iteration_reports/inkvault-iteration-73-report.md` written. Gate exit codes captured per the
zsh rule: test 0 (845 passed / 26 suites), clippy 0, fmt 0; audit red by instruction; deny not-run.
Open items recorded there: the audit (next task) and the tab-loss question (needs the reader's
pre-update `session.json`).

## Third reader round — the boundary apply was unreachable, and capitalization (ADR-0091)

The reader confirmed the popup was more responsive but reported: it still sat at the left edge;
space/tab/enter applied nothing at all; and sentence-start capitalization never happened.

Four root causes, none of them in the ADR-0090 decision tables (those were correct and tested):

1. **The rebase deleted the plan's word at the boundary.** `rebase_source_ranges_after_edit`
   dropped a flagged range when the insertion landed *exactly at its end* — which is precisely
   where the closing space lands. The apply reads the rebased ranges synchronously on the
   keystroke, so the word was gone at the only moment it was needed. The popup still appeared
   during typing only because a fresh pass re-flags ~180 ms later. Fix: `old_start > end` →
   `old_start >= end` (D1).
2. **Enter/Tab never reached the pipeline.** The editor-command path (`on_key_down`) rebased and
   did its own reveal but never called `after_spelling_edit` — only the platform-input path
   (space, printable keys) did. And Tab inserts the four-space indent unit, not `"\t"`. Fix: the
   command path calls `after_spelling_edit`; `boundary_inserted` accepts the indent unit; the
   plan's caret window widens to `+BOUNDARY_SLACK_BYTES` (4) with an all-separator tail guard so
   it can never reach a different word (D2, D3).
3. **Capitalization is not a misspelling.** No platform pass offers it. New pure rule
   `capitalization_plan` in `models/spelling_state.rs`: the word the boundary closed gets its
   first letter capitalized when it opens a sentence (`. ! ? …` behind closing quotes), a
   paragraph (blank line), or the document; leading decoration («) is capitalized behind; digits,
   list markers, headings, code, single hard-wrapped newlines and already-capitalized words are
   left alone. Returned as a `SystemPlan` and landed through the same `accept_system` machinery
   (one guarded edit, one undo entry, marks). Boundary order: system plan → capitalization →
   engine (D4).
4. **The popup's anchor dropped the row-start term.** `range_row_rects`' Rich arm returned
   `bounds.left()` for every segment; gpui's `paint_line` and `WrappedLineLayout::
   position_for_index` both prove a mid-row segment paints at `bounds.left() + (x0 − x_row_start)`.
   Fixed — which also moves the find outlines on wrapped prose rows onto their matches (D5).

Gates: test --workspace --locked OK (26 suites, 0 failures), clippy -D warnings OK, fmt --check
OK; source audit left red by the reader's instruction, `cargo deny` not-run.

ADR-0091 recorded; appended to `docs/adr/README.md`.

## Fourth reader round — the late answer lands its own correction (ADR-0092)

The reader confirmed the boundary apply works — "почти как надо" — except at fast typing speed:
the space lands while the checker is still thinking, the hint arrives after the boundary, and
nothing is corrected. Reader suggested an async queue/semaphore; asked what Simplenote does.

Simplenote's desktop autocorrect is a static local dictionary applied synchronously — no queue can
give us that for arbitrary misspellings, because the platform answer is inherently async. The
property to take is "the correction always lands": the deferred boundary apply.

- `popup_state::closed_word_range` (pure): the flagged range the caret sits just behind — one
  boundary insertion of slack, separators-only tail, and (for the apply) at least one separator
  **typed**. The caret exactly at the word's end stays the popup's moment, not the apply's.
- `spelling.rs`: `active_system_plan` split into `system_plan_from(ranges, suggestions,
  boundary_closed)` — shared by the on-screen plan, the synchronous boundary apply, and the
  deferred path. A suggestion keeps the reader's case when the word was capitalized since the
  pass ran (`with_initial_capital`, shared with ADR-0091's rule).
- `apply_spellcheck_result(result, cx)`: a result one-or-more revisions behind is no longer
  refused wholesale — the deferred apply is attempted from the result's own data (read-back guard
  protects), and the stale ranges are NOT stored; an equal-revision result is stored and then the
  deferred apply is attempted from the store. Either setting (wave or popup) now accepts results —
  the wave-off + popup-on configuration never could produce a plan before.
- Tests: `closed_word_range` (typed separator vs typing state, mid-word, tail with a letter,
  slack edges), `with_initial_capital` (decoration, existing capital, digits).

Gates: test --workspace --locked OK (26 suites, 0 failures), clippy -D warnings OK, fmt --check
OK; audit left red by the reader's instruction; `cargo deny` not-run.

ADR-0092 recorded; appended to `docs/adr/README.md`.

## Fifth reader round — the reader's no is one mechanism (ADR-0093)

Two complaints, one root. (1) `cmd+z` after a replacement undid it, then the deferred apply
immediately re-applied: the undo runs through `edit_history`, outside the edit pipeline
(`editor.undo()` answers a bool over rope snapshots, not an `EditOutcome`), so `on_edit` never
heard of it and the applied record survived its own undo. (2) Escape only worked over what was on
screen; a short or custom word the pass had not yet flagged could not be claimed by the reader.
Simplenote (`SPTextView` = plain `NSTextView`) confirmed AppKit's semantics: a reverted
substitution is a rejected one; Escape rejects.

- `veto_taken_back_correction(document_id)` in `spelling.rs`: after every successful undo,
  `edit_history` asks the applied record's own guard — does `slice(applied.range)` still spell
  `applied.corrected`? If not, the record goes and its `suppressed_words` join the session
  suppression set. Redo restores the text, so the record stands.
- `popup_state::on_edit`: an edit that reaches into the applied range now **suppresses** its words
  as it drops the record (the reader rewriting the corrected word by hand is the same veto).
  A removal also clears the dismissed-word record.
- `popup_state::word_run_at(source, caret)`: the run the caret is **at** — behind it mid-typing,
  extended past the caret mid-word, the word a separator just closed (without the separator: a
  suppression key that carried it would never match). `Escape` with nothing on screen falls to
  `dismiss_word_under_caret`: current form suppressed at once, `DismissedWord { document_id,
  word_start }` recorded.
- The record guards the word while it grows: `system_plan_from` drops a plan starting at a
  dismissed start; when the word's boundary lands, `dismiss_boundary` compares the boundary's own
  run start to the record and, matching, suppresses the **completed** form. The record ends on its
  boundary (either document's), the caret moving before its start, a removal, or `reset`.
- Tests: ten new `popup_state` unit tests — `word_run_at`'s three shapes + the nothing cases, the
  record's match-by-document-and-start, the boundary suppression / other-word spend / cross-
  document spend, the pipeline veto's suppression, removal-clears vs insertion-keeps, caret
  abandonment, reset. Fixture gotchas re-proven: «делаь» is ten bytes and byte 15 of
  «делаь  по» sits inside «о».

Gates: test --workspace --locked OK (26 suites, 0 failures; 497 in app), clippy -D warnings OK,
fmt --check OK; audit left red by the reader's instruction; `cargo deny` not-run.

ADR-0093 recorded; appended to `docs/adr/README.md`.

## Sixth reader round — Escape never reached the dismissal (ADR-0093, second revision)

The reader reported the Escape handler dead: over a shown hint nothing happened, and the
nothing-shown word dismissal never fired either. Root cause, found by reading the dispatch: the
`escape` -> `SpellingDismiss` binding is scoped to the `SpellingPopup` key context, and that
context was carried only when `SpellingState::is_shown()` — the **engine** proposal in `shown` —
was set. The popup the reader meets almost always is the **system plan** (ADR-0090/0092), derived
at render time from the pass's ranges; it never sets `shown`, so the context did not exist exactly
when a hint was on screen. And the nothing-shown state (D2) could never dispatch through the
keymap in any state, by construction.

The fix moves the gesture to where its sibling already lives: `option+enter` is consumed in
`on_key_down` and that path works.

- `on_key_down` gains an `Escape` branch **after** every other Escape consumer (rename prompt,
  find bar, context menu, pickers, switchers — the topmost-surface rule by ordering alone), next
  to the `option+enter` branch: `dismiss_spelling_proposal` and consume only on true.
- `spelling_keys_armed()` — plan on screen, or applied correction under the caret, or subsystem
  live (popup on, editable, not composing) with a word under the caret — is what the editor
  carries `SpellingPopup` under now; the `option+enter` binding stops being dead over the system
  plan too.
- `dismiss_word_under_caret` gates gain read-only mode (`editor_is_read_only` replaces the
  duplicated pair).
- `SpellingState::is_shown` was dead after the retarget and is removed; three test files moved to
  direct `shown` access.

Gates: test --workspace --locked OK (866 passed / 0 failed), clippy -D warnings OK, fmt --check
OK; audit left red by the reader's instruction; `cargo deny` not-run.

ADR-0093 second revision (D5 key-down branch, D6 armed context) appended in place.
