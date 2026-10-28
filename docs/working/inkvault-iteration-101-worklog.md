# InkVault iteration 101 worklog

Date: 2026-10-28
Branch: `feat/secured-vault-20261027` (iteration 100 is committed as `c427d24`; iteration 101 is the
tree on top of it).
Report: `docs/iteration_reports/inkvault-iteration-101-report.md`

## 0. What this iteration inherits

Iteration 99 shipped the encrypted storage boundary, iteration 100 made an encrypted vault something
the reader can create, open, lock and move inside. Every gate that could run locally was green; the
provider interoperability matrix and `cargo deny` were the only open items, plus a known cosmetic
finding in the vendored crate (`dead_code` on `ValidatedPassword::master_key`).

This iteration is a **correction pass**: eight field reports, most of them small, one of them the
landing wizard's layout, one of them a policy question about the vendored provider.

Two things were inherited from the previous pass and had to be checked rather than believed:

* **The worklog said item 1 was "not started", but the code for it was already in the tree** — a
  full-window root, a scrolling body, a caret slot, tighter padding and the label change, all
  commented `(iteration 101, item 1)`. The document lagged the code by one step. This pass read the
  code, finished the item and corrected the document; §7 records what the inherited code got wrong.
* **Two of the inherited tests failed.** `word_run_at` was rewritten but the new tests in
  `popup_state.rs` were never run; both failed on the `ab ,cd` case (§3, hypothesis 8).

## 1. Task list and readiness criteria

| # | Task | Ready when | State |
|---|---|---|---|
| 1a | The create-protected-vault wizard is centred and fits the window | the panel is centred over the whole landing window; nothing is cut off at any window height/width; the body scrolls instead of overflowing | **done** (ADR-0206) |
| 1b | The wizard is compact | one screen of content: tighter padding/gaps, the warning and the acknowledgement on one row group, no duplicated copy | **done** |
| 1c | A Create button is reachable when the form is valid | Create is on screen and pressable as soon as the form validates | **done** — and pressable while idle, so a half-filled form says what is missing |
| 1d | The wizard is opaque to the pointer | a click anywhere on the backdrop hits nothing under it | **done** |
| 1e | The wizard's fields show a caret | the active line paints a blinking caret at its insertion point | **done** (ADR-0208) |
| 1f | The folder chooser can be pressed | "Choose…" opens the system folder picker | **done** (same cause as 1a/1d) |
| 1g | The landing row's button label is not «Защитить» | the label reads as the step that makes a protected vault, in every catalog | **done** — «Set password» / «Задать пароль» |
| 1h | Focusing a non-empty password line does not panic | the wizard paints a masked caret on every frame, whatever the password's characters are | **done** — amendment, ADR-0213 |
| 1i | A rename history row names only the destination | the commit subject is `Rename > new-name`, not both paths | **done** — amendment, ADR-0214 |
| 1j | The dirty-rename prompt fits five lines | one short consequence, no explanation of `git mv`, the index or commit order | **done** — amendment, ADR-0214 |
| 1k | The protected-vault wizard names the folder as the parent | the copy above the folder says the vault is created inside it, in two short lines | **done** — amendment |
| 2 | Cmd+P owns the keyboard over the in-file find bar | with both open, typing and the edit chords go to the palette; the find bar takes nothing | **done** (ADR-0209) |
| 3 | The Cmd+P caret does not move the text | the query glyphs stay where the shaping put them while the caret crosses them | **done** (ADR-0208) |
| 4a | The Markdown-cleanup appendix starts with a `---` rule | the generated Links block is separated from the prose by a thematic break | **done** (`inkvault-markdown-cleanup`: 35/35) |
| 4b | Link→annotation is a branch behind a constant, off | links stay as the author wrote them; the annotation code still exists, disabled by one constant | **done** (ADR-0207) |
| 5 | Escape always cancels the plan the popup is drawing | a visible plan is gone after one Escape, whatever the caret sits on | **done** (ADR-0211) |
| 6 | A dirty note's rename still offers the Git path | the prompt appears for an uncommitted note; "Rename with Git" commits the current content first, then `git mv` + rename commit | **done** (ADR-0210) |
| 7 | Escape closes the fullscreen image viewer | Escape closes the lightbox even while a spelling plan exists | **done** (ADR-0209) |
| 8 | The vendored crate's warnings are resolved and recorded | `cargo check` is warning-free for `oxcrypt-core`; the patch and its sites are documented for the next vendor update | **done** (ADR-0212) |

## 2. Code map

| Area | Files | Relevance |
|---|---|---|
| Landing window | `crates/app/src/ui/window/landing.rs` (`CreateEncryptedState`, `render_create_encrypted`, `split_run`, `create_field_line`, `EntityInputHandler for LandingWindow`, `restart_create_caret_blink`) | 1a–1h |
| Landing root | `crates/app/src/ui/window/landing.rs` (`impl Render for LandingWindow`) | 1a, 1d |
| Shared dialog chrome | `crates/app/src/ui/window/encrypted_ui.rs` (`modal_backdrop`, `modal_panel`, `dialog_button`, `SecretLine`) | 1a–1f |
| Shared field chrome | `crates/app/src/ui/window/chrome_helpers.rs` (`caret_slot`, `CARET_SLOT_HEIGHT`) | 1e, 3 |
| Search palette | `crates/app/src/ui/window/mod.rs` (`render_spotlight`, `search_accepts_platform_input`, `search_captures_keyboard`, `overlay_owns_keyboard`, `on_key_down`) | 2, 3, 7 |
| Find bar | `crates/app/src/ui/window/find.rs` (`open_find_in_file`, `find_accepts_platform_input`, `render_find_field`) | 2, 3 |
| Spell dismissal | `crates/app/src/spelling/popup_state.rs` (`word_run_ending_at`, `word_run_at`, `dismiss_boundary`, `closed_word_range`), `crates/app/src/ui/window/spelling.rs` (`spelling_keys_armed`) | 5, 7 |
| Image viewer | `crates/app/src/ui/window/mod.rs` (`on_key_down` lightbox branch), `crates/app/src/ui/window/overlays.rs` (`ImageViewer`) | 7 |
| Git rename | `crates/app/src/git/command.rs` (`RenameHistory`, `commits_before_move`, `rename_file_with_commit`), `crates/app/src/ui/window/git.rs` (preflight result, prompt), `crates/app/src/ui/window/mod.rs` (`PendingGitRenameDecision`), `crates/app/assets/locales/ru.json` | 6, 1i, 1j |
| Markdown cleanup | `crates/markdown-cleanup/src/lib.rs` (`LINK_ANNOTATIONS_ENABLED`, `cleanup_with`, `rewrite_link_as_annotation`, `links_appendix`), `plugins/markdown-cleanup/README.md` | 4a, 4b |
| Vendored provider | `vendor/oxcrypt-core/src/vault/password.rs`, `vendor/oxcrypt-core/src/vault/master_key.rs`, `vendor/oxcrypt-core/Cargo.toml`, `vendor/oxcrypt-core/UPSTREAM.md` | 8 |

## 3. Hypotheses and results

1. **The wizard is not centred because `modal_backdrop()` is positioned against a zero-size wrapper.**
   ⇒ **confirmed.** gpui's `Style::default()` is `Position::Relative`, so every `div()` is a containing
   block; the wizard's root was a plain `div()` and therefore a zero-width flex item at the right end of
   the landing row, and `modal_backdrop`'s `absolute + size_full` resolved against *that*.
2. **The Create button is missing because the panel is taller than the window.** ⇒ **confirmed, as a
   consequence of 1** rather than of the content height: the footer was below the window's bottom edge
   because the whole panel was laid out in the wrong box.
3. **The dialog is transparent to clicks because the backdrop is 0 × 0.** ⇒ **confirmed** — the same
   cause; `.occlude()` had no pixels to cover.
4. **The fields have no caret because `create_field_line` never paints one.** ⇒ **confirmed** by
   reading: it drew the whole value (or the mask) as one run.
5. **The folder button is unreachable because its hitbox sits under the panel's zero-size ancestor.**
   ⇒ **confirmed**, same cause as 1/3.
6. **The palette loses typing to the find bar because `search_accepts_platform_input()` requires
   `search.input_focused`, and opening the find bar sets it to `false`.** ⇒ **confirmed** by reading
   (`find.rs::open_find_in_file` writes the flag); the palette never sets it.
7. **Escape does not close the lightbox because the `SpellingPopup` key context is armed while the
   viewer is open.** ⇒ **confirmed** by reading `spelling_keys_armed` and the single `Spotlight`
   clause it carried; the lightbox was not in that clause.
8. **Escape sometimes leaves the plan standing because `word_run_at` splits on whitespace while the
   plan's word is the alphanumeric run.** ⇒ **confirmed, and the inherited fix was incomplete.** The
   new tests written for it failed on the first run:
   `word_run_at("ab ,cd", 4)` returned `0..6` — the run behind the caret ended at `2`, but the "grow
   past the caret" branch appended `cd` across two separators, producing `ab ,cd`, which is neither
   word. Fixed by growing only when `run.end == caret` (§4.6).
9. **A dirty note skips the Git prompt because `RenameHistory::Dirty.preserves_history()` is false.**
   ⇒ **confirmed** by reading.
10. **The two vendor warnings are the `async` feature being off, not dead code.** ⇒ **confirmed** by
    reading `vault/mod.rs`: `operations_async` — the only reader of `master_key()` — is behind
    `#[cfg(feature = "async")]`, and InkVault builds with `default-features = false`.
11. **Focusing the password line panics because the masked caret is a character count sliced as
    bytes.** ⇒ **confirmed** by the reader's backtrace and by reading: `caret_byte_in_run` returned
    `chars().count()` for a masked line, and `render_create_encrypted` sliced the `•` mask with it.
    Byte 1 is inside the first three-byte glyph, so the frame aborted before it could paint. Fixed by
    the amendment in §9 (ADR-0213).
12. **The history row is too long because the rename commit names both paths, and the dirty prompt is
    too long because it explains Git.** ⇒ **confirmed** by reading the reader's report against
    `format!("Rename {from} to {to}")` and the two conditional paragraphs in
    `render_git_rename_prompt`. Fixed by the amendment in §10 (ADR-0214).
13. **The wizard's folder field is confusing because it does not say the folder is the parent.**
    ⇒ **confirmed** by the screenshot and the copy: the description said *InkVault creates a
    Name.inkvault folder here*, which is about a child, while the field selects the folder the child
    goes into. Fixed by the amendment in §11.

## 4. Plan and what each step produced

- [x] 4.1 `docs/working` worklog (this file).
- [x] 4.2 **Item 1.** The root became `absolute + top_0 + left_0 + size_full`; the panel is capped at
  `max_h(DefiniteLength::Fraction(0.92))` and holds four items (title, description, body, footer); the
  body is `flex_auto() + min_h(px(0.0)) + overflow_y_scroll()`; the footer is `flex_none()` and last;
  Create is `enabled = !busy`, `primary = ready_to_create()`; the label is «Set password».
  The render function was also restructured into `folder_row` / `body` / `footer` / `panel` locals —
  the inherited version nested the body four `.child()` calls deep with the panel's indentation, which
  is why it was unreadable and why a shape error could hide in it. `cargo fmt` normalises the chains
  once the statement boundaries are right.
- [x] 4.3 **Item 2.** `find_accepts_platform_input` excludes `SearchMode::Spotlight`;
  `search_accepts_platform_input` is `search_captures_keyboard()`; the `on_key_down` branch, the
  platform input handler, the paste/copy paths and the find caret all ask those predicates.
- [x] 4.4 **Item 3.** `caret_slot` in `chrome_helpers.rs`; the palette, the global search, the filter
  fields, the vault switcher, the find bar, the settings filter and the wizard all call it; the glyph
  `▏` survives only in the comments that explain why it is gone.
- [x] 4.5 **Item 4.** `APPENDIX_RULE` and `LINK_ANNOTATIONS_ENABLED`; `cleanup_with` takes the switch
  as a parameter; the inline rewrite and the reference-definition deletion are inside one branch; the
  `CleanupWarning` message is chosen by the same switch (it used to promise a rewrite that no longer
  happens); the plugin README says so.
- [x] 4.6 **Item 5.** `word_run_ending_at` is the one run rule; `word_run_at` grows past the caret only
  when the caret sits on the run's end. Two inherited tests that failed are green; the invariant test
  holds the dismissal and the plan against each other.
- [x] 4.7 **Item 6.** `preserves_history()` accepts `Dirty`; `commits_before_move()`; the command
  commits before `git mv` and falls back to the on-disk rename when the commit fails; the prompt
  carries `commits_first` and says what the move will do.
- [x] 4.8 **Item 7.** `overlay_owns_keyboard()` is the one list of surfaces above the editor;
  `spelling_keys_armed` asks it first; the lightbox is in it.
- [x] 4.9 **Item 8.** The conditional `allow(dead_code)` on the field and its accessor, `INKVAULT-PATCH`
  markers on all three file-level changes, and `UPSTREAM.md` rewritten from prose into a register table
  the audit compares against the markers.
- [x] 4.10 i18n (`Set password` / «Задать пароль», `i18n_catalog.py --check`: 730 ids, 1 catalog),
  seven ADRs, CHANGELOG, eight audit guards.
- [x] 4.11 Gates (§6).
- [x] 4.12 Report.
- [x] 4.13 **Amendment, item 1h (2026-10-28).** `MASKED_GLYPH`; the masked branch of
  `caret_byte_in_run` converts its character count back to bytes; `split_run` clamps to a character
  boundary; four tests; the caret guard and its probe pin both rules. §9 and ADR-0213.
- [x] 4.14 **Amendment, items 1i–1j (2026-10-28).** The rename commit subject is `Rename > <to>`;
  the dirty prompt has one short line and no `git mv`/index explanation; the two long message ids
  are replaced (catalog still 730), the command tests read the new subject, and the dirty-rename
  guard and probe pin the subject and the copy. §10 and ADR-0214.
- [x] 4.15 **Amendment, item 1k (2026-10-28).** The protected-vault wizard's copy above the folder
  says *Parent folder — the protected .inkvault vault is created inside it.* — a parent sentence, not a
  child-folder one, and nothing else. One message id replaced, catalog still 730. §11.

## 5. Decisions, risks, do-not-break

- The encrypted-vault contract does not change: no password reaches disk, logs, notices, the index,
  the cache or the clipboard (ADR-0203). The landing wizard's fields keep `SecretLine`.
- The plain-vault landing flow (Create/Open/Temporary/Sync rows) keeps its behaviour and its ids.
- `find` keeps its own field, its own match set and its own routing for the editor; only the
  *priority* against the palette changes.
- The spelling suppression set and the veto (ADR-0093, ADR-0096, ADR-0130) keep their semantics; the
  *word* the dismissal names becomes the same word the plan names.
- The Git rename keeps not depending on Git (ADR-0117): a refusal still falls back to the plain move.
- The vendored crate stays MPL-2.0 and stays outside the workspace; patches are recorded, never
  silent (ADR-0204, ADR-0212).
- **Not claimed:** official-client interoperability (handbook §1.3, §15.2) is still unrun; `cargo deny`
  is not installed on this host. The provider is not release-approved.
- **Not verified on screen:** this host has no way to drive the gpui window, so items 1a–1f, 2, 3 and 7
  are verified by reading, by the shared-helper shape and by the audit guards — not by a screenshot.
  The one geometry fact that decides the form is visible is `flex_auto` vs `flex_1` on the body (§7),
  which was found by reading gpui's `flex_1` definition (`flex_basis: 0`) and is pinned by the guard.

## 6. Verification journal

| Command | Result | Note |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run fmt --all` | passed | normalises the restructured wizard |
| `bash scripts/cargo_toolchain.sh --run fmt --all --check` | passed | |
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` (baseline) | passed | two `dead_code` warnings from `vendor/oxcrypt-core` |
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` (after item 8) | passed | **no warning from `oxcrypt-core`** |
| `bash scripts/cargo_toolchain.sh --run test -p inkvault-app --locked` (first run) | **failed** | 2 of 733: the inherited `word_run_at` tests, `ab ,cd` |
| `bash scripts/cargo_toolchain.sh --run test -p inkvault-app --locked` (after §4.6) | passed | 733 passed, 0 failed |
| `python3 scripts/i18n_catalog.py --check` | passed | `ok: 730 message ids, 1 catalog(s)` |

Final full runs (after every edit of the iteration, including the audit-guard hardening):

| Command | Result | Note |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | `EXIT=0`, 1223 tests across 30 suites; top: 737 `inkvault-app`, 248 `inkvault-core`, 55 search index, 35 `inkvault-markdown-cleanup` |
| `bash scripts/source-audit.sh` | passed | `PASS=1002 FAIL=0` (the git-rename guard was hardened until the probe proved the weaker form vacuous — see below) |
| `bash scripts/audit-encrypted-vault.sh` | passed | |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-101.json --root .` | passed | 31 cases, 31 non-vacuous, 0 failures |
| `scripts/plugin-cargo.sh fmt --check` / `test` / `build` inside `plugins/markdown-cleanup` | passed | 2 unit tests; the crate is outside the workspace |
| `cargo deny check` | not run | `cargo-deny` is not installed on this host |

The probe earned its keep once: its mutation *a failed commit no longer falls back to the on-disk
rename* survived the first form of the git-rename guard, because `rename_file_with_commit` returns
`PlainRenameReason::GitFailed` from **two** branches (failed commit, failed `git mv`) and an
existence check could not see one of them disappear. The guard now pins each branch's full
`return Ok(RenameOutcome::Plain { … GitFailed … })` construct with its context, and the same
mutation fails it.

## 7. What the inherited item-1 code got wrong

Two things, both invisible in a diff and both fatal to the item:

1. **The body was `flex_1()`.** In gpui `flex_1` is `flex_grow: 1, flex_shrink: 1, flex_basis: 0`
   (`gpui-0.2.2/src/styled.rs`). The panel's height is auto — bounded by `max_h`, never given a
   height — so a zero basis gives the body a hypothetical height of zero and the panel shrinks to its
   title, its description and its footer. The form would have been invisible rather than cut off.
   `flex_auto()` (`flex-basis: auto`) asks for the content height first and lets `max_h` take the
   excess away from the body alone, which is the scroll the row exists for.
2. **The nesting was unreadable.** The body's children were indented at the panel's level, four
   `.child()` calls deep, so a reader could not see which element a `.child()` belonged to — and a
   shape error in exactly that region is what item 1 was. The fix is the `folder_row` / `body` /
   `footer` / `panel` split.

The label was also «Set up» / «Настроить», which the reader had already flagged as odd; it is now
«Set password» / «Задать пароль».

## 8. Guards added (eight)

| Guard | Pins |
|---|---|
| the create-protected-vault wizard is a window-sized modal with a footer that cannot leave | the full-window root, the backdrop inside it, `.occlude()`, `max_h(0.92)`, `flex_auto` + `min_h(0)` + scroll, footer last and `flex_none`, Create `ready, !busy`, the wizard painted above the vault menu |
| a caret is a zero-width quad in every field and no field paints a caret glyph | `caret_slot`'s shape, the per-file call counts, the glyph surviving only in comments, `MASKED_GLYPH` used by both the mask and the caret, the byte conversion, and the character-boundary clamp |
| the palette owns the keyboard over the in-file find bar | both predicates, the `on_key_down` branch, and the absence of the old `open && input_focused` rule |
| one predicate names the surface above the editor and the correction popup asks it | the member list, the order inside `spelling_keys_armed`, the shared word rule |
| a note with uncommitted changes is offered the Git rename and the commit comes first | `preserves_history`, `commits_before_move`, commit before `mv`, the `GitFailed` fallback, the prompt's `commits_first` |
| the link annotation branch is off behind one constant and its appendix rule is generated | the constant, the parameter passing, the two rules inside the branch, `APPENDIX_RULE` before `Links:` |
| the vendored provider patch register matches the markers in its files | the table rows, the markers in the named files, the set equality, the conditional `allow(dead_code)` |
| the decision records, worklog and report are bundled | ADR-0206…0214, the CHANGELOG heading, the worklog, the report's verdict |

## 9. Amendment, 2026-10-28: the masked caret is a byte offset

The reader reported that moving the caret into the create-protected-vault password field closed the
application. `just run-backtrace` named the frame and the unit:

```text
thread 'main' panicked at crates/app/src/ui/window/landing.rs:1235:45:
end byte index 1 is not a char boundary; it is inside '•' (bytes 0..3 of string)
```

The caret's position was right, the space it was measured in was wrong. ADR-0208 had
`caret_byte_in_run` return `chars().count()` for a masked line, while its caller sliced the run the
line *paints* — the `•` mask — with that number. The mask is three UTF-8 bytes per character, so the
first character put the split at byte 1, inside the glyph, and the panic aborted the frame. The typed
name line was unaffected because `utf8_offset_for_utf16_in_str` already answers in bytes.

The amendment has two halves:

* **The unit is bytes.** `MASKED_GLYPH` is one constant used to build the mask and to convert the
  count (`chars().count() * MASKED_GLYPH.len()`), so the two cannot drift.
* **The split cannot abort a frame.** `split_run` clamps the offset to the run's length and back to
  the nearest character boundary. A stale or mis-scaled caret places the caret; it does not panic.

Regression tests (`crates/app/src/ui/window/landing.rs`): `the_caret_in_a_masked_line_lands_after_the_glyphs_it_counts`
uses `ключ🔑` and checks four bullets (twelve bytes) and the whole fifteen-byte mask;
`the_caret_in_a_typed_line_is_a_byte_offset_into_the_text` keeps the unmasked space honest;
`a_caret_inside_a_multibyte_glyph_moves_to_its_edge` reproduces byte 1 of a `•`;
`an_empty_line_paints_its_placeholder_after_the_caret` pins the empty case. The iteration-101 caret
guard now checks the constant, the multiplication and the clamp, and the probe cases
*the masked caret goes back to a character count* and *the split slices through a multibyte glyph*
fail it. ADR-0213 records the correction; ADR-0208 now points to it.

## 10. Amendment, 2026-10-28: a rename names its destination, and the prompt says it once

Two pieces of Git-rename copy were longer than the decision they describe.

* **The history row.** `rename_file_with_commit` committed with
  `format!("Rename {from} to {to}")`. The history list paints the subject on one line, so the
  destination — the useful half — was clipped behind the old name, which the parent commit already
  carries. The subject is now `format!("Rename > {to}")`. The `from` path still names the
  `git commit --only -- <from> <to>` pathspec; it is only the message that no longer repeats it.
* **The dirty prompt.** `render_git_rename_prompt` painted a paragraph about filesystem renames and
  history plus a paragraph about `git mv`, uncommitted files and commit order. The reader reported
  more than five lines. Both are gone; one conditional sentence states the consequence that matters
  and the buttons name the two choices. The title is *This note has uncommitted changes* (the word
  *Git* was redundant) and the body is *Changes are saved first, then Git records the rename.* The
  clean prompt says *Git records the rename in the file history.*

The command tests `a_dirty_note_is_committed_before_it_is_renamed_through_git` and
`a_copied_note_does_not_inherit_the_history_of_its_donor` now assert `Rename > final.md` and
`Rename > obs-93.md`. The dirty-rename guard checks the subject format, both short message ids and
the absence of the old copy; three probe cases restore each piece of the old shape. The catalog still
has 730 ids: the two long ids were replaced by the two short ones. ADR-0214 records the decision and
ADR-0210 points to it for the presentation.

## 11. Amendment, 2026-10-28: the wizard's folder is the parent folder

The reader looked at the create-protected-vault screenshot and read *InkVault creates a Name.inkvault
folder here* above a field that selects the folder the `.inkvault` container will be created **in**.
The sentence described the child at the moment the reader was choosing the parent, and the ordinary
vault flow selects existing folders, so the two flows could be mistaken for the same question.

The copy above the field is now one line:

> Parent folder — the protected .inkvault vault is created inside it.
>
> Корневая (вышестоящая) папка — в ней будет создано защищённое хранилище .inkvault

It names the field as the parent, states the one fact the reader cannot infer from the placeholder,
and stops there. The old description also carried *Nothing is written until you press Create.*; the
reader asked for that sentence to be dropped rather than kept beside the new line, because the
dialog's Create button and the empty field already say nothing has happened yet. One message id
replaced another, so the catalog still has 730 ids.
