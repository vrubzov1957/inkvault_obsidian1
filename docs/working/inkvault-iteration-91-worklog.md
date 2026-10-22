# Iteration 91 worklog — tabs, Git filter, caret reveal, spelling cooperation

**Baseline:** `9b8db19` (iteration 90), clean worktree at the start.
**Scope:** the reader's ten-item block. Item 8 is research only (report, no code). Item 7's root
cause is in the pinned `gpui` dependency and is reported, not patched (see §7).

This file is the iteration's memory. Update it after every completed step, not at the end.

---

## 1. The task, numbered, with a verifiable done-criterion

| # | Item | Done when |
|---|---|---|
| 1 | Filter field in the Git history popup | Typing narrows the rows by date **and** commit subject; the field reuses `FilterField` (focus, caret, selection, IME, clear); Esc/click-out behave like the other three filters |
| 2 | Tabs like Zed | All inactive tabs are the strip's own ground (one colour); the active tab is lighter; the tab's colour label is a 2px stripe inside the tab's top edge, not a background tint; vertical tabs: sidebar grounds + a 2px stripe on the inner right edge |
| 3 | Last auto-commit time in Settings | The "Automatic Git commits" row states the date and time of the repository's last commit, and updates after a commit |
| 4 | Caret reveal after paste/Enter | A reveal that has to move more than a few pixels lands **exactly** (no `scroll_by`) and travels with the app's own 9-frame tween; the caret is inside the viewport afterwards |
| 5 | `Cmd+Z` sometimes needs two presses | An undo that takes a correction back suppresses the word, forgets every plan naming it, and a second undo cannot re-apply it |
| 6 | Auto-capitalisation vs platform autocorrect | A platform correction of a sentence-opening word lands capitalised, in **one** edit; no second undo step |
| 7 | Closing quotes wrapping onto their own line | **Root cause identified in gpui 0.2.2's `LineWrapper`; not fixable in this repo without vendoring the dependency.** Reported with the exact source lines and the two options |
| 8 | User dictionary in a vault file | A researched recommendation in the report (no code this iteration, per the task) |
| 9 | Markdown-cleanup preview alignment | Large hunks align by a real diff (Myers), not by position; a deletion no longer shifts every later pair |
| 10 | Italic/bold: flanking spaces and backslash escapes | `* text *` is not italic; `\*` is a literal `*` and never a delimiter; the backslash is hidden until the caret touches the escaped character |

## 2. Code map

| Area | Files | What changes |
|---|---|---|
| Tab grounds | `ui/window/chrome_helpers.rs`, `ui/window/mod.rs` (`render_tabbar`, `render_vertical_tabs`) | `tab_ground` returns the strip ground / the active ground, no tint; a stripe element carries the label colour |
| Filter field | `ui/filter_field.rs`, `ui/window/mod.rs` (`filter_field`, `filter_field_mut`, field list), `ui/window/git.rs` | new `FilterTarget::GitHistory`; `git_history_filter` field; rows filtered by date + subject |
| Auto-commit row | `ui/window/mod.rs` (FilesAndLinks), `git/worker.rs`, `git/command.rs`, `ui/window/git.rs`, `models/git_state.rs` | `HeadCommitDate` request/result; `last_commit_at` |
| Caret reveal | `ui/window/mod.rs` (`reveal_active_caret`), `ui/window/editor_page_math.rs` | animate a named `ListOffset` instead of `scroll_by` |
| Spelling undo | `ui/window/spelling.rs`, `spelling/popup_state.rs`, `models/spelling_state.rs` | veto clears the record *and* every plan for the word; the restored word cannot be re-planned |
| Capitalisation | `ui/window/spelling.rs` (`system_plan_from`), `models/spelling_state.rs` | a correction of a sentence-opening word is capitalised in the same edit |
| Emphasis | `core/src/display_map/builder.rs` (`project_delimited`, `project_inline`, `next_special`, `construct_end_at`) | flanking rule + backslash escapes, with the escape visible on reveal |
| Preview diff | `plugins/...` no — **host side**: `crates/app/src/plugins/transform.rs` | Myers diff replaces the cell-limit positional fallback |

## 3. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| 4 | `scroll_by` is the wrong mechanism for a virtual list, so a big reveal lands short | `editor_page_math.rs` documents exactly this for the find hit; `reveal_active_caret` still calls `scroll_by` for the coarse and unpainted paths | **Confirmed** — the two paths that move more than a few pixels use the banned call |
| 5 | the veto leaves a route to the same correction open | `veto_taken_back_correction` suppresses the word and forgets `shown`, but `active_system_plan` is recomputed from the pass ranges and a *second* `applied`/`departed` record can answer for a different word | Partly — hardened this iteration (see §5) |
| 6 | `||` short-circuits the capitalisation rule after a correction | `after_spelling_edit`: `apply_layout_plan || apply_system_plan || apply_capitalization_plan || accept` | **Confirmed** — and the correction itself also drops the sentence's case |
| 7 | gpui's wrapper treats a closing quote as a break candidate | `gpui-0.2.2/src/text_system/line_wrapper.rs:98-101` sets `last_candidate_ix` for every non-word, non-space char | **Confirmed** |
| 9 | the cell-limit fallback pairs the whole hunk positionally | `align_middle` returns `Vec::new()` above 250 000 cells, then `emit_positional_rows` pairs everything | **Confirmed** |
| 10 | `project_delimited` ignores whitespace flanking and escapes | `builder.rs:1566` matches any `*...*`; `is_isolated_asterisk` counts only asterisks | **Confirmed** |

## 4. Plan and progress

- [x] Reconnaissance, worklog
- [x] Item 2 — tab grounds + stripe
- [x] Item 10 — emphasis flanking + escapes
- [x] Item 9 — Myers diff in the preview
- [x] Item 1 — Git history filter
- [x] Item 3 — last commit time
- [x] Item 6 — capitalised correction
- [x] Item 4 — exact, animated reveal
- [x] Item 5 — undo hardening
- [x] Item 7 — report the dependency limit
- [x] Item 8 — research section
- [x] ADRs, audit guards, CHANGELOG, report, gates
- [x] Second round — `Cmd+Z` stack (ADR-0162), painted-window reveal (ADR-0163), faded stripe + 6 L* grounds (ADR-0164)
- [x] Second round — gpui vendored (ADR-0161), then removed on the reader's decision (ADR-0165)

## 5. Decisions and risks

- **Item 2 keeps the theme contract.** The active tab is still `tab.active.background` (which every
  bundled theme already sets to the editor's ground, i.e. lighter than `tab.inactive.background`),
  and the strip now paints `BG_TAB_INACTIVE` — the "ground of the platform" the reader asked for.
  No theme file changes, and `every_built_in_variant_keeps_the_tab_ground_contract` stays true.
- **Item 2 retires the tint.** `TAB_LABEL_TINT_ALPHA*` and `tint_tab_ground` go; the label is a
  stripe. A labelled inactive tab must be *identical* to an unlabelled one in its ground — that is
  the "no colour change on inactivity" the reader asked for.
- **Item 7 is not patched here.** Vendoring 8 MB of `gpui` to change one predicate is a bigger
  decision than an iteration may take silently; the report states the exact patch and its cost.
- **Item 7's root cause is confirmed in the dependency, not inferred.** `gpui 0.2.2`,
  `src/text_system/line_wrapper.rs`: `wrap_line`'s `else` arm sets `last_candidate_ix = ix` for every
  non-word, non-space character, and `is_word_char` (168–192) does not include `"`, `»`, `”` or `)`.
  So the break candidate is recorded *before* the quote. The repo already mirrors that predicate in
  `crates/core/src/display_map/table.rs` — any patch has to move both or the table's min-content
  widths stop matching where the wrapper breaks.
- **Item 8's recommendation is C, not B.** Keep the config-directory dictionary as the authority and
  add a per-vault overlay (`.inkvault/spelling-dictionary.json`) merged as a set union at load, with
  the reader choosing which list a word joins. B — a vault file as the only home — makes every "add"
  a write into the notes tree, which is what the current design was careful about. Report §8.
- **Item 6's `2.` is two things.** At the start of a line it is a numbered list marker, which
  `line_prefix_opens_block` has always called a block start; after a word it is a decimal. The
  predicate answers both ways and the test pins both readings — the first draft of the test asserted
  only the decimal one and failed, which is how the conflict was found.
- **Item 1's question is answered by the code, not by the reader's guess.** The row's
  `2026-10-21 18:42` is the commit **date** (`%cI` through `git_history_date_label`), not a name and
  not a sha, so the filter compares the painted date and the subject — and the row now paints the
  subject, or a match could not be seen.
- **Item 5 is hardened, not reproduced.** This session cannot run a macOS window, so the evidence is
  a state rule and its tests, as in iteration 90. Stated in the report.
- **Nothing may break:** the tab strip's editor-ground contract (iteration 88), the four filter
  fields' shared control, the page-turn path's `ListOffset` discipline, the plugin preview's
  "one row per change" promise.

## 6. Check log

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | `EXIT=0`; only the pre-existing `block`/`proc-macro-error2` future-incompatibility notice |
| `cargo test -p inkvault-app --bins --locked` | 669 passed, **1 failed**: `a_word_opens_a_sentence_after_a_period_a_line_or_a_marker`. The test was wrong, not the code — `2.` at the start of a line is a list marker and `line_prefix_opens_block` has always called that a block start, so the digit guard never runs there. The case was rewritten to a *mid-line* decimal (`строка 2. пункт`) plus an assertion that the line-start marker does open a block |
| `cargo test -p inkvault-app --bins --locked spelling_state` | 27 passed, 0 failed, `EXIT=0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | first run `EXIT=101`: `assertions_on_constants` on the stripe-width test. Fixed with a `const { assert!(..) }` block (the width is a compile-time constant, so clippy is right that a runtime assert on it can never fail); re-run `EXIT=0` |
| `cargo fmt --all --check` | `EXIT=0` |
| `cargo test --workspace --locked` | 1 098 passed, 0 failed, `EXIT=0` |
| `bash -n scripts/source-audit.sh` | `SYNTAX OK` after the iteration-91 block; one apostrophe in the rewritten iteration-64 guard (`a tab's ground`) broke the single-quoted body first — the failure named a line twenty lines later, exactly as the probe skill warns |
| `bash ./scripts/source-audit.sh` (current tree) | `PASS=952 FAIL=0` in 29 s. The first run was `PASS=939 FAIL=13`: thirteen guards pin text this iteration changed (four `gq -A<N>` byte windows that the new popup code pushed past their count, and nine that pinned a call, an array length, a ground expression or a test name). All thirteen were rewritten to the rule their ADR states — none deleted — and four byte windows became function slices |
| `bash ./scripts/source-audit.sh` (baseline `9b8db19` in `/tmp/base`) | `PASS=944 FAIL=0`. 952 − 944 = the eight guards this iteration added, so no guard that passed before fails now |
| `guard_probe.py scripts/source-audit.sh …/cases.iteration-91.json` | `non-vacuous 31/31` on the **first** run — 31 cases over the eight new guards and the thirteen rewritten ones. `cases.iteration-79.json` needed one anchor updated (the call moved into `word_opens_sentence`); that list is 13/15, the two misses being dead anchors from a later rename of `editor_scrollbar_frame_units` that predate this iteration |
| `cargo deny check` | **not run**: the tool is not installed on this host, so the gate is reported as absent, never as passing |

## 7. Second round within the iteration — the reader's corrections

The reader tested the first delivery and reported three defects still live plus two tab corrections.
All were finished inside iteration 91.

| Report | Cause found | Fix | ADR |
|---|---|---|---|
| a closing quote wraps away from its word after deletions earlier in the line | the first round had not touched it: the break candidate is gpui's `LineWrapper`, unreachable from the app | `gpui 0.2.2` vendored with a one-condition patch (non-word char after a word char is glued, not a break), wired by `[patch.crates-io]`; **then removed on the reader's decision** — the carrying cost of a fork is not worth a detached quote, and the caret fix below was the one that mattered. `vendor/` deleted, patch section gone, upstream behaviour accepted | 0161, then 0165 |
| `Cmd+Z` still needs two presses: accept a correction, type another word, undo into the previous correction | `departed` was a **single slot** — the newer silent correction evicted the older record, so the undo reached it with nothing to recognise, the deferred apply re-landed it, and only the fresh record made the second press work | bounded `VecDeque` (32, newest first, dedup by range + correction); the veto answers the record whose original the undo actually restored | 0162 |
| the caret still ends out of view after a paste or Enter, pushed up without the app's animation | the unpainted path decided "already visible" by dividing the viewport height by one estimated row; on soft-wrapped notes the viewport holds fewer blocks, so a caret just below the fold was declared settled and the request cancelled | the landing is decided by the **painted window** measured from the last frame (`editor_painted_window` + `unpainted_row_landing`); the reveal travels the app's own tween. Independent of the line breaker — it holds against the registry gpui | 0163 |
| inactive vs active tab grounds too close (Horizon Dark); the colour stripe should come back faded and thinner | the first round dropped the stripe entirely and its grounds were 4/255 apart, which measured under 6 L* on dark themes | every bundled theme's inactive tab ground re-floored at 6 CIE L* on **linear** channels (the first loader draft measured on gamma-encoded channels and let Simplenote Dark through at 5.80 — caught by the contract test); the stripe is back as a 1.5 px line composited into the tab's own ground at 0.28/0.62 alpha | 0164 |

The vendoring detour is recorded, not hidden: ADR-0161 was accepted, executed, and then superseded
by ADR-0165 in the same iteration, quoting the clause it replaces. The audit guard that pinned the
patch now pins its absence, so the tree cannot quietly acquire the fork again.

Guard re-pins this round: the two `gq -A<N>` caret-window guards became function slices (the
inserted helper cut both windows); PY87C's `retain` assertion broke on a line wrap and now pins the
dedup predicate; PY87D named the retired stripe test; PY91B/D pin the faded stripe and the
painted-window landing; a new guard pins the reversal (ADR-0165).

## 8. Second round — check log (final state after the reversal)

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets` (after removing `vendor/` and the patch section) | `EXIT=0` against the registry `gpui`; the caret fix holds without the vendored patch |
| `cargo fmt --all --check` | `EXIT=0` after one `cargo fmt` pass over the round's spelling/loader/helper edits |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | `EXIT=0` |
| `cargo test --workspace --locked` | 1 099 passed, 0 failed, `EXIT=0` |
| `bash ./scripts/source-audit.sh` | `PASS=953 FAIL=0` in 28 s; baseline `9b8db19`: `PASS=944 FAIL=0`; 953 − 944 = the nine guards added across both rounds |
| `guard_probe.py scripts/source-audit.sh dist/cases.iteration-91b.json` | `non-vacuous 9/9` — every guard rewritten this round fails under a mutation aimed at the construct it names |
| `cargo deny check` | **not run**: the tool is not installed on this host |
