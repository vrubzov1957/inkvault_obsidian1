# Working document: iteration 118 — the diff thumb, clean no-ops, longer rules, math edges, path copy and per-vault file views

> Document status: in progress
> Started: 2026-12-04 · Last updated: 2026-12-04
> This is the iteration's memory. After context compaction, re-read it in full and compare it with
> `git status`. It must describe the real state of the working tree, not intentions.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1 | The Markdown cleanup preview scrollbar must show the real position from the first frame; its thumb must not start near full height, jump down and shrink as rows are scrolled in | The diff list is reset with a uniform 17 px row-height hint, so GPUI's scrollbar extent describes the whole file before any off-screen row is measured | done | `TRANSFORM_PREVIEW_ROW_HINT_PX`; `reset_with_uniform_height` in `apply_plugin_result` |
| 2 | Applying a cleanup preview of an already-clean file must not answer "no source change" after highlighting changes | A no-op edit is dropped before the plan is coalesced, so the preview shows no rows and Apply cannot be reached with edits that rebuild the source; the reported two trailing hard-break spaces produce zero edits | done | `canonicalize_edits(source, edits)` no-op filter; `an_already_clean_hard_break_produces_no_edits`; repro over `tmp/проксифайр-чатгпт1-20261127.md` |
| 3 | A typeset inline formula must not leave a pixel or two of its LaTeX source at the edges (e.g. a corner of `\` and the red spell wave) | The source cover is wider than the measured run by a line-scaled 1–3 px on each side and keeps the row's vertical band | done | `inline_formula_mask_bleed`, `inline_formula_mask_bounds`, `the_formula_cover_bleeds_past_the_measured_run_without_growing_vertically` |
| 4 | A line of four or more dashes (`----`) must render as a horizontal rule like three; the cleanup must unify thematic break spellings | One shared `is_thematic_break` accepts any run of 3+ `-`/`*`/`_` with spaces; `is_rule`, the separator command, the paragraph join and the minimap all use it; the cleanup rewrites the marker run to `---` | done | `markdown::is_thematic_break`; `thematic_break_canonical_edit`; `thematic_breaks_are_unified_to_three_dashes`; `a_thematic_break_accepts_any_run_of_three_or_more_markers` |
| 5 | The tab context menu must copy the note's relative path | A tab menu row "Copy relative path" copies the tab's file path through the same helper as the tree row; a tab with no file dims the row | done | `context-tab-copy-relative-path` in `overlays.rs` |
| 6 | The file-tree context menu must offer "Copy relative path" for a folder too | The copy row is outside the file-only group; the insert row stays file-only | done | `context-copy-relative-path` placement in `overlays.rs` |
| 7 | With text selected, pressing `*` or `_` must toggle emphasis instead of replacing the selection | Both marker keys, read from `key_char` or `key`, call the existing selection toggle in Markdown documents; plain/code documents keep ordinary input | done | key handler in `mod.rs`; core selection toggle test extended for `_` |
| 8 | Investigate and, if cheap, remember tree-vs-flat file view per vault behind a setting | Default off keeps the previous app-wide behaviour; on, a vault's `VaultSession` stores its own bool and the window opens on it; switching the option adopts/copies the current view | done | `AppSettings::remember_sidebar_view_per_vault`; `VaultSession::sidebar_flat_files`; `preferred_sidebar_flat_files`; Settings row |

## 2. Initial repository state

- Branch `main`, HEAD `edbcebb` (“feat(app+core+markdown-cleanup+i18n+build+docs+audit): undo keeps the decoration caches, and a code block pans as one block (iteration 117)”).
- `git status --porcelain`: empty. Stash: empty.
- Manifest iteration 117; toolchain pinned at `1.99.1`; every cargo call goes through `scripts/cargo_toolchain.sh`; recipes in `Justfile` (`just check-compile`, `just fmt-check`, `just clippy`, `just test`, `just audit-source`).
- Recon: Rust workspace with `crates/app`, `crates/core`, `crates/markdown-cleanup`, `crates/plugin-runtime`, `crates/search-index`.
- The supplied example `tmp/проксифайр-чатгпт1-20261127.md` (1022 lines, two 72-dash rules) was used as a live reproduction corpus.

## 3. Code map

| File / module | Responsibility | What to change | What to verify |
|---|---|---|---|
| `crates/app/src/ui/window/plugins.rs` | Transform preview and apply | Seed the diff list with a uniform row height | app tests / compile |
| `crates/app/src/ui/window/mod.rs` | Window state, scrollbars, key handling, sidebar view | Row-height constant; `*`/`_` handler; per-vault preferred view and remember | app tests |
| `crates/markdown-cleanup/src/lib.rs` | Cleanup rules and edit canonicalisation | Drop no-op edits; canonicalise `Event::Rule` marker runs to `---` | crate tests; example over the supplied file |
| `crates/core/src/markdown/projection.rs` | One shared Markdown line rule | `is_thematic_break` (3+ markers, spaces) | core test |
| `crates/core/src/display_map/builder.rs`, `crates/core/src/document/editor_adapter.rs` | Display map and separator command | Use the shared rule instead of private copies | core tests |
| `crates/app/src/ui/editor_block.rs`, `crates/app/src/minimap/worker.rs` | Rule row and minimap | Render any 3+ marker run as a rule | app tests |
| `crates/app/src/ui/window/inline_math.rs` | Inline formula cover | Bleed the cover horizontally | unit test |
| `crates/app/src/ui/window/overlays.rs` | Context menus | Tab copy path; folder copy path | manual/compile |
| `crates/core/src/session.rs` | Persisted settings and sessions | Per-vault view field + opt-in setting | serde default tests |
| `crates/app/src/ui/window/settings.rs` | Settings UI and apply | New row and adoption/copy behaviour | compile |
| `crates/app/assets/locales/ru.json` | Russian catalog | Two new message ids | i18n coverage |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | The diff scrollbar lies because `ListState` measures only painted/overdrawn rows, so `max_offset_for_scrollbar` starts small and grows while scrolling | GPUI `ListState::new` + `ListMeasuringBehavior::Visible`; the preview never called `measure_all` or a uniform hint | confirmed in GPUI source | confirmed; seed with a uniform row hint |
| H2 | The cleanup highlights unchanged bytes because a rule emits an edit whose replacement equals the source slice (the two-space hard break), and `apply_batch_as_transaction` correctly reports `Ok(None)` | Repro example printed two edits on the supplied file, both `"  " -> "  "` and `changed=false` | confirmed by execution | confirmed; drop no-ops in `canonicalize_edits` |
| H3 | The formula cover stops on glyph advances while ink (and the spell wave) can reach past them | `inline_math_overlay` covered exactly `rect.size.width` from `range_row_rects` | confirmed in code | confirmed; add bounded horizontal bleed |
| H4 | `is_rule` tests only the exact `---`/`***`/`___` strings although the paragraph join already accepts 3+ markers | `editor_block::prepare` used `matches!(trimmed, …)`; `reading_thematic_break` used 3+ | confirmed in code | confirmed; share one rule |
| H5 | Only Shift+8 is intercepted with a selection; `_` falls through to text input | the key handler checked only `*` | confirmed in code | confirmed; accept both markers |
| H6 | The file view is persisted in `AppSettings` only, so all vaults share it | `sidebar_flat_files` is only in `AppSettings`; `VaultSession` has no such field | confirmed in code | confirmed; add an opt-in per-vault field |

## 5. Work plan

- [x] Step 1 — worklog, code map and hypotheses.
- [x] Step 2 — cleanup no-op filter and thematic-break unification.
- [x] Step 3 — shared thematic-break rule in core, row renderer, minimap and separator.
- [x] Step 4 — transform-preview uniform row hint.
- [x] Step 5 — formula cover bleed.
- [x] Step 6 — tab and folder relative-path copy.
- [x] Step 7 — `*`/`_` selection emphasis.
- [x] Step 8 — per-vault file view setting.
- [x] Step 9 — localization entries.
- [ ] Step 10 — gates, report, ADRs, CHANGELOG, memory.

Markers: `[ ]` not started · `[~]` partial (state what remains) · `[x]` done

## 6. Decisions, risks, must-not-break

- Decision: the preview's scrollbar is fixed with GPUI's `reset_with_uniform_height`, not `measure_all`; measuring every row of a large complete-file diff would stall the first paint. Measured rows replace the hint as they appear.
- Decision: no-op edits are dropped at the cleanup boundary (`canonicalize_edits`) rather than in the preview, so the plugin's summary and the plan agree. The host apply path already answers honestly when a plan really changes nothing.
- Decision: thematic break recognition lives once in `markdown::is_thematic_break`; the app and the core separator use it. The cleanup has its own copy only because the plugin crate is independent of core, and it is tested for the same spellings.
- Decision: the cleanup unifies every CommonMark break spelling to `---` in both modes, matching the existing marker normalisation (MD004). It edits only the marker run so indentation, blockquote prefix and trailing whitespace remain other rules' business.
- Decision: the formula cover bleeds only horizontally; growing the vertical band would paint over the neighbouring row's descenders.
- Decision: the per-vault view is opt-in and additive. Off is byte-identical behaviour to iteration 117; on, the vault session is authoritative and the app-wide value is the fallback for a vault with no stored choice.
- Risk: a uniform row hint under-counts a diff full of soft-wrapped rows until those rows are painted; the thumb then converges downward. That is bounded and far smaller than the reported near-full-height start.
- Risk: a 2 px horizontal bleed can touch the side bearing of an adjacent glyph. The bleed is capped at 3 px and is smaller than the side bearing of ordinary body type; the alternative leaves the reported source corners visible.
- Must not break: hard-break preservation (ADR-0260), cleanup idempotence, plugin preview apply/cancel, formula caret reveal, table-cell formulas, code/plain-text literal `*`, and the app-wide flat/tree fallback.

## 7. Open questions

- Question: does the reader want `**`/`__` typed with a selection to set bold in one gesture? → The single-key handler can only name one marker; bold remains the existing `Cmd+B` action, and the two single markers now toggle emphasis. Recorded in the report.
- Question: should the cleanup rewrite `***`/`___` rules to `---`? → yes, because item 4 asks for one spelling and the renderer already treats them as one rule; pinned by a test.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-12-04 | `scripts/run-python.sh …/repo_recon.py .` | passed | clean tree, HEAD `edbcebb`, iteration 117 |
| 2026-12-04 | `cargo run --example repro -p inkvault-markdown-cleanup` | reproduced | `Normalize` on the supplied file: 2 edits, both no-ops, `changed=false` |
| 2026-12-04 | same command after the fix | passed | `Normalize`: 2 real rule edits, 0 no-ops, `changed=true` |
| 2026-12-04 | `just fmt` / `just fmt-check` | passed | — |
| 2026-12-04 | `just check-compile` | passed | 4m51s cold rebuild |
| 2026-12-04 | `cargo test -p inkvault-markdown-cleanup --locked` | passed | 36 tests; one old test updated from “breaks stay byte-identical” |
| 2026-12-04 | `cargo test -p inkvault-core --lib thematic_break` | passed | 3 tests |
| 2026-12-04 | `cargo test -p inkvault-core --test editor_properties underscore_wrap` | passed | 1 test |
| 2026-12-04 | `cargo test -p inkvault-core --lib per_vault_file_view` | passed | 1 test |
| 2026-12-04 | `cargo test -p inkvault-app the_formula_cover_bleeds` | passed | 1 test |
| 2026-12-04 | `cargo test -p inkvault-app a_rule_longer_than_three` | passed | 1 test |
| 2026-12-04 | `just audit-source` | passed | `SUMMARY: PASS=1027 FAIL=0` |
| 2026-12-04 | `scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1008 message ids |
| 2026-12-04 | `scripts/project_version.py --check` | passed | `0.1.0-118` |
| 2026-12-04 | `just test` | passed | full workspace: 1444 passed, 0 failed, 2 ignored; log `tmp/iter118-test.log` |
| 2026-12-04 | `just clippy` | passed | `-D warnings`; 18.45s; only the pre-existing `block 0.1.6` note |

## 9. Step log

- 2026-12-04 — recon complete; code map and six hypotheses recorded.
- 2026-12-04 — cleanup no-op and rule spelling fixed; shared `is_thematic_break` wired into the display map, separator, row renderer and minimap.
- 2026-12-04 — transform preview hint, formula bleed, both copy-path rows, `_` emphasis key and the opt-in per-vault view implemented.
- 2026-12-04 — Russian catalog entries added; gates started.

## 10. Implementation notes worth keeping

- `canonicalize_edits` now needs the source: the no-op test compares `source[range]` with the replacement. It runs before `coalesce_edit_batches`, so a no-op can never become part of a transport batch.
- `Event::Rule` must appear twice in the cleanup's event match: one guarded arm collects the normalisation, and one unguarded arm keeps the match exhaustive.
- `is_thematic_break` trims first; it accepts `- - -`, `----`, `***` and `___`, and rejects mixed markers and a marker followed by text.
- The transform diff row's own `min_h` is `17/16 rem`, so `17.0 * ui_zoom` is the same height the first measured row reports at the baseline interface size.
- The formula cover's bleed is derived from the line height and clamped to 1–3 px; the vertical band is untouched.
- `preferred_sidebar_flat_files` is the single read rule; construction, detour return and settings adoption all use it. `remember_sidebar_file_view` writes the session when the option is on and the app-wide flag otherwise.
