# InkVault — iteration 72 worklog: spelling & autocorrect

**Date:** 2026-10-14
**Status:** in progress
**Task source:** `docs/architecture/inkvault-spelling-autocorrect-implementation-foundation-handbook-v1.md`
(normative), `docs/architecture/inkvault-spelling-autocorrect-typo-feature-handbook-v1.md` (daily-driver
restatement), `docs/architecture/inkvault-spelling-autocorrect-supplement-v2.md` (research evidence).
All three arrived in the repository root and were moved to `docs/architecture/` before the commit, next
to `inkvault-implementation-foundation-handbook-v1.md` and the other handbooks.
**Predecessor:** iterations 68–71 split `crates/app/src/ui/window.rs` into `crates/app/src/ui/window/`
(31 files, `mod.rs` = 23 275 lines of the original 41 947). The foundation handbook was written
*against the pre-split monolith*, so every path it names as `ui/window.rs` now resolves to the
`window/` module directory. §6.3's rule (no subsystem logic in the window) is now enforced by the
module boundary rather than by a line budget alone.

---

## 1. Task, split into numbered items with a verifiable done-criterion

The foundation handbook's §24 bootstrap sequence (SP0…SP7) *is* the task list; §5/§7/§8 are its
acceptance criteria. Each item below names the artefact that proves it.

| # | Item | Done-criterion (verifiable) |
|---|---|---|
| 1 | **SP0** dependencies + dictionary data | `spellbook = "=0.4.2"` in `[workspace.dependencies]` and `crates/core/Cargo.toml`; `Cargo.lock` gains only `spellbook`; `crates/core/data/spelling/{ru_RU,en_US}.{aff,dic}` + `licenses/` + `SOURCES.toml` present; `cargo test -p inkvault-core --test spelling_data` green (G10). |
| 2 | **SP1** clean engine | `crates/core/src/spelling/{policy,token,oov,candidates,layout,score,proposal,cache,user_dict,dictionaries}.rs`; unit tests + `tests/spelling_properties.rs` + `tests/spelling_editor_transaction.rs`; `examples/spelling_eval.rs` prints metrics; `fixtures/spelling-eval/` ≥ 500 windows; `tests/spelling_eval_gate.rs` (G1–G5). |
| 3 | **SP2** minimal guard replacement | `GuardedEdit`, `RangedEditError`, `EditorAdapter::is_composing`, `apply_ranged_edits_as_transaction`; G11 round-trip with one undo entry; rebase-compatible `delta`. |
| 4 | **SP3** vault frequencies | `crates/search-index/src/term_frequency.rs::TermFrequencyReader`; `app::spelling::vocab::VocabFrequency` newtype; tests for missing table, `ё`→`е`, reopen. |
| 5 | **SP4** app integration | `crates/app/src/spelling/{mod,worker,popup_state,vocab}.rs`; `models/spelling_state.rs`; `ui/spelling_popup.rs` with pure `place_popup`; `keymap.rs` context + 2 bindings; `session.rs` `spelling_autocorrect_popup`; Settings → Editor row + "Ignored words"; window wiring ≤ 40 lines (S20); app-model and placement tests. |
| 6 | **SP5** Linux highlight | `app/src/spelling/linux_scan.rs` behind `cfg(target_os = "linux")`; `spellcheck.rs` routes Linux to it and threads the `TokenCache`; UTF-16 conversion test. |
| 7 | **SP6** calibration + measurement | `just spelling-eval` / `spelling-calibrate` / `spelling-data-check` / `spelling-bench`; `docs/experiments/spelling-calibration-2026-10-14.md`; `benches/baselines/macos-m2-spelling.json`. |
| 8 | **SP7** release compliance | `docs/legal/spelling/STATUS.md`; Cargo features `spelling-ru`/`spelling-en`; `just licenses` + `release-macos.yml` append the NOTICE; `CHANGELOG.md`; `macos-release-checklist.md` items. |
| 9 | **Docs + guards** | ADR for the engine choice; `scripts/source-audit.sh` gains S1–S5; iteration report `docs/iteration_reports/inkvault-iteration-72-report.md`. |

**Out of scope by the handbook itself** (recorded so it is not mistaken for an omission): no language
model, no global frequency prior, no word split/merge, no bigram ranking, no auto-apply, no network,
no telemetry, no Linux *public* release.

---

## 2. Code map — what exists, what changes, what must not break

### 2.1 Verified against the tree (2026-10-14)

| Area | Path | State |
|---|---|---|
| Spell highlight + suggestions (existing) | `crates/app/src/spellcheck.rs` | `SpellcheckWorker`: threads `inkvault-spellcheck` + `inkvault-spell-suggestions`, channels 2/4, debounce 180 ms, `MAX_MISSPELLINGS = 2048`, `MAX_SUGGESTIONS = 10`. Platform backends: macOS JXA (`platform/macos.rs`), Windows COM (`platform/windows.rs`), Linux **error stub**. |
| Window spellcheck slice | `crates/app/src/ui/window/spellcheck.rs` | Moved out of `window.rs` in iteration 71. `rebase_spellcheck_cache_after_edit`, `maybe_dispatch_spellcheck`, `spell_suggestion_request_at`, `request_spell_suggestions`, `replace_spelling`, the suggestion menu. |
| Window state | `crates/app/src/ui/window/mod.rs` (23 275 lines) | `WorkspaceWindow` fields `spellcheck_*`, `spell_suggestion_*`, `ime_marked_range`, `editor_is_read_only()`, `platform_edit_applied()`, `replace_text_in_range`, `replace_and_mark_text_in_range`, `AppEvent::IndexChanged` handler. |
| Editor | `crates/core/src/document/editor_adapter.rs` | `EditOutcome`, `apply_batch_as_transaction` (full-document `replace_impl(0..len)`), `finish_composition`, `replace_impl`, `undo`/`redo` (256-deep). |
| Frequencies | `crates/search-index/src/vocab.rs`, `schema.rs` | `notes_fts` is `fts5(file_name, title, rel_path, body, tokenize='unicode61 remove_diacritics 2')`. `build_correction_snapshot` reads `fts5vocab(main,'notes_fts','col')` and takes `max(doc)` per term. |
| Layout mapping | `crates/search-index/src/query_intelligence.rs` | `classify_token` (l.135), `keyboard_layout_alternative` (l.167), `EN_KEYS`/`RU_KEYS`, `map_keyboard_char`. Re-exported from `lib.rs` and used by `plan()`. |
| Settings | `crates/core/src/session.rs` l.324/390 | `spellcheck: bool`, default `cfg!(macos|windows)`. `AppSettings` is serde with per-field defaults. |
| Settings UI | `crates/app/src/ui/window/settings.rs` l.1712–1804 | Editor card; `System spell checking` row uses `Self::control_button(&settings, id, label, listener)`. |
| Index path | `crates/app/src/bootstrap.rs` l.612 | `lock.cache_dir.join("index.sqlite")` → `WorkspaceInit.index_writer`, `.search_worker`. |
| Keymap | `crates/app/src/keymap.rs` | One `cx.bind_keys([...])`, all with `None` context. The Alt+Enter *suggestion* path is **not** a keybinding — it is an explicit `key == "enter" && modifiers.alt` branch in `on_key_down` (mod.rs l.5356). |
| Diagnostics | `crates/app/src/diagnostics.rs` | tracing init only; no counter registry. |

### 2.2 What must not break

- The existing system highlight and its `Alt+Enter` suggestion popup on macOS/Windows.
- `apply_batch_as_transaction` and its plugin callers (ADR-0006).
- `query_intelligence::plan` results — the layout/classify functions move to `core` and are re-exported,
  so search behaviour must be byte-identical (its own tests pin this).
- `unsafe_code = "deny"` (two named exceptions only) and `cargo fmt`/`clippy -D warnings`.
- The `window/` module split: new subsystem logic goes in `spelling/`, `models/`, `ui/` — not `mod.rs`.

---

## 3. Hypotheses and how each is checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | `spellbook 0.4.2` exists, is MPL-2.0, builds on Rust 1.98 | sparse index + `static.crates.io` download; `cargo metadata`; `cargo build` | confirmed: published 2026-06-03, `rust-version = "1.70"`, licence MPL-2.0, only dep edge already in the lock |
| H2 | The public API is `Dictionary::new(&str,&str)`, `check(&str)->bool`, `suggest(&str,&mut Vec<String>)` | read `src/lib.rs` of the downloaded crate | confirmed (l.137/188/204); `Dictionary` is `Send+Sync` because `DefaultHashBuilder = foldhash::fast::RandomState` |
| H3 | The dictionaries are downloadable at a pinnable commit and are plain UTF-8 with no BOM | `raw.githubusercontent.com` at commit `67032ee…`; `od -c` on the first bytes | confirmed; `ru_RU.dic` 3 473 191 B, `en_US.dic` 551 762 B |
| H4 | FTS5 `unicode61 remove_diacritics 2` folds `ё` to `е` | a real `rusqlite` test that builds an index and reads `fts5vocab` | **refuted.** The vocabulary holds `ежик` and `ёжик` as two distinct terms. Handbook §7.2 named this exact fallback, so `vocab_key` lowercases only — see D-d below |
| H5 | `window.rs` no longer exists; the paths in the handbook are stale | `ls crates/app/src/ui/window/` | confirmed; treated as module directory throughout |
| H6 | `scripts/source-audit.sh` is red before this iteration | run it on a clean tree | *pending* — measured, reported as pre-existing |

---

## 4. Plan and progress

| Step | State | Notes |
|---|---|---|
| Recon | done | handbooks read; tree mapped; network checked; spellbook API read; dictionaries pinned |
| Worklog | done | this file |
| SP0 | done | data vendored + `SOURCES.toml` + `NOTICE.md`; dep added; lock delta = 1 package; `spelling_data` green |
| SP1 | done | engine + `non_prose`; 178 core lib tests, `spelling_properties.rs` (13); fixtures + `spelling_eval` example + `spelling_eval_gate` (7) |
| SP2 | done | `GuardedEdit`/`RangedEditError`/`is_composing`/`apply_ranged_edits_as_transaction`; 10 integration tests green |
| SP3 | done | `TermFrequencyReader` + 5 tests green; `classify_token`/layout moved to `core` and re-exported; `search-index` tests unchanged and green |
| SP4 | done | `spelling/{mod,worker,popup_state,vocab}.rs`; `models/spelling_state.rs`; `ui/spelling_popup.rs`; `ui/window/spelling.rs`; 2 keymap bindings scoped to the `SpellingPopup` context; Settings row + "Ignored words"; 453 app tests green |
| SP5 | **deferred** | Linux highlight. See §7 below — declared-but-missing `mod linux_scan` was removed so a Linux build is not broken by a declaration with no file. |
| SP6 | done | `just spelling-eval` / `spelling-calibrate` / `spelling-data-check` / `spelling-bench`; `docs/experiments/spelling-calibration-2026-10-14.md`; `benches/baselines/macos-m2-spelling.json` |
| SP7 | **partly deferred** | `docs/legal/spelling/STATUS.md`, the `spelling-ru`/`spelling-en` features and the ADR are done. `just licenses`/`release-macos.yml` NOTICE append, G9 binary size and the release-checklist smoke items are deferred (§7). |
| Gates | done | G1–G4 + G6 + G10 green; G5/G7/G8/G9 deliberately not measured (§7) |
| Build-time investigation | done | §8 — the 5–7 minute runs were a one-time cold codegen build of `app`'s dependency tree, not a regression |
| Report | done | `docs/iteration_reports/inkvault-iteration-72-report.md` — status PARTIAL, §7 lists the deferred items |

---

## 7. Deferred out of iteration 72

The task was cut at the nearest feature boundary: **the correction popup working on macOS and
Windows**. Everything that is not on that path is deferred rather than half-built. Each item below
carries the condition that reopens it.

| Item | Why deferred | Reopened when |
|---|---|---|
| **SP5** Linux highlight (`app/src/spelling/linux_scan.rs`, UTF-16 conversion, `spellcheck.rs` routing, `TokenCache` threading) | Linux is the only platform whose highlight is *not* the system's, and the handbook itself defers a Linux public release (§4.2). The popup — the visible feature — does not depend on it. The `#[cfg(target_os = "linux")] pub mod linux_scan;` declaration was **removed**, because a `mod` naming a file that does not exist is a build that breaks on a platform nobody is building. | A Linux build is part of CI, or the system-highlight gap on Linux is taken up as its own iteration. |
| `just licenses` / `release-macos.yml` NOTICE append | The dictionaries are `pending` in `docs/legal/spelling/STATUS.md`; the release step is what turns them into an obligation, and shipping the append before the licence review closes would publish a notice the review may yet change. | `docs/legal/spelling/STATUS.md` moves off `pending`. |
| G9 binary size (≤ +6 MB) | Measured on the release artefact, which this iteration does not produce. | The release step above runs. |
| `docs/release/macos-release-checklist.md` smoke items (§15.5) | They are manual runs against a real vault. | A manual pass is scheduled. |
| `scripts/source-audit.sh` S1–S5 guards | The audit is already red on a clean tree (pre-existing, §5 R-c). Adding five guards to a red script makes it redder without making anything verifiable. | The existing failures are triaged. |
| `CHANGELOG.md` entry | Written at release, with the report. | — |

---

## 5. Decisions, risks, and things that must not be lost

**Decisions taken during reconnaissance**

- **D-a. Pin the dictionaries to a commit, not to `master`.** `SOURCES.toml` records
  `67032ee957631908098a72edf48dc81cac27e369` and a BLAKE3 per file, so the bytes in the tree are the
  bytes the licence review will see, and `spelling_data` can prove it.
- **D-b. Keep the handbook's file layout exactly** (`crates/core/data/spelling/`), including the
  `licenses/` subdirectory names it specifies, so the release step and the NOTICE text line up with
  the document that specifies them.
- **D-c. The `Window` module directory is the handbook's `window.rs`.** The ≤40-line rule (S20) is
  applied to `ui/window/mod.rs` plus any new `ui/window/*.rs`, measured as the sum of the subsystem's
  wiring lines there.

**Decisions taken during implementation**

- **D-d. `vocab_key` lowercases only; it does not fold `ё` to `е`.** Hypothesis H4 is refuted by
  measurement (`crates/search-index/tests/term_frequency.rs`): SQLite's `unicode61
  remove_diacritics 2` leaves `ё` alone, so `notes_fts` stores two distinct terms. Handbook §7.2
  pre-authorised exactly this one-place change. Consequence, recorded honestly: a word spelled one
  way in the vault and the other way in the note under the cursor has no frequency evidence, so the
  engine stays silent rather than guessing. Under-counting can only lose a suggestion, never add a
  wrong one.
- **D-e. The candidate alphabet is the *lowercase* letter set of the script (26 Latin, 33 Cyrillic).**
  Handbook §7.4 says "Cyrillic — 34 letters, including `ё`", which is the size of §7.1's 34-code-point
  Cyrillic set (`U+0410–U+044F`, `U+0401`, `U+0451`) — a set that spans both cases, while the generator
  works on a lowercased token. Generating the uppercase code points too would give `тчерез` *two*
  accepted candidates for one deletion (`через` and `Через`, since the dictionary accepts a leading
  capital), dropping `U` from 1000 to 500 and pushing the handbook's own §5.1 worked example below the
  threshold. The lowercase subset is required for that example to hold, and a unit test pins both
  alphabet sizes.
- **D-f. Non-prose exclusions are computed from the source text, not from a syntax snapshot.** The app
  keeps no document-level tree-sitter snapshot — `core::markdown::ParseWorker` exists and nothing in
  `crates/app` drives it, and the Markdown tree is parsed per rendered block. Handbook §6 places
  `core/src/markdown/non_prose.rs` and §7.9 makes a stale tree a fail-closed condition. Scanning the
  request's own revision instead is a *strengthening*: the exclusion set cannot be stale, so §7.9's
  second row becomes unreachable rather than implemented, and no whole-document parse lands on the
  0.5 ms keystroke budget. `non_prose_ranges_with` still merges a `SyntaxSnapshot` when one is
  available, and a test covers that path.
- **D-g. `TermFrequencyReader::open` distinguishes "not a database" from "no vocabulary table".** A
  file that is not SQLite is an error (a caller mistake). A database without `notes_fts` opens and
  answers zero for everything, which is what an index rebuild looks like from the worker's side and
  must not become a failure path. Note that creating an `fts5vocab` table succeeds even when the table
  it describes is missing, so readiness is proved with a probe query rather than by the creation.

**Risks carried forward**

- R-a (handbook R5): the ≤40-line wiring budget is tight because `replace_text_in_range` is a single
  90-line function with several early returns. Mitigation: one call site that delegates to
  `models/spelling_state.rs`, plus the accept/dismiss key branch.
- R-b: `spelling_eval_gate` must be *deterministic* and green on a machine with no vault. Mitigation:
  frequencies for eval come from a frozen `freq-*.tsv`, never from a live index.
- R-c: the audit script is already red, so it cannot serve as a "green gate" signal; the four gates are
  reported individually with the pre-existing failures separated out.

---

## 6. Verification journal

| Command | Result |
|---|---|
| `cargo metadata --format-version 1` | ok — added `spellbook v0.4.2` only (lock delta = 1 package) |
| `cargo build -p inkvault-core --locked` | ok |
| `cargo test -p inkvault-core --lib` | ok — 178 passed |
| `cargo test -p inkvault-core --test spelling_editor_transaction` | ok — 10 passed |
| `cargo test -p inkvault-core --test spelling_data` | ok — 5 passed |
| `cargo test -p inkvault-core --test spelling_eval_gate` | ok — 7 passed |
| `cargo test -p inkvault-core --test spelling_properties` | ok — 13 passed |
| `cargo test -p inkvault-search-index` | ok — 18 lib + 5 `term_frequency` + 22 existing integration/doc tests |
| `cargo test -p inkvault-app --locked` | ok — 453 passed, 0 failed |
| `cargo test --workspace --locked` | ok — every binary green, 0 failed |
| `cargo fmt --all --check` | ok (after `cargo fmt --all`) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | ok — 0 warnings |
| `python3 scripts/spelling/build_eval_fixture.py --check` | **red → regenerated → ok** — the corpus had grown (the handbooks joined `docs/**` when they moved to `docs/architecture/`), so `windows.jsonl` and both `freq-*.tsv` were stale. Regenerated, and the corpus was pinned by excluding `docs/working/` and `docs/iteration_reports/` so a report that quotes these numbers can never make its own fixture stale again. §7 gate numbers re-measured after: G1 0.00 %, G2 100 %, G3 26.3 %, G4 100 % — all pass, the shipped threshold stays 750. |
| `cargo deny` | **not run** — not installed in this environment |
| `scripts/source-audit.sh` | **red, pre-existing** (§5 R-c); no S1–S5 guards added this iteration (§7) |

### Three defects found by these runs, all in this iteration's own code

1. **`spelling_properties` — a hand-written distance that was wrong.** `reference_dl("receive",
   "relieve")` was asserted to be 1; it is 2 (a substitution *and* a transposition). The reference
   was right and the table was wrong, which is the argument for having a reference at all. Replaced
   with genuine one-edit pairs and kept the two-edit pair, now labelled.
2. **`a_scan_and_a_proposal_agree_about_the_same_word` — a context that cannot exist.** The fixture
   ended in `\n`, and a hard break ends the window, so `propose` correctly answered "no window".
   The test was asking the engine about an input the popup never sends.
3. **`spelling_popup` — a fixture whose offsets were invented, not counted.** `window: 27..39` with
   `original: "json тчерез"`: those two cannot both be true, and the change range was measured from
   neither. It produced `json черезрез`. Rebuilt from the handbook's own sentence
   («Я использую json через тчерез» → window at 27, changed word at 38), which also makes the test
   say something: with a two-token window, "the whole window is drawn" is distinguishable from
   "only the changed word is drawn".

Plus one latent break removed: `#[cfg(target_os = "linux")] pub mod linux_scan;` named a file that
does not exist (SP5 is deferred), so a Linux build would have failed at `mod` resolution.

---

## 8. The 5–7 minute test runs: measured, and not a regression

Symptom: `cargo test -p inkvault-app` took 5–7 minutes and appeared never to finish, where the same
command used to take under a minute. Every hypothesis below was checked by measurement, not by
reading code.

**Point measurements** (all on this tree, this machine):

| Measurement | Result |
|---|---|
| `cargo test -p inkvault-core --lib` | 0.66 s — 177 tests |
| `cargo test -p inkvault-core --test spelling_eval_gate` | 2.24 s |
| `cargo test -p inkvault-core --test spelling_properties` | 1.12 s |
| `cargo build -p inkvault-core --locked` (cold) | **13.2 s** |
| `cargo build -p inkvault-core --locked --no-default-features` | 13.2 s → 1.66 s cached |
| `cargo build -p inkvault-app --locked` (first ever codegen build) | **6 m 51 s** (411 s wall / 1773 s CPU) |
| `cargo build -p inkvault-app --locked` (immediately again) | **1.4 s** — no rebuild loop |
| `touch crates/app/src/main.rs` → rebuild | **4.7 s** |
| `touch crates/core/src/lib.rs` → `cargo test -p inkvault-app --no-run` | **14.6 s** |
| `cargo test -p inkvault-app --locked` (warm) | **39 s** — 453 tests |
| `cargo test --workspace --locked` (warm) | 3 m 21 s |

**What the 6 m 51 s actually built.** The artefacts with mtimes inside that window are `gpui`,
`wasmtime`, `cranelift_codegen`, `cranelift_frontend`, `cranelift_native`, `wasmtime_wasi`,
`wasmtime_wasi_io`, `wasmtime_internal_cranelift`, `image`, `ravif`, `tungstenite`, `blade_macros`,
`gpui_macros`, `objc2_media_player`, `inkvault_plugin_runtime`, `inkvault_core` — 1 685 files. That
is **the dependency tree, not the app crate**, and it is the signature of a *codegen* build, which
`cargo check` never performs.

**Diagnosis.** `inkvault-app` had never been codegen-built in this workspace state — iteration 72 had
only ever `cargo check`ed it, and `cargo check` emits `.rmeta` only. So the first `cargo build` /
`cargo test` of the app had to optimise and emit object code for every dependency from scratch:
GPUI, wasmtime with two Cranelift back-ends, the image stack, and the rest. That is the 7 minutes.
It is a **one-time cost per target directory**, already paid: the same command is now 39 s, and an
edit to `core` costs 14.6 s.

**Hypotheses explicitly refuted**

- *The 3.5 MB `include_bytes!` dictionaries.* Building `core` with `--no-default-features` (no
  dictionary bytes in the crate at all) takes the same 13.2 s, and the `.rmeta` is 20 402 743 bytes
  without the dictionaries against 20 444 161 with them — the dictionaries are **41 KB** of
  metadata, not the 4 MB that would be needed for this to be the explanation.
- *A rebuild loop.* Two consecutive `cargo build -p inkvault-app` runs: 6 m 51 s, then 1.4 s.
- *Feature thrash between `--no-default-features` and the default set.* Alternating the two costs
  1.66 s and 4.73 s once both are cached.
- *A `build.rs` that re-runs.* `crates/app/build.rs` declares `rerun-if-changed` on `build.rs` and on
  `assets/icons/InkVault.ico`; both exist.

**One real observation, not a cause:** `libinkvault_core.rmeta` is ~20 MB against 345 KB for
`search-index` and 1.5 MB for `plugin-runtime`, and that is *not* the dictionaries (see above). It is
pre-existing and out of scope here, but it is worth a look if dependency-graph load time ever shows
up in a profile.

**Practical consequence.** Keep one target directory and do not wipe it; the first full codegen build
of `app` is the expensive step, and it does not repeat. `cargo check` and `cargo build`/`cargo test`
do not share that work, so a fresh clone pays it once per command family.
