# Working document: iteration 115 — find navigation, original media, translated notices, and JSON that travels

> Document status: complete
> Started: 2026-11-19 · Last updated: 2026-11-19
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1a | Find in file must always bring the hit into view, including hits deep inside a soft-wrapped line | A match whose row sits below the viewport inside a wrapped block is scrolled so that row is centred; `centre_editor_list_on_top` no longer returns without scrolling when `row_offset > half_viewport`; a unit test builds a tall wrapped row and asserts a same-block `ListOffset` | done | `crates/app/src/ui/window/mod.rs` `centre_editor_list_on_top`; `crates/app/src/ui/window/editor_scroll.rs`; audit guard at `scripts/source-audit.sh:5106` |
| 1b | After the caret is moved following Find / Next / Previous, the next Find / Next / Previous anchors on the caret and chooses the nearest hit above/below, as Sublime Text 4 on macOS does | A pure `find_match_index_from_caret` helper returns the first match at/after the caret for forward and the last match before it for backward (a match containing the caret is skipped in both directions); the steppers and the `Find` control re-anchor when the caret changed since their last use; unit tests cover forward/backward, caret inside a match, caret at a match edge, and no match in that direction | done | `crates/app/src/ui/window/find.rs` `navigate_find_match`; `crates/app/src/models/find_state.rs`; `crates/app/src/ui/window/find_helpers.rs` |
| 2 | Offer an uncompressed original copy into `media/` as a separate paste choice; warn in an alert above 4 MB or 4096×4096 but insert when the image is readable | The image paste modal has an "original" row; picking it writes the source bytes unchanged into `media/` and links them; a picture over either threshold shows a confirmation alert (not a silent insert); a readable oversized picture can still be inserted from that alert; an unreadable payload is refused; `probe_dimensions` is exposed for the decision; unit tests cover the threshold predicate and the byte-identical copy | done | `crates/app/src/ui/window/image_paste.rs`; `crates/app/src/image_preview.rs`; `crates/app/src/ui/window/mod.rs` render path |
| 3 | Translate the remaining user-visible strings, starting with the trash notification | The toast for moving an item to Trash is rendered through `tr_args`; the same sweep covers every `format!`-built toast/status in `crates/app/src/ui/window`; `scripts/i18n_catalog.py --check --coverage` passes with new `ru.json` entries | done | `crates/app/src/ui/window/mod.rs:8339,8369,8371`; `crates/app/assets/locales/ru.json` |
| 4 | Auto-commit the JSON files the vault uses, not only `vault.json` | `AutoCommitScope::NotesAndConfig` keeps every `*.json` path; JSON is not media (not routed through LFS) and is committed without `git-lfs`; the managed `.gitattributes` block exempts `*.json`; tests prove the default tick commits `data.json` and leaves `media/pic.png` | done | `crates/app/src/git/command.rs` `is_media_path`, `auto_commit_keeps`, `MEDIA_LFS_PATTERNS` |
| 5 | Iteration hygiene | Manifest iteration is 115; ADR added and indexed; CHANGELOG entry matches the patch; report passes `check_report.py`; no build artefacts or scratch files in `git status` | done | `Cargo.toml`; `docs/adr/`; `CHANGELOG.md`; `docs/iteration_reports/` |

## 2. Initial repository state

- Branch: `main`, HEAD `cfcfe74` (“docs: record the iteration-114 commit and the leak-attribution follow-up”).
- Uncommitted changes at start: none (`git status --porcelain` empty); stash empty.
- Manifest: `[workspace.metadata.inkvault] iteration = 114`; `scripts/project_version.py` prints
  `0.1.0-114`. This iteration moves it to 115.
- Previous iteration: 114 is complete and committed; its worklog and report agree with the tree.
- `repo_recon.py`: Rust workspace (`inkvault-app`, `inkvault-core`, `inkvault-markdown-cleanup`,
  `inkvault-plugin-runtime`), pinned toolchain `1.99.1`, pinned cargo via
  `scripts/cargo_toolchain.sh`, recipes in `Justfile`. Pre-existing `.DS_Store` under `docs/` is
  untracked/ignored noise, not ours.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/app/src/ui/window/find.rs` | Find bar navigation (`navigate_find_match`, `reveal_find_match`, centring request) | Re-anchor the steppers and the `Find` control on the caret when the caret moved since the last find action | `cargo test -p inkvault-app`; manual soft-wrap scenario |
| `crates/app/src/ui/window/find_helpers.rs` | Pure find helpers (`find_next_below`, counter) | Add `find_match_index_from_caret`; translate the counter with `tr_args` | unit tests |
| `crates/app/src/models/find_state.rs` | Find bar state | Record the caret at the last navigation (`navigation_caret`) and reset it with the query/document | unit tests via find.rs behaviour |
| `crates/app/src/ui/window/mod.rs` | Centred editor scroll (`centre_editor_list_on_top`) and file-operation notices | Add row-geometry centring that can scroll into a tall wrapped block; translate operation notices | core/app tests; source audit |
| `crates/app/src/ui/window/editor_scroll.rs` | Pure editor scroll arithmetic | Add `centred_offset_from_rows` | unit test with synthetic painted rows |
| `crates/app/src/ui/window/image_paste.rs` | Paste modal and media copy | Add `Original` choice, threshold alert, uncompressed store path | `cargo test -p inkvault-app` image tests |
| `crates/app/src/image_preview.rs` | Image sizing/encoding | Expose dimensions (`probe_dimensions`) and the warning predicate | unit tests |
| `crates/app/src/ui/window/*.rs`, `crates/app/src/ui/window/mod.rs` | User-visible notices | Wrap `format!` messages in `tr_args` with named slots | `scripts/i18n_catalog.py --check --coverage` |
| `crates/app/assets/locales/ru.json` | Russian catalog | Add translations for every new message id | `i18n_catalog.py --check --coverage` |
| `crates/app/src/git/command.rs` | Auto-commit scope and LFS routing | Treat `*.json` as configuration: always committed under the default scope, never media, exempt from LFS | command tests; audit guard updates |
| `Cargo.toml`, `CHANGELOG.md`, `docs/adr/`, `docs/iteration_reports/` | Iteration bookkeeping | 114 → 115; ADR-0257; changelog; report | `project_version.py --check`; `check_report.py` |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | A find hit deep inside a soft-wrapped line stays off screen because `centre_editor_list_on_top` returns early when `pull_up <= 0`, leaving the block top at the viewport top and the hit row hundreds of pixels below | Read `scroll_to_active_find_match` → `centred_scroll_row_offset` → `centre_editor_list_on_top`; trace a 60-row wrapped block with `row_offset = 900`, viewport 800 | `pull_up = 400 - 900 < 0` → early `return`; the list stays at the block top | confirmed |
| H1b | A hit in the upper part of a tall wrapped line is also misplaced because the pull-up is converted to *source-line* units using the tall block's metric | Trace `pull_up = 340`, block metric 1200, source line 100 → `target_units = 99.71` → a previous block, not 340 px above the hit | lands at a block boundary, not the requested pixel distance | confirmed; row-based fallback needed |
| H2 | The steppers ignore a caret moved after the previous find action because `navigate_find_match` always steps from `active_index` | Read `navigate_find_match`; no read of the document caret | confirmed | confirmed |
| H3 | Only one JSON file is auto-committed because `auto_commit_keeps` names exactly `VAULT_CONFIG_PATH` and `is_media_path` treats every other JSON as media | Read `auto_commit_keeps`, `is_media_path`, `MEDIA_LFS_PATTERNS`; compare the panel's `is_note_or_json` | `is_note_or_json` already treats JSON as note-shaped, the commit filter does not | confirmed |
| H4 | Trash notifications are built with `format!` and never pass through `tr`/`tr_args` | `rg 'format!\("Moved'` and `rg 'message: format!'` | `mod.rs:8339,8369,8371` and ~20 more sites | confirmed |

## 5. Work plan

- [x] Step 1 — recon, code map, hypotheses.
- [x] Step 2 — find navigation: `navigation_caret`, `find_match_index_from_caret`, both call sites and tests.
- [x] Step 3 — find viewport: `centred_offset_from_rows`, tween after a rebuilt list, tall soft-wrap test.
- [x] Step 4 — original media paste: `Original` choice, warning card, `image_dimensions`, tests.
- [x] Step 5 — i18n sweep: 175 new message ids, `ru.json` covers all 1004.
- [x] Step 6 — auto-commit JSON, `*.json` LFS exemption, old-block migration, tests.
- [~] Step 7 — fmt done; clippy, workspace tests, source audit and i18n checks pending.
- [~] Step 8 — manifest 115, ADR-0257/0258, CHANGELOG done; report pending.

## 6. Decisions, risks, must-not-break

- Decision: fix the find viewport in the centring path, not by disabling the "already on
  screen" check. The check is right for ordinary lines; the defect is the negative pull-up.
- Decision: a moved caret is detected by comparing the live caret offset with the offset recorded at
  the last find navigation. No new event plumbing: the caret is read where the navigation runs.
- Decision: JSON is configuration, like the vault file: committed by default, exempt from LFS. The
  panel already shows JSON with "Show media" off, so the commit rule now matches the panel.
- Decision: an oversized original is a confirmation, not a refusal. The reader asked for the
  original; the alert names the risk and the insert still happens when confirmed.
- Risk: translating every `format!` toast changes message ids; every one must get a `ru.json` entry
  or `i18n_catalog.py --coverage` fails. That check is the safety net.
- Risk: re-anchoring must not wrap. The steppers keep their documented edge behaviour.
- Must not break: find counter text, replace navigation, `Find` wrapping, soft-wrap centring for
  ordinary lines, media compression path, LFS routing for pictures, auto-commit of notes/config/trash.

## 7. Open questions

- Question: does "JSON the vault uses" mean every `*.json`, or only InkVault-owned configuration?
  → cautious option applied: every `*.json`, because the Source Control panel already classifies JSON
  with the notes and a vault's Obsidian configuration is JSON too. The ADR records the rule.
- Question: should the original-image warning block the insert until confirmed? → yes, an alert with
  "Insert anyway" / "Cancel"; the task says the picture is inserted when valid, and the alert is the
  notice the reader asked for.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-11-19 | `python3 .../repo_recon.py .` | passed | Rust workspace, clean tree, docs inventory |
| 2026-11-19 | `bash scripts/run-python.sh scripts/project_version.py` | passed | `0.1.0-114` before the bump |
| 2026-11-19 | `python3 scripts/i18n_catalog.py --check` | passed | 829 message ids, 1 catalog |
| 2026-11-19 | `python3 scripts/i18n_catalog.py --check --coverage` | passed | `ok: every catalog covers all 1004 message ids` |
| 2026-11-19 | `just fmt` / `just fmt-check` | passed | two files were reformatted after the last edits; check is clean |
| 2026-11-19 | `just check-compile` | passed | `Finished dev profile`; only the pre-existing `block 0.1.6` future-incompat note |
| 2026-11-19 | `just audit-source` (first run) | failed | three guards pinned old English format strings: `boot-fix3`, iteration-54 regex notice, iteration-66 Git notices |
| 2026-11-19 | `just audit-source` (after guard updates) | passed | `SUMMARY: PASS=1025 FAIL=0` |
| 2026-11-19 | `scripts/project_version.py --check` | passed | `ok: 0.1.0-115 (release 0.1.0, iteration 115)` |
| 2026-11-19 | `just clippy` (first run) | failed | five `needless_borrow` findings in new `tr_args` arguments |
| 2026-11-19 | `just clippy` (after fixing the borrows) | passed | workspace, all targets, all features, `-D warnings` |
| 2026-11-19 | `just test` (first run) | failed | `auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick`: the mapping migration fired for `vault.json` alone and added `.gitattributes` to the commit |
| 2026-11-19 | `just test` (after excluding the vault config from migration) | passed | 1412 passed, 0 failed, 2 ignored; `inkvault-app` 889/889 |
| 2026-11-19 | `just audit-source` (final) | passed | `SUMMARY: PASS=1025 FAIL=0` after the clippy fixes |
| 2026-11-19 | `check_report.py` on the report | passed | `OK: report is complete, no contradictions found` (status PARTIAL: no interactive GUI pass) |

## 9. Step log

- 2026-11-19 — recon complete: code map, four root causes and the JSON scope question recorded.
  Next: implement the find caret anchor and the row-based centring.
- 2026-11-19 — find caret anchor, row-based centring, original media choice, i18n sweep and JSON
  auto-commit implemented; manifest, ADRs, index and CHANGELOG updated.
- 2026-11-19 — audit guards that pinned the pre-translation English format strings were updated to
  the `tr`/`tr_args` call shapes; the third failure needed the message id alone because
  `show_notice(tr_args(` wraps across lines. Audit then passed 1025/1025.
- 2026-11-19 — workspace tests and clippy were run. The first test run exposed a real regression
  (vault.json alone pulled `.gitattributes` into the config commit); the migration now excludes the
  vault config, and the pre-existing test passes unchanged. Clippy's five needless borrows were
  fixed. Final gates: `fmt-check`, `clippy`, `test` (1412/0/2), `audit-source` (1025/0), i18n
  coverage, version check and `check_report.py`.
- 2026-11-19 — report marked PARTIAL for the one unrun check: no interactive window walkthrough of
  the find viewport or the original-paste warning card. Everything else is verified by the gates.

## 10. Correction pass after the reader's test (same iteration)

The reader tested the built app and reported, verbatim in substance: find navigation still does not
work as intended; sometimes it hangs on one hit (the screen jerks down/up and returns but the active
hit does not advance), and the found text often stays outside the visible area. The task is to fix
the architecture, not to add another local correction, and to cover the behaviour with tests
including edge cases.

### 10.1 Diagnosis

The `Find` control (`reveal_find_match`) still chose its target through `find_next_below`, which
works in **source lines**, not matches:

- `top_line` is the list's top **block** index, while `lines[i]` is the source line of match `i`.
- A soft-wrapped paragraph is one block, one source line and many matches. The rule "first match
  whose line is strictly below `top_line`" therefore skips *every* match in the paragraph being
  read and jumps to the next paragraph — the reported "found far away".
- When the only matches are in that block (or it is the last block), the "no line below" branch
  wraps to index 0: the control keeps naming the same (or first) hit. Each press re-requests the
  centred scroll for the same row, and the running tween is cancelled and restarted — the reported
  "jerks down/up and returns".
- `active_on_screen` was computed from the whole **block's** bounds, so a wrapped block taller than
  the viewport always read as off screen even when the active row was visible. That kept the
  index-stepping branch from ever running for such a block.

The scroll decision has the same block-granularity problem in reverse: `editor_source_line_is_on_screen`
returns false for a tall block even when the active row is in the middle of the viewport, so every
`Next` re-centres the same paragraph.

### 10.2 Plan

1. `Find` becomes match-index navigation with one deterministic first-press rule: while the active
   hit has not been shown since the query changed, `Find` reveals it; afterwards it advances by one
   index and wraps at the end. No source lines, no screen arithmetic, no same-index loop. The pure
   decision lives in a helper and is tested for empty, single, middle, last and not-yet-revealed.
2. The steppers keep their caret re-anchor and index stepping; their scroll request uses the same
   row-accurate visibility test.
3. `scroll_to_active_find_match` asks whether the **match's own row** is fully inside the viewport,
   from the painted row geometry. Only a measurable, fully visible row skips the scroll; "not
   measurable" means scroll. This removes the tall-block re-centre loop and guarantees a hit is
   brought in after a list rebuild.
4. Retire `find_next_below`, `match_start_lines` and `FindNext` with their tests; replace the audit
   guard that pinned them with one that pins the new pure decision.
5. Add a navigation-sequence test over five matches on one soft-wrapped line (the reported hang),
   plus edge cases: empty set, single match, wrap from the last, caret anchoring at 0/end, a match
   containing the caret, and row-centring inputs that cannot be measured.
6. Verify in a live window through the debug bridge if the host allows a window: a lab vault, a
   wrapped paragraph, and a recorded sequence of `cmd-f`, query, `enter` presses with the find
   counters and scrollbar progress read back. The debug snapshot gains a `find` block for that
   (debug-build only).

### 10.3 State

| # | Item | State |
|---|---|---|
| 10a | `Find` is index-based and cannot get stuck on a repeated hit | done |
| 10b | Scroll/reveal decides on the match's row, not its block | done |
| 10c | Old line-based helper and its audit guard retired | done |
| 10d | Sequence and edge-case tests, including five matches on one wrapped line | done |
| 10e | Live debug-bridge walkthrough (or an honest "not run" if the host has no window) | done |

### 10.4 What the live walkthrough found, and the second fix

The first live pass over a single tall paragraph was correct: eight hits on one wrapped line, every
`Enter` advanced 0→7, each hit landed with its row top on the viewport centre, `Shift+Enter` walked
back precisely, and a press at the edge did not move the viewport. Appending a second paragraph
exposed one more defect, which is why the pass existed.

- The ninth hit (in the new paragraph) ended at scroll offset 0 with the hit off screen.
- Cause: when the hit's block had never been painted, `centre_editor_list_on_top` fell back to the
  source-unit pull-up, `source_line - half_viewport / metric`. A wrapped block counts as one source
  line there, so subtracting half a viewport from block 2's line number resolved above the document
  start, and the landing clamped to 0 — the exact "the screen jumps to the top and the hit is not
  there" report.
- Fix, in two parts. `scroll_editor_to_source_line_centred` now distinguishes the **arrival** frame
  (the hit's block is the block being placed) from the **travel** frames. On arrival the landing
  comes only from the painted rows, never from source units; if the block is unpainted, its own top
  is kept (the hit is visible) and `prepare_editor_surface` re-arms the centred request when the
  block-top scroll actually moved the viewport. The next frame has the block's rows and centres the
  row. The source-unit pull-up survives only for the intermediate frames, where it cannot cross the
  hit's block.
- `centred_scroll_row_offset` (the old per-frame gate) is gone: the arrival test lives once, in
  `scroll_editor_to_source_line_centred`, instead of in two places that could disagree.

The second live pass over both paragraphs: steps 1–8 (the tall wrapped paragraph) land with row top
164.5 against a viewport centre of 164.5; step 9 (the second paragraph) lands with row top 208 in a
257 px viewport — visible, and as close to the middle as the end of the document allows (the list
cannot scroll past the last block to centre it). `Shift+Enter` from there returns to hit 7.

### 10.5 Verification of the correction pass

| Date | Command / check | Result |
|---|---|---|
| 2026-11-19 | `just fmt` / `just check-compile` | passed |
| 2026-11-19 | `cargo test -p inkvault-app --locked find` | 33 passed, 0 failed |
| 2026-11-19 | `just audit-source` | `PASS=1025 FAIL=0` |
| 2026-11-19 | live debug-bridge walkthrough, one tall wrapped paragraph (8 hits) | every `Enter` advanced and centred its row; edge press did not move |
| 2026-11-19 | live debug-bridge walkthrough, second paragraph added (9 hits) | step 9 visible in the second paragraph; no jump to offset 0; step back returned to hit 7 |
| 2026-11-19 | live debug-bridge walkthrough, find after an edit | hit centred (row top 164.5, centre 164.5) |

### 10.6 Second reader test: the animation and the caret direction

Two more reports on the corrected build.

1. **The animated transition to a found place was gone.** The two-phase fix above had scrolled
   straight to the hit's block top in `prepare_editor_surface` and then re-armed the centred
   request. Correct, but it replaced the tween with a jump: on the second pass the tween's start and
   target were the same line, so there was nothing left to animate.
   Fixed by keeping the tween in both cases. The arrival frame still cannot measure a block no
   frame has painted, so it leaves that block at the top (the hit is visible) and the tween's last
   frame calls `refine_centred_scroll`, which arms exactly one more centred request
   (`centred_scroll_refined` bounds it). The next frame that has the block's rows applies the
   centring directly, without a second animation — the arrival is already on screen and the
   correction is at most the row's offset inside its block. The animation and the guarantee are
   separate again.
2. **The caret did not decide the direction of the first press.** The query result anchored the
   active index on "the first hit at/after the caret" but did not record that caret, so
   `navigation_caret` was `None` before the first navigation; the stepper therefore revealed the
   stored index. With the caret clicked at the end of the file, `↑` revealed the first hit instead
   of the last.
   Fixed in two places. `apply_find_result` records the caret it anchored on, so a later move is
   visible. And the first press is now direction-aware by rule (`!revealed || navigation_caret !=
   caret` in both `find_stepper_step` and `find_control_step`): it anchors on the caret, forward or
   backward, instead of revealing the stored index. Repeated presses still walk the index, because
   find navigation does not move the document caret.

Live verification of the second correction: a twelve-paragraph note with three `needle` hits.
Sampling `scroll_top` immediately after a navigation showed the tween travelling through several
items (`0 → 3 → 8`) instead of jumping once; the final state had the hit's row top at 194.5 in a
317 px viewport whose centre is 194.5. With the caret moved to the very end (631/631), `Shift+Enter`
landed on hit 3 of 3 (the last match), visible at the end of the document where the list cannot
scroll past the last block to centre it; the next `Shift+Enter` walked to hit 2 (row top 194.5,
exactly centred) and the next to hit 1.

| Date | Command / check | Result |
|---|---|---|
| 2026-11-19 | `cargo test -p inkvault-app --locked find` | 34 passed, 0 failed |
| 2026-11-19 | `just audit-source` | `PASS=1025 FAIL=0` |
| 2026-11-19 | live: sample `scroll_top` after `Shift+Enter` | several intermediate list positions, then the centred landing |
| 2026-11-19 | live: caret at the end, reopen the bar, `↑` | hit 3 of 3, visible |
