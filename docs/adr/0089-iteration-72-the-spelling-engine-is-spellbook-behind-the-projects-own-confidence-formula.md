# ADR-0089 — Iteration 72: the spelling engine is `spellbook` behind the project's own confidence formula, a correction is one guarded transaction over the smallest span, and the vault's own words are the evidence

**Status:** accepted

**Supersedes:** nothing. This record adds a subsystem; it replaces no earlier rule.

**Amends:** ADR-0043, one line. `Alt+Enter` asked the platform for suggestions; while the correction
popup is shown it now **accepts** the correction. The binding is scoped to a key context the editor
carries only in that state, so in every other state the chord means exactly what ADR-0043 says.
Recorded here rather than as a separate ADR because handbook §22.3 classifies it as a key-state
change and not a boundary change; the note is also appended to ADR-0043 itself.

---

## Context

The request was to build the spelling and autocorrect subsystem described by three documents: the
implementation foundation handbook (normative, §1–§27), the daily-driver restatement, and the
research supplement. The foundation handbook is a complete specification — algorithm, constants,
state machine, file tree, gates — and this record is about the four places where following it required
a decision rather than a transcription, plus the two places where the repository disagreed with it.

**1. The handbook predates the `window.rs` split.** Iterations 68–71 turned
`crates/app/src/ui/window.rs` into a 31-file module directory whose `mod.rs` is 23 275 of the original
41 947 lines. Every path the handbook names as `ui/window.rs` therefore resolves to the module, and
its rule §6.3 — "no subsystem logic in the window, at most 40 lines of wiring" — is now enforced by a
module boundary as well as by a budget. The wiring landed at 14 lines across `mod.rs`, and everything
else went into `app/src/spelling/`, `models/spelling_state.rs` and `ui/spelling_popup.rs`.

**2. The handbook's engine choice was already made and was checked, not assumed.** `spellbook 0.4.2`
is pure Rust, `no_std`-capable, MPL-2.0, Hunspell-compatible, and `Send + Sync`; it was pinned with
`=`, its public API (`Dictionary::new(&str, &str)`, `check`, `suggest`) was read from the published
source before it was depended on, and the lock delta is exactly one package.

**3. The dictionaries are bundled unmodified, and that is a legal mechanism, not a convenience.** The
Russian dictionary's licence carries "Modified versions must be clearly marked as such". Bundling the
bytes *identical to upstream* is what makes that obligation not arise, so the reader's own words go
into a separate JSON file and never into the `.dic`. `crates/core/tests/spelling_data.rs` recomputes
a BLAKE3 per file from disk and from the compiled-in bytes, which is what makes "identical" a checked
claim rather than a comment.

**4. The app keeps no document-level syntax tree.** `core::markdown::ParseWorker` exists and nothing
in `crates/app` drives it; the Markdown tree is parsed per rendered block. Handbook §7.9 makes a stale
tree a fail-closed condition, which presumes a tree to be stale.

## Decision

**1. The confidence formula is the project's, and the engine is only a membership test and a
generator.** `(450·U + 300·F + 250·E) / 1000` with `AUTOCORRECT_CONFIDENCE_MIN_PERMILLE = 750`,
`U` from the candidate count, `F` from the vault's document frequency, `E` from whether the edit is a
structural one. The three weights and the threshold are held by three `const _: () = assert!(…)`
invariants in `policy.rs`, the load-bearing one being
`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE > WEIGHT_UNIQUE + WEIGHT_EDIT`: without vault evidence the best
possible score is 700, so *no evidence, no suggestion* is a property of the arithmetic rather than of
a runtime branch. A fresh vault is silent by construction.

**2. The candidate alphabet is the lowercase letter set of the script — 26 Latin, 33 Cyrillic.**
Handbook §7.4 says "Cyrillic — 34 letters, including `ё`", which is the size of §7.1's 34-code-point
set `U+0410–U+044F, U+0401, U+0451`. That set spans both cases and the generator works on a lowercased
token, so including the uppercase code points gives `тчерез` *two* accepted candidates for one
deletion (`через` and `Через`, since the dictionary accepts a leading capital), which drops `U` from
1000 to 500 and pushes the handbook's own §5.1 worked example below the threshold. The lowercase
subset is required for the handbook's flagship example to hold, and a unit test pins both sizes.

**3. `vocab_key` lowercases and does not fold `ё` to `е`.** Handbook §7.2 assumed FTS5's
`unicode61 remove_diacritics 2` folds the two, and named the one-place fallback if it does not. It
does not: `notes_fts` holds `ежик` and `ёжик` as two distinct terms, measured in
`crates/search-index/tests/term_frequency.rs`. So a word's frequency is the frequency of the spelling
the reader actually wrote, and the error is one-directional — under-counting loses a suggestion and
never invents one.

**4. Non-prose exclusions are computed from the request's own revision.** Because the app keeps no
document-level tree (context §4), the exclusion set is derived from the text the request is about.
That is a *strengthening*: the set cannot be stale, so §7.9's "stale syntax tree" row is unreachable
rather than implemented, and no whole-document parse lands on the keystroke budget. `excluded` is
narrowed to the ranges that intersect the ≤256-byte context before it is sent, and it is cached per
`(document, revision)` so the scan runs once per revision rather than once per boundary.

**5. A correction is one transaction over the smallest span, guarded by the exact text.** The
existing `apply_batch_as_transaction` replaces `0..len`, and `rebase_source_ranges_after_edit` drops
every range intersecting the replaced region — so routing a correction through it would wipe the
whole document's highlight. `EditorAdapter::apply_ranged_edits_as_transaction` replaces
`first.start..last.end` instead, so highlight outside it survives untouched, and it reverts the caret
rather than parking it at the end of the replacement, because §5.2.1 requires a caret outside the
window not to move. The guard is the exact text and not the revision: a revision changes on every
keystroke, while "the text under this range is still what I computed from" is precisely the condition
under which the correction is still valid. Checks run in a fixed order — composition, empty,
ordering, UTF-8 boundaries, then each guard — and none of them mutates.

**6. The popup's keys are scoped to a context the editor carries only while it is shown.**
`Alt+Enter` has always meant "ask the platform for suggestions" and `Escape` has always closed the
find bar, the rename prompt and the dialogs. Both are now also the popup's accept and dismiss, and the
only thing keeping the two meanings apart is that the bindings carry the `SpellingPopup` context,
which `render_editor` sets on the focus-tracking element only when a proposal is on screen. A GPUI
binding whose action calls `stop_propagation` prevents the `on_key_down` listener from running at
all, which is what makes the two paths disjoint rather than merely ordered — and the reason a
`None`-context binding for either chord would be a bug is that it matches at the deepest depth and
would shadow everything.

**7. The vault's frequencies reach the engine through one trait and one newtype.** `core::spelling`
declares `VaultFrequency` and never learns what a vault is; `search-index` owns `TermFrequencyReader`,
the only SQL in the subsystem; `app` holds `VocabFrequency(TermFrequencyReader)` because neither the
trait nor the reader is local to `app` and a direct `impl` is rejected by the orphan rule.

**8. One new thread, and the popup has no automatic application.** `inkvault-spelling` owns the token
cache, the frequency reader and the user dictionary; the foreground computes a ≤256-byte context and
`try_send`s it. Nothing applies a correction without the reader pressing `Alt+Enter` or clicking the
popup, and `apply_ranged_edits_as_transaction` has exactly one caller in the whole workspace.

## Consequences

* **The engine is deliberately incomplete rather than occasionally wrong.** Recall on the evaluation
  fixture's single-edit typos is 28.5 % on `dev` against a gate floor of 25 %, with precision 100 %.
  The threshold is not what limits it — most single-edit typos have more than two
  dictionary-accepted candidates, at which point the engine says nothing. Raising recall means
  revisiting `AMBIGUITY_LIMIT` and the weights by the calibration protocol, not lowering the
  threshold; the calibration note records the sweep and why the shipped value did not move.
* **A word spelled one way in the vault and the other way in the note has no frequency evidence**
  (decision 3). The engine stays silent rather than guessing, which is the safe direction.
* **The exclusion scan is linear in the document.** It is cached per revision and it only runs once a
  boundary has already produced a window, so an ordinary keystroke costs O(256) — but a boundary in a
  multi-megabyte note pays one full scan. This is the subsystem's largest known per-keystroke cost
  and it is recorded as a risk rather than claimed to be within the 0.5 ms foreground budget.
* **`docs/legal/spelling/STATUS.md` records `pending` for both languages**, because no lawyer has
  reviewed them. The build-time Cargo features exist and are forwarded through `inkvault-app` with
  `default-features = false` on the core edge, so a release can leave a language out; until the status
  is `approved`, a public release with a language enabled would violate S18.
* **The evaluation fixture's `clean` class does not discriminate**: nothing is offered on any of its
  200 windows at any threshold from 650 to 900, so gate G1 passes for free. Recorded as an open item,
  not a satisfied one.
* The subsystem adds ~4 MB of dictionary bytes to the binary (gate G9, ≤ 6 MB) and one thread.

## Verification

* `cargo test -p inkvault-core` — 178 library tests plus the integration suites, including
  `spelling_data` (5, the dictionary and licence hashes from disk *and* from the binary),
  `spelling_editor_transaction` (10, one undo entry, guard mismatch, composition, caret placement,
  rebase-compatible delta) and `spelling_eval_gate` (7, gates G1–G4 plus the fixture's own shape and
  an anti-vacuity check that the threshold does something).
* `cargo test -p inkvault-search-index` — the existing suites unchanged, plus
  `term_frequency` (5, including the `ё` measurement that refuted the handbook's assumption).
* `cargo test -p inkvault-app` — the app's own suites, including the popup state machine, the request
  policy, `place_popup` and the keymap's context scoping.
* `crates/core/tests/spelling_properties.rs` — the nine invariants of handbook §15.2 as `proptest`
  properties over arbitrary text and tokens, with a from-the-definition Damerau–Levenshtein reference
  so the generator's claim is checked against something that does not call it.
* `cargo run -p inkvault-core --example spelling_eval -- --sweep` — the calibration sweep, written up
  in `docs/experiments/spelling-calibration-2026-10-14.md`.
* `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
* `cargo deny check` is **not run**: the tool is not installed in this environment, so it is reported
  as not-run rather than as passing.
* `scripts/source-audit.sh` gains the S1–S5 guards of handbook §14.2. The script is **red before this
  iteration** (the `window/` split broke its backend probe and 17 of its guards) and this iteration
  does not make it green; the new guards are reported individually.
