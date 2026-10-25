# Iteration 96 report — a created note is named in the reader's language, a code block is never autocorrected, the find bar and the editor header explain themselves, and the palette speaks Russian

**Date:** 2026-10-25
**Baseline:** `3e50a41` (iteration 95). The worktree started clean (`git status` empty); everything below
is uncommitted.
**Status: SUCCESS** — all four reader items are implemented and every native gate is green. Three
claims cannot be proven on this host and are recorded as **manual checks for the reader**: the filename
a note actually gets in a Russian interface, the absence of an autocorrection inside a fenced block
while typing, and the *appearance* of the new tooltips. Each needs a running window; everything else is
pinned by a test, a source guard, or a measurement (§2).

## 1. What the reader asked for, and what happened

| # | Reader item | Outcome |
|---|---|---|
| 1a | A new file must be named in the interface's language | Fixed. The name was produced in the **wrong place**: `crates/core/src/vault/operations.rs` called `create_unique(&dir, "Untitled", ".md", false)`, while the rename prompt for the same file already offered `tr("Untitled")` — two spellings of one idea, one of them English. Both creation entry points now take `stem: &str`, and the app resolves `tr("Untitled")` before the work leaves the UI thread. The core keeps `Language` (it is persisted) but holds no interface text. (ADR-0186) |
| 1b | The same for a new folder | Done. `create_folder` takes the stem too, and the app passes `tr("New Folder")`. |
| 1c | The duplicate-name numbering must keep working on the localized base | Preserved and now pinned: the rule lives in `create_unique` and was never the problem, so `Без названия.md` → `Без названия 2.md` still happens. A new test creates two notes from the Russian base and a folder from `Новая папка`, and refuses an empty or path-shaped stem. |
| 1d | A new external mirror's display name | Done. `create_unsourced_mirror` / `create_unsourced_mirror_entry` take `display_name: &str`; the `UNTITLED_DISPLAY_NAME` fallback is gone from both, so a tab created in Russian and the row that later represents it cannot disagree about what it is called. |
| 2 | No spelling autocorrection inside a code block | Fixed. Three consumers read one list — the red wave, the right-click menu and the autocorrect plan (ADR-0090) — and each asked a different question: the paint dropped `TextStyleId::Code` runs, the menu asked nothing at all, and the plan gated on the **whole document** being code. A fenced block in a `.md` note was therefore corrected and not underlined, exactly as the reader described. The pass now adopts prose only: one filter at the single point where a result becomes the window's answer, so the three surfaces cannot disagree. (ADR-0187) |
| 3a | Tooltips on the find bar | Done. Case, whole word, regex, `Find`, next, previous, toggle-replace, close, `Replace`, replace-next, replace-previous and `All`. The tip is a parameter of the two existing control closures rather than a `.tooltip` added at twelve call sites, and it uses the status bar's own `ControlTooltip`. |
| 3b | Tooltips on the editor header's right cluster | Done. Page up / page down (naming the `Shift` gesture, which nothing on screen mentioned), previous file / next file (naming the *file*, not the direction), file history, the `⋯` menu, and editor focus mode. The tip is attached whether or not the control is enabled: a dimmed control's tip is where the reader learns what it would do. |
| 4a | The listed Settings strings | Done. `Profile`'s and `Ignored words`' descriptions, the automatic-commit sentence with its `Last commit: …` clause, `PLUGINS`, and `Settings — <section>` in both the settings window and the overlay. |
| 4b | The palette's own chrome | Done. The three placeholders, the `↑↓ select · Enter open · Tab narrow` hint, and the four keyboard-layout correction sentences. |
| 4c | The palette's command titles and keywords | Done, and this was the hard one: the nine commands live in a `const` table, and a `const` cannot hold a message id. Each label is now translated arm by arm where the row is built, and the search haystack carries **both** languages — so `создать папку` reaches `New folder` and `vault manager` still reaches it in a Russian interface. (ADR-0188) |
| 4d | The Read Aloud status tooltip | Done. Two whole sentences plus the nameless fallback, not one template with a `{verb}` slot: Russian agrees the two verbs with the file name differently, so a slot in the middle would produce a sentence no translator can make correct. |
| 4e | `ru.json` covers everything new | Done. **600 → 656** entries, 56 added, none removed, none altered; `--check` and `--coverage` both green. |

## 2. Evidence and measurements

- **Item 1 was a placement defect, and the placement is what made it invisible.** The core *has*
  `Language` (the preference is persisted there), which is exactly why a hardcoded stem looked
  reasonable: the crate that knows the language produced the name. But knowing which language is
  active is not the same as holding its text, and the interface's word for "a note with no name yet"
  belongs to the interface. The tell was already in the tree: `default_rename_stem` used
  `tr("Untitled")` for the *same file*, one function away. Reading the two call paths side by side was
  the whole diagnosis.
- **The numbering rule needed no change, and that is the point.** `create_unique` appends ` 2`, ` 3` …
  to whatever base it is handed; it never cared what the base said. The only thing that had to move was
  the base, which is why the fix is four signatures and one call site rather than a new mechanism.
- **Item 2 is three surfaces with three different gates, and only the paint was right.** The wave is
  dropped for a `Code` run at paint time; `spell_suggestion_request_at` searched `spellcheck_ranges`
  with no prose check; `system_plan_from` gated on `is_code()` for the *document*, which is false for
  every markdown note that contains a fence. Filtering at adoption fixes all three at once, because all
  three read `self.spellcheck_ranges`.
- **The filter reuses a cache that already existed.** `spelling_exclusions_for` is the popup menu's
  per-revision non-prose set, already paid for on the typing path, so the new gate adds no scan to the
  keystroke. `ranges_outside_exclusions` is a pure function over two range lists, so it is tested
  without a window: a word inside a block is dropped, a word in prose beside it survives, and a word
  the checker split across the block edge is dropped too — a correction there rewrites code.
- **A test I did not write caught a defect I did write.** The first version of the bilingual haystack
  concatenated five parts unconditionally. In the source language every translation *is* the message
  id, so every word entered the search text twice — and a *subsequence* search over a doubled string is
  twice as permissive. `zzzzzz` reached the focus command through `zen … maximize … zoom`, counted
  twice, and `unrelated_commands_are_filtered` — a test that predates this iteration — went red. The
  fix adds a part only when no earlier part equals it, which restores the invariant worth stating: **in
  the source language the haystack is exactly what it was before translations existed.** Both halves are
  now pinned (`the_source_language_haystack_is_not_counted_twice`), including the tell that three `z`s
  were always reachable and six were not.
- **The i18n extractor went blind the moment the lookup gained a spelling.** Teaching the palette to
  read a *named* language (`tr_in(language, …)`, so a ranking test can use Russian without switching the
  interface for the whole binary) made 17 ids invisible to `scripts/i18n_catalog.py`, which then reported
  them as dead translations. The pattern now covers all three spellings of a lookup, and the computed-id
  check is a second pattern rather than an optional skip in the first: one pattern cannot tell "the
  first argument was skipped, so the next thing is the id" from "there was no first argument", and the
  ambiguous version reported every legitimate `tr_in(language, "…")` as a computed id. The guard is a
  known-answer probe over synthetic snippets, for the reason iteration 95 wrote down.
- **The catalog edit is byte-identical in form.** `ru.json` is written as
  `json.dumps(…, ensure_ascii=False, indent=2, sort_keys=True)` plus a trailing newline; a round-trip was
  verified *before* editing, so the 56 new entries are the only change in the diff.
- **The Russian for the Read Aloud tip was rewritten once.** `Чтение вслух читает «X»` is grammatical
  and tautological; it now reads `Идёт чтение вслух: «X»`. Worth recording because it is the class of
  defect a coverage figure cannot see: the key was present, the sentence was wrong.

## 3. Changed and new files

**New**

- `docs/adr/0186-iteration-96-a-created-items-name-arrives-from-the-caller.md`
- `docs/adr/0187-iteration-96-the-spelling-pass-adopts-prose-only.md`
- `docs/adr/0188-iteration-96-a-const-table-holds-message-ids.md`
- `docs/working/inkvault-iteration-96-worklog.md`, this report.

**Changed — item 1**

- `crates/core/src/vault/operations.rs` — `create_note` / `create_folder` take `stem: &str`; the
  hardcoded literals are gone, and a doc comment records why the name is an argument.
- `crates/core/src/external_workspace.rs` — `create_unsourced_mirror(.., display_name)` and
  `create_unsourced_mirror_entry(.., display_name)`; three internal tests updated.
- `crates/core/tests/vault_integration.rs` — existing create tests pass a stem; one new test for the
  localized base, the `2` suffix, the folder base, and two refused stems.
- `crates/app/src/ui/window/mod.rs` — `spawn_create_with_parent` resolves both names before
  `thread::spawn` and moves them in; the refresh-failure sentence and the two "creating…" notices are
  messages.

**Changed — item 2**

- `crates/app/src/spelling/popup_state.rs` — `ranges_outside_exclusions`, two tests.
- `crates/app/src/ui/window/spellcheck.rs` — `prose_only_spellcheck_ranges`; both adoption branches
  (stale-revision and fresh) go through it.
- `crates/app/src/ui/window/spelling.rs` — `spelling_exclusions_for` is `pub(super)`, with a note that
  the per-revision cache is now shared.

**Changed — item 3**

- `crates/app/src/ui/window/find.rs` — `render_find_panel` gains a `tip` closure; both control builders
  take a tip; twelve controls tipped; `All` goes through the catalogue.
- `crates/app/src/ui/window/mod.rs` — `page_control`, `history_button`, `render_document_more_control`,
  `render_editor_focus_control`.
- `crates/app/src/ui/window/git.rs` — the `git-history-toggle` tip.

**Changed — item 4**

- `crates/app/assets/locales/ru.json` — 600 → 656 entries.
- `crates/app/src/spotlight/commands.rs` — `localized_title(language)` / `localized_keywords(language)`
  (arm by arm), `ranked_in`, the deduplicated bilingual haystack, three tests.
- `crates/app/src/ui/window/mod.rs` — the palette rows pass the active language; the three placeholders,
  the hint, the four correction-strip sentences, `PLUGINS` and `Settings — {section}`.
- `crates/app/src/ui/window/settings.rs` — two row descriptions, the automatic-commit sentence and its
  last-commit clause, `PLUGINS`, the header.
- `crates/app/src/ui/window/read_aloud.rs` — the status tooltip as two sentences plus a fallback.
- `scripts/i18n_catalog.py` — `TR_LITERAL` covers `tr_in`; `TR_IN_ANY` is the computed-id check for it.
- `scripts/source-audit.sh` — five new guards for this iteration (below), and the iteration-91
  last-commit guard re-pinned.
- `CHANGELOG.md`, `docs/adr/README.md`.

## 4. Important decisions

- **D1 — a created item's name arrives from the caller** (ADR-0186). The alternative was a `Language`
  argument to the core's create functions, which would put an interface vocabulary inside the crate
  that is supposed to have none: the core would need a table of "a note with no name yet" per language,
  and that table is a catalog. A parameter keeps the translation where the translations already are.
- **D2 — the spelling pass adopts prose only** (ADR-0187). Filtering at the plan would have left the
  right-click menu offering corrections inside code; filtering at paint is what produced the report.
  One gate at adoption is the only placement that makes all three surfaces agree by construction.
- **D3 — a `const` table holds message ids, and a label is translated where it is drawn** (ADR-0188).
  The nine commands stay a `const` (they are compile-time data with a shortcut and an action), and the
  translation happens per arm at the row. The consequence is that the search haystack carries both
  languages, which is why the ranking needed a language parameter and a deduplicated haystack.
- **D4 — the ranking's language is a parameter, not the global** (ADR-0188). Same reason `tr_in` exists:
  the property worth testing is "a Russian query reaches a command", and a test that set the
  process-wide language would race every other test in the binary.
- **D5 — the extractor learns a third spelling rather than the source avoiding it** (ADR-0188, §2). The
  alternative was to keep `tr` everywhere and lose the ability to rank in a named language; a script
  that only understands the spellings it was written for is a script that reports 100 % coverage while a
  label goes untranslated.

## 5. Checks

| Command | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo check -p inkvault-core -p inkvault-app --all-targets --locked` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 27 test binaries, **1145 tests, 0 failures** |
| `bash scripts/source-audit.sh` | **PASS=967 FAIL=0** (962 before this iteration's five guards) |
| `python3 scripts/i18n_catalog.py --check` | `ok: 656 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --coverage` | `ok: every catalog covers all 656 message ids` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK: no apostrophe closes a guard body early` |
| `cargo deny` | **not-run** — not installed on this host |
| plugin gates (`plugins/read-aloud`, `plugins/markdown-cleanup`) | **not-run** — no file in either plugin changed this iteration |

One guard was re-pinned because the *call shape* changed, not the invariant: the iteration-91
last-commit guard asserted `format!("Last commit: {}.", …)`, and the date is now a slot inside a
translated sentence. It pins `Some(tr_args(` + `"Last commit: {date}."` + the exact argument list.

Five new guards, all structural, because each of the three defects this iteration fixes is invisible in
the source language:

1. **a created item is named by its caller, not by the core** — both signatures take `stem`, both call
   `create_unique` with it, the two literals are gone from the file's *code* (comments excluded: the doc
   comment that explains the defect names the old literal), the mirror's display name is a parameter,
   and the app resolves both names before `thread::spawn`. Plus the core test that pins the localized
   base and its ` 2` suffix.
2. **the spelling pass adopts prose only, through both branches** — exactly two adoption sites, the
   stale branch still stores its rebased list, and the helper reads the per-revision cache instead of
   scanning the note.
3. **every glyph control explains itself in the reader language** — every `square_control` and
   `option_button` argument is a `tr(…)`, the set of control ids is pinned (so a new control cannot slip
   in untipped), and each of the four header builders contains both `.tooltip(` and its translated tip.
4. **the ranking takes its language and counts no part twice** — the dedup shape, no arm back on the
   active language, and known-answer probes for the extractor's three spellings including the
   computed-id refusal.
5. **the decision records, worklog and report are bundled** — the three ADRs, their index entries, the
   changelog heading, the worklog and this report.

Every guard was **mutation-probed before it was accepted**, one mutation at a time, with a backup and a
restore, never while an audit ran:

| Mutation | Guard | Message it produced |
|---|---|---|
| `tr("New Folder")` → `"New Folder"` in the create path | 1 | *the new folder is not named in the reader language* |
| a second `"Untitled"` literal added to `create_note`'s body | 1 | *the core still spells a name in English* |
| the fresh adoption branch stores `result.ranges` directly | 2 | *a result can be adopted without passing the prose filter: 1 adoption sites, expected 2* |
| `tr("Match case")` → `"Match case"` in the find bar | 3 | *find-case is tipped with a literal: "Match case",* |
| the haystack dedup replaced with `if true` | 4 | *the haystack counts a part twice again, which is how zzzzzz reached a command* |

Each mutation turned exactly its own guard red with its own message, every file was restored
byte-identical (sha256 before and after), and all four guards were green again afterwards.

## 6. Build, run and manual verification

- No dependency was added. The tooltip is the framework's own, the filter is a range comparison, and the
  ranking change is a `Vec` join.
- **Manual checks the reader should do** (each needs a running window, which is why they are here and
  not in a test):
  1. **Item 1, in Russian.** `Cmd+N` twice in one folder: the sidebar should show `Без названия` and
     `Без названия 2`, and `Cmd+Shift+N` should offer `Новая папка`. Then open a new external folder as
     a mirror: its tab should read `Без названия`.
  2. **Item 2, while typing.** Type a misspelled word inside a fenced block, then press space: nothing
     should change. Right-click it: no correction entry. Type the same word in prose above the fence:
     the wave appears and the correction fires on the boundary.
  3. **Item 3, the tips.** Hover every control in the find bar and every icon in the header's right
     cluster; each should name what it does, in Russian, including the two dimmed page controls when no
     file is open.
  4. **Item 4, the palette.** `Cmd+P` and type `папку`: `Новая папка` should be the first row. Type
     `vault manager`: the same command should still appear. Check the placeholder and the
     `↑↓ выбор · Enter открыть · Tab сузить` hint.
  5. **Item 4, the layout risk.** `Показать/скрыть боковую панель` is the longest new title; check that
     the palette row and the find bar's `Все` button do not clip or reflow at the smallest zoom.

## 7. What was not done, and the limits of what was

- **The localized filename is not proven end to end.** The core test proves that a localized base is
  numbered and written; the app test suite runs in English, so "the file on disk is `Без названия.md`"
  is a manual check. The structural guard (the app passes `tr("Untitled")`, before the thread spawn) is
  what makes it safe in the meantime.
- **The autocorrect suppression is proven at the filter, not at the keyboard.** `ranges_outside_exclusions`
  is tested, both adoption branches are guarded, and the three surfaces read one list — but no test
  drives `NSSpellChecker` and a live editor together. A platform pass cannot be faked without faking the
  thing under test.
- **The tooltips are asserted as calls, not as pixels.** A guard can say every control has a translated
  tip; it cannot say the tip is legible, correctly positioned, or does not cover the control it
  describes. That is a screenshot, which is the reader's.
- **No guard says "every user-visible string goes through `tr`."** Unchanged from iterations 94–95, and
  for the same reason: deciding that from source text means classifying literals, and a guard that needs
  weekly exceptions gets weakened instead of fixed. What is guarded is the layer's contract, the
  catalogs' honesty, the extractor's fidelity, and — new this iteration — the *shape* of the three call
  sites where a translation is easy to forget: creation, adoption, and a `const` table.
- **`cargo deny` was not run** (not installed), and the two plugin crates were not re-tested because no
  file in them changed. Both are reported as `not-run`, not as passing.
- **The Russian copy is one translator's reading.** `Показать/скрыть …` is the app's existing convention
  for a toggle and was reused rather than reinvented; `Идёт чтение вслух` replaced a tautology. A second
  Russian speaker should review the 56 new strings before they are considered final.

## 8. What the next iteration should know

- **A name a reader can see is not the core's to produce.** `Language` living in `core` makes it
  tempting: the crate knows *which* language is active and still cannot spell a word in it. If a future
  path needs a default name — a template, an import, a paste-as-note — it takes it as a parameter.
- **`spellcheck_ranges` is the single list three surfaces read.** Any new consumer (a "review spelling"
  panel, a statistics count) must read that field, not the platform's raw result, or it will see words
  inside code that nothing else can see.
- **A subsequence search makes a longer haystack strictly more permissive.** Any future addition to the
  ranking (a description line, a shortcut, a category) has to be deduplicated the same way, or a
  nonsense query starts matching. The invariant to keep is "in the source language the haystack is
  unchanged", and `the_source_language_haystack_is_not_counted_twice` is what holds it.
- **`tr_in` is a first-class call site now.** The extractor sees it, the computed-id check covers it, and
  a new spelling (`tr_n`, a plural helper) will be invisible until both patterns learn it — the symptom
  is 17 dead translations, not a build failure.
- **The find bar's controls are closures with a tip parameter.** Adding a thirteenth control means
  passing a `tr(…)`; the guard pins the id set, so a new one fails the audit until it is tipped *and*
  added to the expected list — which is deliberate, because "the set changed" is a decision, not an
  accident.
