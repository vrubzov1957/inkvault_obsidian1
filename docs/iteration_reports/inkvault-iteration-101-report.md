# InkVault iteration 101 report: eight field reports, four corrections, and the one rule behind five of them

**Project:** InkVault · **Date:** 2026-10-28 · **Working document:** `docs/working/inkvault-iteration-101-worklog.md`

## Status

**PARTIAL**

All eight items are done, and so are the four corrections the first pass's field reports produced
(items 1h–1k), and every gate that can run on this host is green. The status is PARTIAL for
the same two reasons iteration 100 was: official-client interoperability (handbook §1.3, §15.2) was not
run, and `cargo-deny` is not installed here. Nothing in this iteration is half-finished.

**Amendment, 2026-10-28.** Four reports arrived after the first pass and are fixed and gated in this
same iteration: the create-protected-vault password line panicked when it owned a non-empty caret
(`end byte index 1 is not a char boundary`), the Git rename commit named both paths and clipped its
history row, the uncommitted-changes rename prompt ran past five lines, and the wizard's folder copy
described the child folder while the reader was choosing the parent. They are items 12–15 below,
ADR-0213 and ADR-0214, and the verification table was re-run after them.

A second, narrower limitation is recorded honestly in *Not done and limitations*: this host cannot
drive the gpui window, so the six visual items were verified by reading the code, by the shape they
now share with surfaces that already worked, and by audit guards — not by a screenshot. The one
geometry fact that decides whether the wizard's form is visible at all (`flex_auto` versus `flex_1`
on the scrolling body) was found by reading gpui's own definition of `flex_1` and is pinned by a
guard.

## What was done

1. **The create-protected-vault wizard fits the window** — **done** (items 1a–1f). The root is a
   window-sized overlay (`absolute + top_0 + left_0 + size_full`), the panel is capped at
   `max_h(DefiniteLength::Fraction(0.92))`, the body is the only shrinkable item
   (`flex_auto + min_h(px(0.0)) + overflow_y_scroll`) and the footer is `flex_none()` and last.
   Evidence: `crates/app/src/ui/window/landing.rs::render_create_encrypted`; ADR-0206; the audit guard
   *Iteration 101 the create-protected-vault wizard is a window-sized modal with a footer that cannot
   leave*; `cargo check`, `clippy -D warnings` and `cargo test -p inkvault-app` (737 passed) green.
   One cause explains four of the six: the root was a zero-width flex item at the right end of the
   landing row, so `modal_backdrop`'s `absolute + size_full` resolved against a box with no size.
2. **Create is reachable and says what is missing** — **done** (item 1c). `dialog_button(..., ready,
   !busy, ...)`: pressable whenever the form is idle, accent-coloured only once it validates, and a
   press on a half-filled form answers with `validation_error()`.
3. **The wizard's fields show a caret** — **done** (item 1e). `create_field_line` takes the run split
   around the caret (`before`, `after`, placeholder) and paints `caret_slot`; the blink is the
   window's own timer, reset on every edit, and retires itself when the wizard closes. ADR-0208.
4. **The landing row's label is not «Защитить»** — **done** (item 1g). «Set password» /
   «Задать пароль»; `python3 scripts/i18n_catalog.py --check` → `ok: 730 message ids, 1 catalog(s)`.
5. **Cmd+P owns the keyboard over the in-file find bar** — **done** (item 2).
   `find_accepts_platform_input()` gained `&& self.search.mode != SearchMode::Spotlight`;
   `search_accepts_platform_input()` is now `search_captures_keyboard()`; the key routing, the
   platform input handler and the find caret all ask them. ADR-0209.
6. **The Cmd+P caret no longer moves the text** — **done** (item 3). The palette's `▏` glyph is gone;
   every single-line field calls the shared `caret_slot` (zero-width box, absolute one-pixel bar), and
   the guard pins the per-file call counts. ADR-0208.
7. **The Markdown-cleanup appendix starts with `---`, and link→annotation is off** — **done** (items
   4a, 4b). `APPENDIX_RULE`; `LINK_ANNOTATIONS_ENABLED = false`; the inline rewrite **and** the
   `[ref]:`-definition deletion live inside one branch reached through `cleanup_with(source, mode,
   bool)`, so the tests still drive it; the `CleanupWarning` message is chosen by the same switch.
   Evidence: `inkvault-markdown-cleanup` 35/35; ADR-0207.
8. **Escape always cancels the plan** — **done** (item 5). `word_run_ending_at` is the one run rule
   shared by `word_run_at` and `dismiss_boundary`; the run grows past the caret only when the caret
   sits on its end. The two tests the previous pass left failing now pass, and a third holds the
   dismissal against the plan's own range. ADR-0211.
9. **A dirty note still offers the Git rename** — **done** (item 6). `preserves_history()` accepts
   `Dirty`; `commits_before_move()`; `rename_file_with_commit` commits the note's current content
   before `git mv` and falls back to the on-disk rename with `GitFailed` when the commit fails; the
   prompt carries `commits_first` and says so. ADR-0210.
10. **Escape closes the fullscreen image viewer** — **done** (item 7). `overlay_owns_keyboard()` is the
    one list of surfaces above the editor, and `spelling_keys_armed` asks it before the plan check.
    ADR-0209.
11. **The vendored crate is quiet and its patches are registered** — **done** (item 8). The conditional
    `#[cfg_attr(not(feature = "async"), allow(dead_code))]` on the field and its accessor; the two
    `dead_code` warnings no longer appear in `cargo check`; every local change carries an
    `INKVAULT-PATCH(n)` marker and a row in `vendor/oxcrypt-core/UPSTREAM.md`, compared by a guard.
    ADR-0212.
12. **Focusing a non-empty password line no longer panics** — **done** (item 1h, amendment). The masked
    caret was a character count sliced as bytes, so byte 1 landed inside the first `•` and aborted the
    frame. `MASKED_GLYPH` is one constant for the mask and its caret, `caret_byte_in_run` returns a
    byte offset into the mask, and `split_run` clamps any offset to a character boundary. Four tests,
    the caret guard and two probe cases. ADR-0213.
13. **A rename history row names only the destination** — **done** (item 1i, amendment). The commit
    subject is `Rename > new-name`; the old path is already the parent commit. The two command tests
    read the subject back from the trail. ADR-0214.
14. **The dirty-rename prompt fits five lines** — **done** (item 1j, amendment). Two paragraphs about
    `git mv`, the index and commit order became one sentence: *Changes are saved first, then Git
    records the rename.* The title lost its redundant *Git*; the clean prompt says *Git records the
    rename in the file history.* The catalog still has 730 ids because two long ids became two short
    ones. ADR-0214.
15. **The wizard's folder is named as the parent** — **done** (item 1k, amendment). The copy above the
    field said InkVault creates a `Name.inkvault` folder *here*, while the field selects the folder it
    is created **in**. It now says *Parent folder — the protected .inkvault vault is created inside it*
    («Корневая (вышестоящая) папка — в ней будет создано защищённое хранилище .inkvault»), and the
    *Nothing is written until you press Create* sentence was dropped at the reader's request. One
    message id replaced another; the catalog is still 730 ids.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/landing.rs` | modified | Wizard root is a window-sized overlay; body/footer/panel split into locals; `flex_auto` body; caret split around the run; `MASKED_GLYPH` and `split_run`; four caret tests; the folder copy names the parent; label «Set password» |
| `crates/app/src/ui/window/chrome_helpers.rs` | modified | New `caret_slot` and `CARET_SLOT_HEIGHT` — one caret shape for every single-line field |
| `crates/app/src/ui/window/mod.rs` | modified | `overlay_owns_keyboard()`; `search_accepts_platform_input()` delegates; four caret call sites; the find branch asks the predicate; `PendingGitRenameDecision::commits_first` |
| `crates/app/src/ui/window/find.rs` | modified | `find_accepts_platform_input()` excludes the palette; the caret follows it; the field uses `caret_slot` |
| `crates/app/src/ui/window/settings.rs` | modified | Font filter caret uses `caret_slot` |
| `crates/app/src/ui/window/spelling.rs` | modified | `spelling_keys_armed` asks `overlay_owns_keyboard()` first |
| `crates/app/src/spelling/popup_state.rs` | modified | `word_run_ending_at` is the one run rule; `word_run_at` grows only at the run's end; two new tests |
| `crates/app/src/git/command.rs` | modified | `Dirty` preserves history; `commits_before_move`; commit before `git mv`; rename subject `Rename > <to>`; two new tests |
| `crates/app/src/ui/window/git.rs` | modified | The prompt says the move commits first, in one short line; the dirty title loses its redundant *Git* |
| `crates/markdown-cleanup/src/lib.rs` | modified | `LINK_ANNOTATIONS_ENABLED`, `cleanup_with`, `rewrite_link_as_annotation`, `links_appendix`, `APPENDIX_RULE`; the warning text follows the switch |
| `crates/app/assets/locales/ru.json` | modified | «Задать пароль», three missing Git-rename translations, the two long dirty-prompt ids replaced by two short sentences, and the wizard's parent-folder line |
| `plugins/markdown-cleanup/README.md` | modified | Documents the disabled branch and the `---` rule |
| `vendor/oxcrypt-core/src/vault/password.rs` | modified | Conditional `allow(dead_code)` on the master-key field and accessor, marked `INKVAULT-PATCH(4)` |
| `vendor/oxcrypt-core/src/vault/master_key.rs` | modified | `INKVAULT-PATCH(2)` marker on the existing KDF patch |
| `vendor/oxcrypt-core/Cargo.toml` | modified | `INKVAULT-PATCH(1)` markers on the spelled-out keys |
| `vendor/oxcrypt-core/UPSTREAM.md` | modified | The prose list became a register table with markers, plus the rebase recipe and the "no warning" gate |
| `scripts/source-audit.sh` | modified | Eight new guards; five existing guards retargeted; the caret guard pins the masked byte offset and the boundary clamp; the dirty-rename guard pins the short subject and copy |
| `docs/adr/0206…0214-*.md` | new | Nine decision records |
| `docs/adr/README.md` | modified | Index entries for 0206–0214 |
| `CHANGELOG.md` | modified | Iteration 101 entry and its four corrections |
| `docs/working/inkvault-iteration-101-worklog.md` | new (inherited, rewritten) | The inherited worklog lagged the code and is now the iteration's record, amendments §9–§11 |
| `docs/iteration_reports/inkvault-iteration-101-report.md` | new | This report |
| `dist/cases.iteration-101.json` | new | 31 negative cases for the guard probe (gitignored, like the previous iterations' case files) |

## Key decisions

- The wizard is a window-sized modal and Create is pressable so a half-filled form can speak —
  ADR-0206: `docs/adr/0206-iteration-101-the-wizard-is-a-window-sized-modal-and-create-can-say-what-is-missing.md`
- The link annotation is a branch behind one constant, and the appendix rule is generated text —
  ADR-0207: `docs/adr/0207-iteration-101-a-link-annotation-is-a-branch-behind-one-constant.md`
- A caret is a quad in every field, and the field splits its own run around it — ADR-0208:
  `docs/adr/0208-iteration-101-a-caret-is-a-quad-in-every-field.md`
- One predicate names the surface that owns the keyboard — ADR-0209:
  `docs/adr/0209-iteration-101-one-predicate-names-the-surface-that-owns-the-keyboard.md`
- A dirty note commits before it moves — ADR-0210:
  `docs/adr/0210-iteration-101-a-dirty-note-commits-before-it-moves.md`
- The dismissed word is the word the plan names — ADR-0211:
  `docs/adr/0211-iteration-101-the-dismissed-word-is-the-word-the-plan-names.md`
- The vendored provider carries a patch register — ADR-0212:
  `docs/adr/0212-iteration-101-the-vendored-provider-carries-a-patch-register.md`
- A masked caret is a byte offset into its mask, and the split clamps to a character boundary —
  ADR-0213:
  `docs/adr/0213-iteration-101-correction-a-masked-caret-is-a-byte-offset-into-the-mask.md`
- A rename names its destination, and the dirty prompt says its one consequence in one line —
  ADR-0214:
  `docs/adr/0214-iteration-101-correction-a-rename-names-its-destination.md`

Deviations and judgement calls:

- **The body is `flex_auto`, not `flex_1`.** The inherited code used `flex_1`, which in gpui is
  `flex_basis: 0`; against an auto-height panel that collapses the form to nothing. This is a
  correction of inherited work, not a new decision, and it is recorded in the worklog §7.
- **Create is enabled while the form is idle**, which is a behaviour change from "enabled only when
  valid". The reader's report was "there is no Create button"; a disabled button with no explanation
  is the same silence in a different colour. Recorded in ADR-0206.
- **Five existing audit guards were retargeted** (the palette caret, the find caret, the settings
  filter caret, the correction popup versus the palette, and the boundary dismissal). Each one was
  asserting the *previous* shape of the thing this iteration changed; each keeps its original intent
  and now names the shape that carries it, with a comment saying so.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run fmt --all --check` | passed | |
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked` | passed | no warning from `oxcrypt-core` (baseline printed two `dead_code` warnings) |
| `bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed | |
| `bash scripts/cargo_toolchain.sh --run test --workspace --locked` | passed | `EXIT=0`; 737 in `inkvault-app`, 248 in `inkvault-core`, 55 in the search index, 35 in `inkvault-markdown-cleanup`, plus the smaller suites (1223 total) |
| `bash scripts/source-audit.sh` | passed | 1002 checks, 0 failed |
| `bash scripts/audit-encrypted-vault.sh` | passed | |
| `python3 scripts/i18n_catalog.py --check` | passed | `ok: 730 message ids, 1 catalog(s)` |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-101.json --root .` | passed | 31 cases, 31 non-vacuous, 0 failures |
| `bash scripts/plugin-cargo.sh` gates inside `plugins/markdown-cleanup` (`just fmt-check`, `just test`, `just build`) | passed | the plugin crate is outside the workspace |
| `just deny` / `cargo deny check` | not run | `cargo-deny` is not installed on this host |
| Official-client interoperability (handbook §1.3, §15.2) | not run | no official Cryptomator client or fixtures on this host |
| On-screen verification of items 1a–1k, 2, 3, 7 | not run | no way to drive the gpui window from this session; see *Manual verification* |

**Pre-existing errors** (present before this iteration, verified on the base commit `c427d24`):

- `warning: the following packages contain code that will be rejected by a future version of Rust:
  block v0.1.6, proc-macro-error2 v2.0.1` — a dependency future-incompat note, printed by the first
  `cargo check` of this session before any edit, and by every run since. Not ours, not addressed here.
- Two `dead_code` warnings from `vendor/oxcrypt-core` — these are the finding item 8 resolves.

**Fixed errors and their regression tests** (test failed before the fix):

- `word_run_at` grew the run across separators, so `Escape` named a word no plan carried —
  tests `the_dismissed_word_is_the_plans_word_across_punctuation` and
  `a_plan_behind_punctuation_is_dismissed_by_the_word_it_names`: `crates/app/src/spelling/popup_state.rs`.
  Both were written by the previous pass and **failed** on the first run of this session
  (`word_run_at("ab ,cd", 4)` returned `0..6`); they pass now.
- A dirty note skipped the Git prompt — tests
  `a_dirty_note_is_committed_before_it_is_renamed_through_git` and
  `an_untracked_note_still_renames_on_disk_with_a_reason`: `crates/app/src/git/command.rs`.
- The cleanup promised a link rewrite it no longer performs — no test: the warning text is not
  covered, and the change is a message only (`crates/markdown-cleanup/src/lib.rs`).
- The create-protected-vault password line panicked as soon as it owned a non-empty caret, because
  the masked caret was a character count sliced as bytes — tests
  `the_caret_in_a_masked_line_lands_after_the_glyphs_it_counts` and
  `a_caret_inside_a_multibyte_glyph_moves_to_its_edge`: `crates/app/src/ui/window/landing.rs`. Both
  fail on the old code (the first with the reader's exact `end byte index 1` panic); they pass now.
  The typed-line and empty-placeholder tests hold the other two branches.
- The rename commit and the dirty prompt carried more copy than their rows could show — the two
  command tests now assert `Rename > final.md` and `Rename > obs-93.md`, and the dirty-rename guard
  asserts the short message ids and the absence of the old paragraphs
  (`crates/app/src/git/command.rs`, `crates/app/src/ui/window/git.rs`).

## Commands

```bash
# build
bash scripts/cargo_toolchain.sh --run check --workspace --all-targets --locked

# tests
bash scripts/cargo_toolchain.sh --run test --workspace --locked

# gates
bash scripts/source-audit.sh
bash scripts/audit-encrypted-vault.sh
bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash scripts/cargo_toolchain.sh --run fmt --all --check
python3 scripts/i18n_catalog.py --check
python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-101.json --root .

# run
bash scripts/cargo_toolchain.sh --run run -p inkvault-app --locked
```

**Manual verification:**

1. Run `just dev` and open the landing screen. Under **Create protected vault**, press
   **Set password** (ru: «Задать пароль»). Above the folder field the copy must read
   **Корневая (вышестоящая) папка — в ней будет создано защищённое хранилище .inkvault** (English:
   *Parent folder — the protected .inkvault vault is created inside it*), with no second sentence
   beneath it.
2. The wizard must appear **centred over the whole window**, with its title, the description, the
   folder row, the three fields and the footer all visible at 700 px height. Nothing may be cut off on
   the right. Click the ordinary-vault rows behind the backdrop: nothing may react.
3. Click the name line: a caret must blink at the insertion point and the typed characters must not
   shift sideways. Type a password on each password line — including a Cyrillic or emoji character —
   then click the other password line: the caret must move between the `•`s and the window must stay
   open. Press **Choose…**: the system folder picker must open.
4. Fill everything in, tick the acknowledgement: **Create** must turn accent-coloured. Press it with
   the form half-filled: the form must say which line is the problem rather than doing nothing.
5. Open a note, press `Cmd+F`, then `Cmd+P`. Type in the palette: the text must go to the palette and
   the find bar must keep its own text but show no caret. `Escape` must close the palette, not the find
   bar.
6. Press `Cmd+P` again and type `hello`; the characters must not shift as the caret blinks.
7. Put the caret in a word with a spelling plan showing, press `Escape`: the plan must disappear.
   Repeat with the caret just after a bracket or a comma (`(teh`, `ab ,`): the plan must still
   disappear.
8. Click an image in a note to open the lightbox, then press `Escape`: the picture must close. The
   plan behind it, if any, must still be there.
9. In a Git-backed vault, edit a note without committing it. Rename it: the prompt must fit five
   lines, say **This note has uncommitted changes** and *Changes are saved first, then Git records
   the rename.* Choose **Rename with Git**, then check `git log --follow` on the new path: the
   commit with your paragraph must be there, followed by a rename commit whose subject is
   **Rename > new-name**, not both paths.
10. Run **Clean Markdown: Partial** on a note with a public link: the link must stay inline, no
    `Links:` block may be appended, and a `[ref]:` definition must survive.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Official-client interoperability (handbook §1.3, §15.2) | No official Cryptomator client or fixtures on this host; unchanged from iteration 100 | `vendor/oxcrypt-core/UPSTREAM.md` §"Not proven here" |
| `cargo deny check` | `cargo-deny` is not installed; reported as `not run`, never as passing | `just deny` fails at the binary lookup |
| On-screen verification of items 1a–1j, 2, 3 and 7 | This session cannot drive the gpui window; the items are verified by reading, by the shared shapes they now use, and by audit guards | *Manual verification* above lists the steps |
| A test for the cleanup warning text | The warning is a message, not a rule; the change is pinned by the audit guard on the switch, not by a test | `crates/markdown-cleanup/src/lib.rs` |

## Notes for the next iteration

- **The wizard's caret blink has never been seen.** The loop is the shape the Settings font filter
  uses, and it retires itself when the wizard closes, but no test drives a timer. If a future report
  says the caret freezes or blinks at double rate, look at `restart_create_caret_blink` first.
- **`overlay_owns_keyboard()` is a list that a new surface must join.** Three surfaces have already
  been added to it by three different reports (palette, lightbox, and this iteration's find-bar
  ordering). A surface that is added above the editor and not added here is a fresh report, and the
  guard can only check the members it knows about.
- **`LINK_ANNOTATIONS_ENABLED` is off, not deleted.** Re-enabling it means deleting the `off`
  assertions in `the_disabled_annotation_branch_still_rewrites_and_lists_links` and
  `a_reference_style_link_keeps_its_definition_while_the_branch_is_off` on purpose, and nothing else —
  the appendix's `---` rule and the numbering come back with the branch.
- **A rebase of `vendor/oxcrypt-core` is now a checklist.** Read the register table in `UPSTREAM.md`
  top to bottom; the guard fails if a marker and a row disagree, and `just check` must stay quiet for
  `oxcrypt-core`.
- **The dirty-rename commit is named by the app**, `InkVault: commit uncommitted changes to <from>
  before renaming to <to>`. If the vault has a commit-message convention, this is the string to
  change, and it is in one place in `rename_file_with_commit`.
- **A rename row is `Rename > <to>`.** The destination is the only path in the subject; a future
  report that wants the source back changes one `format!` in `rename_file_with_commit` and the two
  command tests, but the history row will grow again.
- **The mask and its caret share `MASKED_GLYPH`.** Changing the bullet to another glyph keeps the
  offset correct because both sides read the constant; changing it to a one-byte character would also
  be safe, and the boundary clamp stays as the last line of defence.
