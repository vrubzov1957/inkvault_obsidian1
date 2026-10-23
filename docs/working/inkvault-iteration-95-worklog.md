# Iteration 95 worklog — one vault, one process; exact phrases in the palette; a neutral Horizon Bright; the last English strings

**Date:** 2026-10-23
**Baseline:** `b5e7510` (iteration 94 follow-up). The worktree started clean (`git status` empty).
**Status:** complete — every item in §0 is implemented and every gate in §5 is green. The verdict,
the evidence and the limits are in `docs/iteration_reports/inkvault-iteration-95-report.md`.

## 0. The task, split into checkable items

| # | Item | Done when |
|---|---|---|
| 1a | A second process must not be able to write a vault's shared state | `ensure_metadata` (a write) runs **after** the instance lock in every bootstrap path; a lock conflict is a typed error, and the refused process writes nothing (no metadata, no session, no index) |
| 1b | The landing screen says the vault is open elsewhere and offers to switch | A busy vault opened from the landing shows a dedicated banner with a **Switch to that window** button; the button activates the owning process's window and the landing closes |
| 1c | The vault list shows which vaults are open elsewhere | A recent-vault row whose lock is held by another process is marked, and clicking it offers the switch instead of a raw error |
| 1d | Several processes, each with a different vault, still work | The lock stays per-vault; nothing becomes process-global except the activation endpoint. Manual check: two `just dev` runs on two vaults |
| 2a | `Cmd+P` opens a file in a new tab when the active tab is locked | Selecting a path or content row while the active tab is locked opens a **new** tab instead of refusing; with no tabs at all the same path is taken |
| 2b | A leading `/` searches the rest of the query as one exact phrase | `/foo bar` sends `"foo bar"` to FTS5 as a phrase, disables smart match, highlights the whole phrase, and shows the mode in the palette |
| 3 | Horizon Bright: white blocks, the deviation kept in the accent and headings | The light theme's surfaces are neutral white/grey like InkVault Light; accent and heading colours stay Horizon's; a test pins the surface neutrality |
| 4a | The remaining interface strings go through `tr` | `Filter by name…`, `Filter headings…`, `Filter changed files…`, `SETTINGS`, `Find…`, `Settings…`, `Words:`/`Characters:`, every Settings row description the reader listed, `Install JSON…`, `Local themes:`, `Name A-Z`, `Every N min`, the `.git` size sentence, `N word(s) ignored`, the plugin/WASM/TTS sentences |
| 4b | `On`/`Off`, `Shown`/`Hidden`, `System`, `Pulley first`, the relative date | `Вкл`/`Выкл`, `Показано`/`Скрыто`, `Система`, `Сначала Pulley`; the `(изм. … назад)` label is locale-dependent (`Edited … ago` in English) |
| 4c | The bottom-left rail has hover tips, and plugins show their own name | Every system rail button has a `ControlTooltip` in the active language; a plugin's button shows the plugin's name untranslated |

## 1. Code map (what each file is for)

- `crates/core/src/vault/lock.rs` — `VaultInstanceLock` (`try_lock_exclusive` on `<cache>/vaults/<key>/vault.lock`). The only per-vault mutual exclusion.
- `crates/app/src/bootstrap.rs` — `prepare_workspace*`, `prepare_external_and_open`, `open_workspace`, `resolve_workspace_presentation`. **`ensure_metadata` writes `vault.json` before the lock** (lines 459/566 vs 461/568) — the ordering defect behind 1a.
- `crates/app/src/ui/window/landing.rs` — the first screen; `open_path` is the only route into a vault from it, and its error path prints the raw English lock message.
- `crates/app/src/ui/window/mod.rs` — `activate_search_selection` (palette commit), `navigate_to_file` (the lock refusal), `maybe_dispatch_search` (dispatch signature), `render_activity_rail`/`rail_button` (item 4c), `render_status` (the `Words/Characters` readout is built in `models/editor_view_state.rs`).
- `crates/app/src/models/search_state.rs` — `SearchState::options()`; the dispatch signature is `(query, scope, forced_raw, options)`, so a new `SearchOptions` field is picked up by the existing comparison for free.
- `crates/search-index/src/{query,lib,model}.rs` — `literal_fts_query_with_options`, `terms`, `literal_term_ranges`; FTS5 already treats a quoted multi-word string as a phrase, so phrase mode is a quoting decision plus a boundary decision.
- `crates/app/assets/themes/inkvault-horizon.json` — `Horizon Bright` is the light half; `tmp/horizon-light.json` is the VS Code reference (its `editor.background` is `#FDF0ED`, a warm cream — that warmth is what the reader is rejecting).
- `crates/app/src/i18n/mod.rs` + `crates/app/assets/locales/ru.json` — the layer and the catalog (507/507 at baseline).
- `crates/app/src/ui/window/fmt.rs` — `relative_modified_label` (hardcoded Russian) and `git_auto_commit_interval_label` (`format!`).

## 2. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | The second process can rewrite `vault.json` before it discovers the lock | read `prepare_workspace_internal` | **confirmed**: `ensure_metadata(...)` at 566 precedes `VaultInstanceLock::acquire` at 568 |
| H2 | The lock itself is sound | read `lock.rs` | confirmed — `try_lock_exclusive` on a per-vault file, held for the lock's lifetime |
| H3 | The palette can reach a locked tab | read `activate_search_selection` | confirmed — every commit is `NavigationDisposition::CurrentTab`; `navigate_to_file` refuses and shows a notice |
| H4 | Phrase search needs no new index | FTS5 quoted string = phrase; `literal_term_ranges` is the verifier | confirmed by reading `query.rs`; the verifier needs the prefix branch switched off or `"foo bar"` matches `"foo barista"` |
| H5 | The theme's warmth is in its surfaces, not its accent | diff `Horizon Bright` against `InkVault Light` | confirmed: cream `#FDFAF9`/`#F5ECE9`/`#F7EDEA` vs `#F1F3F5`/`#E9EBEC`/`#E9EDF2` |

## 3. Plan and progress

- [x] 1a typed lock error + metadata-after-lock
- [x] 1b activation endpoint + landing banner
- [x] 1c busy marker in the vault list
- [x] 2a palette commits to a new tab when locked
- [x] 2b phrase mode
- [x] 3 Horizon Bright surfaces
- [x] 4a/4b/4c strings, tips, relative date
- [x] gates (audit, fmt, clippy, test), ADRs, CHANGELOG, report

## 4. Decisions and risks

- **The lock stays per-vault.** Several processes with different vaults are a supported arrangement, so nothing may become process-global except the activation endpoint, which is read-only.
- **No new dependency.** The activation channel is `std::net` on loopback with a per-process token; the alternative (an OS-specific activate-by-PID call) needs a second `unsafe` exception, which the audit pins to one file.
- **Phrase mode is a `SearchOptions` field**, not a new query language: the dispatch signature already compares options, so the debounce, the spinner and the "answer is owed" logic keep working unchanged.
- **Do not break:** the read-only vault path, the vault-switch save barrier, `resolve_workspace_presentation`'s write, and the 507 existing translations.

## 5. Check log

| command | result |
| --- | --- |
| `check -p inkvault-core -p inkvault-search-index -p inkvault-app --all-targets --locked` | **green** after four fixes: a `{other:?}` panic in a new core test needed `Debug` on `VaultInstanceLock` (arm split instead — `Err(other)` uses `Display`, `Ok(_)` names the real failure); `AnyWindowHandle::read` takes one argument and returns `Result<&V>`, not a closure-taking `read`; `read_request` needs `mut stream` to answer; `cx.update` in the activation task returns `Result` and its `Err` means "app gone", so the task now stops. |
| `fmt --all --check` | clean |
| `clippy --workspace --all-targets --locked -- -D warnings` | clean after four more: `too_many_arguments` on `rail_button` (8/7, answered with one `RailEntry` value), `needless_borrow` on a `tr_args` argument, `useless_conversion` on `content_header.into()`, an unused `AppContext as _`. |
| `test --workspace --locked` | **27 binaries, 1140 tests, 0 failures** |
| `bash scripts/source-audit.sh` | **PASS=962 FAIL=0** (961 at the start of the iteration + the new bundling guard) |
| `python3 scripts/i18n_catalog.py --check` | `ok: 600 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --coverage` | `ok: every catalog covers all 600 message ids` — `ru: 600/600 (100%)` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK: no apostrophe closes a guard body early` |
| `cargo deny` | **not-run** — not installed on this host |
| plugin crates (`plugins/read-aloud`, `plugins/markdown-cleanup`) | **not-run** — no file in either changed this iteration |

The new bundling guard was probed three times (every mention of `ADR-0183` renamed, ADR-0185
un-indexed, the changelog heading renamed): each turned it red with its own message, and all three
files restored byte-identical. The first attempt renamed only one of the report's four mentions and
**passed**, which is the trap worth remembering: a probe that does not remove every occurrence tests
the probe, not the guard.
