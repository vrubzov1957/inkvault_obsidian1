# Iteration 96 worklog — a created note is named in the reader's language, a code block is never autocorrected, the find bar and the editor header explain themselves, and the last English labels go through the layer

**Date:** 2026-10-25
**Baseline:** `3e50a41` (iteration 95). The worktree started clean (`git status` empty).
**Status:** done — every item implemented, all four gates green, five guards added and probed. The
verdict and the per-item outcome are in `docs/iteration_reports/inkvault-iteration-96-report.md`.

## 0. The task, split into checkable items

| # | Item | Done when |
|---|---|---|
| 1a | A newly created note is named from the locale | `create_note` takes its base stem from the caller, and the app passes `tr("Untitled")`; the file on disk is `Без названия.md` in `ru` and `Untitled.md` in `en` |
| 1b | The same for a new folder | `create_folder` takes its base stem from the caller and the app passes `tr("New Folder")` |
| 1c | The next-free-name rule still works with a localized base | Creating two notes in one folder yields `Без названия.md` then `Без названия 2.md`; the rename suggestion for the second one is the same base, not a second numbering |
| 1d | An unsourced external mirror's display name is localized too | `create_unsourced_mirror_entry` takes the display name from the caller; the tab/sidebar name of a new mirror is `Без названия` in `ru` |
| 2 | No spelling autocorrection inside a code block | A word the platform flags inside a fenced block produces no plan, no correction on the boundary, and no right-click correction entry; a word in prose beside the block still does |
| 3a | Every control of the find bar has a tooltip | Case, whole word, regex, `Find`, next, previous, toggle-replace, close, `Replace`, replace-next, replace-previous, `All` |
| 3b | Every control of the editor header's right cluster has a tooltip | Page up, page down, previous file, next file, file history, the `⋯` menu, editor focus mode |
| 4a | The listed Settings strings go through `tr` | `Profile`'s description, `Ignored words`' description, the automatic-commit sentence with its last-commit clause, `PLUGINS`, the `Settings — <section>` header in both the window and the overlay |
| 4b | The palette's own chrome goes through `tr` | The three placeholders, the `↑↓ select · Enter open · Tab narrow` hint, the keyboard-layout correction strip |
| 4c | The palette's command titles and keywords are translated | `New note`, `New folder`, `Search current file`, `Toggle sidebar`, `Toggle editor focus mode` and the other five, with their keyword lines, and a Russian query still ranks them |
| 4d | The Read Aloud status tooltip is translated | `Read Aloud is reading/paused on <name> — go to the position` and the fallback sentence |
| 4e | `ru.json` covers every new id | `scripts/i18n_catalog.py --check` and `--coverage` both green |

## 1. Code map (what each file is for)

- `crates/core/src/vault/operations.rs` — `create_note` / `create_folder` / `create_unique`. **The defect for
  item 1 lives here**: both call `create_unique(&dir, "Untitled", …)` with a hardcoded English stem, and the
  core has no interface by design, so the name cannot be translated here — it has to arrive as an argument.
- `crates/core/src/external_workspace.rs` — `create_unsourced_mirror_entry` writes
  `display_name: UNTITLED_DISPLAY_NAME`; the constant is also the fallback for a path with no usable stem.
- `crates/app/src/ui/window/mod.rs` — `spawn_create_with_parent` (the only create path), `default_rename_stem`
  (already localized, and the reference for how the numbering is chosen), `render_editor_page_controls`,
  `page_control`, `history_button`, `render_editor_focus_control`, `render_document_more_control`,
  `render_search_correction_strip`, the palette's placeholder/hint, the settings overlay's nav and header.
- `crates/app/src/ui/window/find.rs` — `render_find_panel`; the option and square controls are two local
  closures, so a tooltip has to be a parameter of each rather than a call added at twelve sites.
- `crates/app/src/ui/window/git.rs` — `render_git_navigation_controls`, the `git-history-toggle` button.
- `crates/app/src/ui/window/spellcheck.rs` — `apply_spellcheck_result` is the one place a pass's ranges become
  `self.spellcheck_ranges`, and that field feeds three surfaces: the wave, the right-click menu, the plan.
- `crates/app/src/ui/window/spelling.rs` — `system_plan_from` derives the autocorrect plan from those ranges;
  `spelling_exclusions_for` is the cached non-prose set for one revision.
- `crates/app/src/ui/editor_block.rs` — `visible_misspellings` is where the *wave* is already excluded from a
  `Code` run (line 531). That exclusion is why the reader sees no underline and still gets a correction.
- `crates/app/src/spotlight/commands.rs` — `COMMANDS` is a `const` table of `&'static str` titles and keywords.
  A `const` cannot hold a message id (iteration 95's note), so translation has to happen at the point of use.
- `crates/app/src/ui/window/overlays.rs` — `ControlTooltip`, the one tooltip body the status bar uses.
- `crates/app/assets/locales/ru.json` — 600 entries at baseline.

## 2. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | The created name is hardcoded in the core, not lost in the app | read `operations.rs:7-15` | **confirmed**: `create_unique(&dir, "Untitled", ".md", false)`. The app's rename suggestion (`default_rename_stem`) already uses `tr("Untitled")`, which is exactly the asymmetry the reader described |
| H2 | The numbering rule is in `create_unique` and needs no change once the base is localized | read `create_unique` | confirmed — `base`, `base 2` … `base 10000`, `create_new` for atomicity. Only the base has to move |
| H3 | The autocorrect plan ignores code blocks while the wave does not paint in them | read `editor_block.rs:531` and `spelling.rs:437` | **confirmed**: the wave is dropped for `TextStyleId::Code` at paint time; `system_plan_from` gates on the *document* language only, so a fenced block inside a markdown note is unprotected |
| H4 | The right-click menu shares the same gap | read `spell_suggestion_request_at` | confirmed — it searches `spellcheck_ranges` with no prose check at all |
| H5 | The find bar and the header cluster have no tips at all | grep `ControlTooltip` | confirmed: 20 uses, none in `find.rs`, none on the header cluster |
| H6 | The listed strings are literals, not missed `tr` calls | grep each phrase | confirmed for every one; `Settings — <section>` is a `format!`, `PLUGINS` is a literal in two files, the palette hint is one literal containing all three phrases the reader listed |

### 2.1 Two defects the work itself produced, and what caught them

| # | Defect | Caught by | Fix |
|---|---|---|---|
| P1 | The first bilingual haystack concatenated five parts unconditionally, so in English every word was in it twice — and `zzzzzz` reached the focus command through `zen … maximize … zoom`, counted twice | `spotlight::commands::tests::unrelated_commands_are_filtered`, a test that predates this iteration | a part joins only when no earlier part equals it; `the_source_language_haystack_is_not_counted_twice` pins the invariant and the tell |
| P2 | `tr_in(language, "…")` was invisible to `scripts/i18n_catalog.py`, which reported 17 ids as dead translations | `python3 scripts/i18n_catalog.py --check`, immediately after the ranking change | `TR_LITERAL` covers all three spellings; `TR_IN_ANY` is the computed-id check for the language-taking form |

Both are recorded in the report §2 and in ADR-0188; the second is the reason the extractor guard is a
known-answer probe rather than a reading of the pattern.

## 3. Plan and progress

- [x] 1a `create_note` takes a base stem; the app passes the localized one
- [x] 1b `create_folder` likewise
- [x] 1c tests: the localized base, the `2` suffix, and the rename suggestion agreeing with it
- [x] 1d the external mirror's display name arrives from the app
- [x] 2 filter the pass's ranges by the revision's non-prose set at adoption, so all three surfaces agree
- [x] 3a find bar tooltips (one parameter per control closure)
- [x] 3b header cluster tooltips
- [x] 4a–4d the strings, arm by arm where a `const` is involved
- [x] 4e `ru.json` and the coverage gate
- [x] gates (audit, fmt, clippy, test), ADRs, CHANGELOG, report

## 4. Decisions and risks

- **The core keeps no user-visible name.** `create_note`/`create_folder` gain a `stem` argument rather than a
  default; the core already owns `Language` but not strings, and a default here is how the English name got
  in. (ADR-0186)
- **The non-prose exclusion moves to the pass, not to the plan.** Three surfaces read
  `spellcheck_ranges`; filtering at the plan would leave the right-click menu offering corrections inside
  code, and filtering at paint is what produced this report in the first place. (ADR-0187)
- **Tooltip text is a message id, and the focus control reuses the palette's own id** (`Toggle editor focus
  mode`) so one sentence cannot drift into two.
- **The palette's ranking reads a *named* language, and its haystack holds each part once.** The first
  version concatenated five parts unconditionally; in English every translation *is* the message id, so
  every word entered the search text twice, and a subsequence search over a doubled string is twice as
  permissive — `zzzzzz` reached the focus command through `zen … maximize … zoom`. An existing test
  (`unrelated_commands_are_filtered`) caught it. The rule now: a part joins only when no earlier part
  equals it, so in the source language the haystack is exactly what it was before translations existed.
  (ADR-0188)
- **The extractor learns `tr_in` rather than the source avoiding it.** `tr_in(language, "…")` made 17 ids
  invisible and `--check` reported them as dead translations. `TR_LITERAL` now covers all three
  spellings; the computed-id check is a second pattern (`TR_IN_ANY`) because one pattern cannot tell
  "the first argument was skipped" from "there was no first argument".
- **Do not break:** the wave's existing per-run exclusion (it also covers links), the incremental scan
  window, `create_unique`'s atomic `create_new`, the 600 existing translations, and the audit's 962 guards.

## 5. Check log

| command | result |
| --- | --- |
| `git status --short` at start | empty |
| `cargo fmt --all` then `--check` | clean |
| `cargo check -p inkvault-core -p inkvault-app --all-targets --locked` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 27 test binaries, **1145 tests, 0 failures** |
| `bash scripts/source-audit.sh` | **PASS=967 FAIL=0** (962 at baseline + this iteration's five guards) |
| `python3 scripts/i18n_catalog.py --check` | `ok: 656 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --coverage` | `ok: every catalog covers all 656 message ids` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK: no apostrophe closes a guard body early` |
| `cargo deny` | **not-run** — not installed on this host |
| plugin gates | **not-run** — no file in either plugin changed |

### 5.1 What failed on the way, and what it cost

- **`cargo test --workspace` went red on the first full run** — `spotlight::commands::tests::unrelated_commands_are_filtered`,
  the doubled haystack (P1 above). Fixed in `commands.rs`, not by weakening the test; the suite was then
  re-run from the top rather than trusting the crate that happened to be rebuilt.
- **`i18n_catalog.py --check` went red with 17 dead translations** the moment the ranking learned
  `tr_in` (P2). Fixed in the extractor, and a known-answer guard was added so the next spelling cannot
  go invisible silently.
- **The guard for item 1 first failed on its own doc comment**: `assert "\"Untitled\"" not in
  operations` matched the paragraph explaining why the literal is gone. The guard learned to read code
  only (`code_only`) rather than the comment being deleted — a guard that cannot tell an explanation
  from a call would forbid explaining.
- **`Language` is re-exported privately from `i18n`**, so `use crate::i18n::Language` does not compile;
  it comes from `inkvault_core::session::Language`, where the enum is defined.
