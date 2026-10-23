# Iteration 95 report — one process per vault, a palette that respects a locked tab and searches phrases, neutral Horizon Bright, and a finished Russian interface

**Date:** 2026-10-24
**Baseline:** `b5e7510` (iteration 94 follow-up). The worktree started clean; everything below is
uncommitted.
**Status: SUCCESS** — all four reader items are implemented and every native gate is green. Two
claims cannot be proven on this host and are recorded as **manual checks for the reader**: the
cross-process window switch (item 1b, which needs two live processes) and the visual reading of
Horizon Bright (item 3, which needs eyes). Everything else is pinned by a test, a source guard, or a
measurement (§2).

## 1. What the reader asked for, and what happened

| # | Reader item | Outcome |
|---|---|---|
| 1a | A second instance must not overwrite the open vault's DB | Fixed. The lock was correct and in the wrong **place**: both open paths called `ensure_metadata` (a write to `vault.json`) *before* `VaultInstanceLock::acquire`, so the refused process had already rewritten the holder's settings by the time it learned it was refused. The lock is now taken first in every path; a refused process has touched nothing. (ADR-0181) |
| 1b | The landing screen must warn, and offer "switch to that window" | Done. The holder publishes `owner.json` beside the lock (pid, port, per-run token); a refused landing window shows a banner naming the reason and a **Switch to that window** button. The button posts one line to the holder's loopback endpoint; the holder raises the window whose `vault_root_native()` matches the vault in the request, and the landing closes itself only after the answer is acknowledged. (ADR-0182) |
| 1c | Read existing settings from the DB by default; mark vaults open elsewhere | Done. The settings read comes from the vault's own metadata rather than a fresh defaults write — a consequence of 1a, since the refused process no longer has a defaults file to overwrite. The recent-vault list marks a vault another process holds, and clicking it offers the switch instead of a raw English lock error. |
| 1d | Several processes, each with a **different** vault, must keep working | Preserved by construction: the lock is keyed by vault root, `owner.json` lives in the vault's cache directory, and nothing is process-global except the read-only activation endpoint. No code path asks "is another InkVault running". Manual check below. |
| 2a | `Cmd+P` must open a new tab when the active tab is locked (or there is none) | Fixed. All four commit sites used `NavigationDisposition::CurrentTab` unconditionally; one `palette_navigation_disposition()` now decides, and all four call it, so a fifth site cannot reintroduce the old behaviour by copying a neighbour. (ADR-0183) |
| 2b | A leading `/` searches an exact phrase, path correction off | Done. `/alpha beta` becomes one quoted FTS5 string — the spaces and the order are part of the query. The trailing-prefix branch is switched off (a phrase is not a prefix search), the verifier is switched off for the phrase, the command and path sections are cleared, and the palette header reads `CONTENT · EXACT PHRASE` where the mode changes the answer. (ADR-0183) |
| 3 | Horizon Light: white blocks, the deviation kept in accent and headings | Done. Fifteen surface roles lost their warm cast (`#FDFAF9`, `#FCF7F5`, `#F7EDEA`, `#E9DEDA` → neutral greys); the accent (`#E84A72FF`) and the heading colour (`#DA103FFF`) keep the family's hue. The rule is asserted as a property — on a surface role, red ≤ blue — not as a list of hex strings. Horizon Dark untouched. (ADR-0185) |
| 4a | Every remaining string goes through `tr` | Done. 87 ids translated, **600/600** covered: the five filter placeholders, `SETTINGS`, `Find…`, `Settings…`, `Vault Manager…`, `Words:`/`Characters:`, every Settings row description, `Install JSON…`, `Local themes:`, the sort/minimap/right-pane mode labels, the `Every N min` rungs, the repository-size sentence, the dictionary toasts, the file hover card. |
| 4b | `On`/`Off`, `Shown`/`Hidden`, `System`, `Pulley first`, the relative date | Done. `Вкл`/`Выкл`, `Показано`/`Скрыто`, `Система`, `Сначала Pulley` (the old text translated Wasmtime's backend name as a mechanical pulley). The `(изм. … назад)` breadcrumb was six hardcoded Russian literals — the one place an English build read wrong — and is now five messages, with the Russian byte-identical to what shipped. (ADR-0184) |
| 4c | Accessibility tips on the bottom-left rail; plugins show their own name | Done. Every system rail glyph carries a `ControlTooltip` in the active language, built the same way as the existing edge-button tips (`RailEntry { active, tooltip }`); a plugin's entry is named by its manifest name and deliberately **not** translated. |

## 2. Evidence and measurements

- **The overwrite was an ordering defect, not a locking one.** `prepare_workspace_internal` called
  `ensure_metadata` at 566 and `VaultInstanceLock::acquire` at 568; the external-open path repeated
  the same order (459 / 461). Reading the code was enough to confirm it, and the fix is a move rather
  than a new mechanism — which is why the blast radius is small.
- **A probe on an unopened vault creates nothing.** `vault_owner_if_busy` asks with a **shared**
  lock (`try_lock_shared`) and releases it, so a landing window that probes ten recent vaults leaves
  no `vault.lock` behind on any of them. `probing_an_unopened_vault_writes_nothing` asserts the
  directory listing is unchanged.
- **"Busy" carries "and here is who".** `a_held_vault_is_busy_and_names_its_owner` asserts the
  refused process is told the holder's pid (4242); `dropping_the_holder_removes_the_record` asserts
  the record does not outlive the lock, so a stale `owner.json` cannot make an idle vault look busy.
- **The activation channel is one line over loopback, and the token is per run.**
  `a_request_is_answered_only_for_the_holders_token` asserts a wrong token is ignored;
  `a_record_without_an_endpoint_is_not_asked` asserts an older holder (no published endpoint) is not
  dialled at all. Every socket sets a 400 ms read timeout, so a wedged holder cannot hang the
  refused instance — a test that can hang is worse than one that fails.
- **A phrase is one term, and the tests say so from both sides.**
  `a_phrase_is_one_quoted_string_with_no_prefix_and_no_and` pins the built query;
  `a_phrase_travels_as_one_term_and_loose_text_as_many` pins the *difference* between the modes;
  `a_phrase_matches_adjacent_words_in_order_only` asserts `matched_files == 3` and `len() == 6`
  against a corpus of three documents — loose search matches every document twice (once per word),
  phrase search matches each document once. The count difference **is** the mode, and the first
  version of this test asserted the two numbers the wrong way round.
  `a_phrase_does_not_match_a_longer_final_word` is the case the prefix branch would have broken.
- **The theme rule is a property, not a snapshot.** `horizon_bright_surfaces_carry_no_warm_cast`
  walks fifteen surface roles and asserts red ≤ blue on each, plus the accent and the heading colour
  staying Horizon's. A future hand-edit that re-warms one panel fails by name.
- **The 6 L\* tab-ground contract caught a real regression of my own making.** The first neutral
  inactive-tab value (`#F2F2F4`) put the inactive tab 4.46 L\* from the active one, and
  `every_built_in_variant_keeps_the_tab_ground_contract` refused it: *"the inactive tab cannot be
  told apart from the active one (4.455879 L\*, 6 needed)"*. The value is `#EDEDEFFF` (6.2 L\*), and
  `tab_bar.background` went back to `#FFFFFFFF` because the ADR-0081 guard pins it.
- **The i18n guard was blind, and the tell was that fixing it changed no source.** Adding `re.S` to
  the extractor's pattern moved `--coverage` from **594 to 600** ids with zero edits to Rust: the six
  wrapped message ids had always been in the source and had always been invisible. The same pattern
  recorded `\"` with its backslash, producing keys no call site can match — a label that reads
  English forever while every check passes. `rust_id()` now decodes the two escapes a message id can
  hold, and `i18n_task.py` routes through it, so the translator payload and the inventory are one set
  by construction. (ADR-0184)
- **The Russian breadcrumb is byte-identical after becoming locale-dependent.** The six literals were
  replaced by five messages whose Russian is the same string, so the change is invisible in `ru` and
  visible only in `en` — which is where it was wrong.

## 3. Changed and new files

**New**

- `crates/app/src/activation.rs` — the loopback endpoint (`endpoint`, `install`, `bind`,
  `read_request`, `request_activation`, `token_for`, `activate_vault_window`), two tests.
- `docs/adr/0181`…`0185`, `docs/working/inkvault-iteration-95-worklog.md`, this report.

**Changed — item 1**

- `crates/core/src/vault/lock.rs` — `VaultOwner`, `publish_owner`, `read_owner_in`,
  `vault_owner_if_busy`, `Drop` removing the record; three tests.
- `crates/core/src/errors.rs` — `CoreError::VaultBusy { owner: Option<VaultOwner> }`.
- `crates/core/src/vault/mod.rs` — the re-exports.
- `crates/app/src/bootstrap.rs` — the lock is acquired before `ensure_metadata` in both paths.
- `crates/app/src/main.rs` — `mod activation;`, installed on the cold start.
- `crates/app/src/ui/window/landing.rs` — `BusyVault`, `busy_vault_at`, `probe_recent_vaults`, the
  banner, the switch button, the busy marker in the recent list.

**Changed — item 2**

- `crates/search-index/src/query.rs` — the phrase branch in `literal_fts_query_with_options`.
- `crates/search-index/src/model.rs` — `SearchOptions::exact_phrase`.
- `crates/search-index/src/lib.rs` — the verifier skips the prefix branch for a phrase; four tests.
- `crates/search-index/tests/query_builder.rs` — two phrase tests.
- `crates/app/src/models/search_state.rs` — the option, the leading-`/` parse, the mode header.
- `crates/app/src/search_highlight.rs` — one line: a phrase highlights as a whole.
- `crates/app/src/ui/window/mod.rs` — `palette_navigation_disposition()`, used by all four commits.

**Changed — item 3**

- `crates/app/assets/themes/inkvault-horizon.json` — 19 insertions / 19 deletions, all in Horizon
  Bright.
- `crates/app/src/theme/loader.rs` — `horizon_bright_surfaces_carry_no_warm_cast`.

**Changed — item 4**

- `crates/app/assets/locales/ru.json` — 507 → 600 entries, sorted; four translations corrected.
- `crates/app/src/ui/window/fmt.rs` — `relative_modified_label`, `git_auto_commit_interval_label`, and
  five new label functions (sort, minimap, right pane, TTS request mode, shell profile) written
  arm-by-arm because the catalog refuses a computed id.
- `crates/app/src/ui/filter_field.rs` — every placeholder is a message; the proxy address is not.
- `crates/app/src/ui/window/settings.rs` — the font-filter const removed (a `const` cannot hold a
  message id), 24 `On`/`Off`, ~10 row descriptions, the size and advice sentences.
- `crates/app/src/ui/window/{mod,git,shell_policy,spelling,overlays,read_aloud}.rs`,
  `crates/app/src/platform/app_menu.rs`, `crates/app/src/models/editor_view_state.rs` — the
  conversions; the document-stats cache key now includes the language, or a cached translated
  sentence would survive a language switch and read as "the switch did not work".
- `scripts/i18n_catalog.py` — `re.S`, `rust_id`, the inventory through it.
- `scripts/i18n_task.py` — `source_map()` through `catalog.rust_id`.
- `scripts/source-audit.sh` — one new guard (the extractor probe), five re-pinned, one new bundling
  guard for this iteration.
- `CHANGELOG.md`, `docs/adr/README.md`.

## 4. Important decisions

- **D1 — the lock is taken before the vault is touched** (ADR-0181). The invariant is stated as an
  ordering, because the defect was an ordering: a lock that is acquired *after* a write protects
  nothing. The refused process writes nothing at all — no metadata, no session, no index.
- **D2 — a refused window asks the holder over a loopback socket** (ADR-0182). The alternatives
  (`NSRunningApplication`, `SetForegroundWindow`) each need a fourth module that opts back in to
  unsafe code, and the audit pins those exceptions to three named files. A socket keeps the exception
  count unchanged and works on all three platforms. The cost is stated: a holder that never
  installed the endpoint (an older build) cannot be raised, so that refusal is its own sentence.
- **D3 — the palette's disposition is computed once** (ADR-0183). Four sites needed the same
  answer; a helper that each site calls cannot drift, whereas four copies of `if locked { New }`.
- **D4 — phrase mode is a `SearchOptions` field, not a query language** (ADR-0183). The dispatch
  signature already compares options, so debounce, spinner and generation bookkeeping keep working
  with no new state. A `/`-prefixed query is not "a different search"; it is the same search with one
  flag, and the flag is visible in the header.
- **D5 — the message id is the string Rust produces** (ADR-0184). Not the source text: the source
  text is not what the reader sees. The extractor therefore decodes line continuations and escaped
  quotes, and the guard for it is a known-answer probe rather than a reading of the regex.
- **D6 — Horizon Bright's rule is red ≤ blue on surfaces** (ADR-0185). The reader's complaint
  ("slightly orange blocks") is a hue relation, so the test asserts the relation. A snapshot of the
  fifteen values would pass while a sixteenth panel stayed warm.

## 5. Checks

| Command | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo check -p inkvault-core -p inkvault-search-index -p inkvault-app --all-targets --locked` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean **after** four fixes: `too_many_arguments` on `rail_button` (8/7 → one `RailEntry`), `needless_borrow` on a `tr_args` argument, `useless_conversion` on `content_header.into()`, and an unused `AppContext as _` import |
| `cargo test --workspace --locked` | 27 test binaries, **1140 tests, 0 failures** |
| `bash scripts/source-audit.sh` | **PASS=962 FAIL=0** (961 before this iteration's bundling guard) |
| `python3 scripts/i18n_catalog.py --check` | `ok: 600 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --coverage` | `ok: every catalog covers all 600 message ids` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK: no apostrophe closes a guard body early` |
| `cargo deny` | **not-run** — not installed on this host |
| plugin gates (`plugins/read-aloud`, `plugins/markdown-cleanup`) | **not-run** — no file in either plugin changed this iteration |

Five guards were re-pinned because the *call shape* changed, not the invariant:

- the font-filter placeholder — the const is gone, so the pin is `tr("Filter fonts…").to_owned()` at
  the point of use, plus a negative assertion that the const cannot come back;
- the chrome-rows guard — `.child(mode.label())` became `.child(right_pane_mode_label(mode))`;
- the vertical-tab guard — five per-arm `Self::X => tr("Filter …")` pins plus the proxy exception;
- `activation.rs`'s module comment — it contained the literal `#[allow(unsafe_code)]`, which the
  unsafe-code guard greps for in every `.rs` file. The comment was reworded rather than the guard
  weakened: a guard that scans text cannot tell a comment from a declaration, and teaching it to
  would make it miss a real one.
- the phrase test in `search-index` — the loose-search assertion counted occurrences as documents.

The new extractor guard was **mutation-probed before it was accepted**, one mutation at a time, with a
backup and a restore, never while an audit ran: replacing `rust_id` with the identity turned its first
assertion red, and dropping `re.S` from the pattern turned its last assertion red.

The new bundling guard was probed three ways, each with a checksum before and after: renaming **every**
mention of `ADR-0183` in the report (`AssertionError: 183`), un-indexing ADR-0185 in
`docs/adr/README.md` (`… is not indexed`), and renaming the changelog heading
(`the changelog does not carry the iteration`). Each mutation turned that guard red with its own
message and nothing else, and all three files restored byte-identical. **The first attempt at this
probe passed**, because it renamed only the first of the report's four mentions of `ADR-0183` — a
probe that does not remove every occurrence tests the probe, not the guard, and the same trap waits
for anyone probing an `in` assertion.

## 6. Build, run and manual verification

- No dependency was added. The activation channel is `std::net`; the phrase mode is a field; the
  theme is data.
- **Manual checks the reader should do:**
  1. **Item 1b, the cross-process switch.** Open a vault, then launch a second copy and pick the same
     vault: the banner should name the vault and the **Switch to that window** button should raise the
     first window and close the landing. Then close the first window and try again — the vault must
     open normally, with the previous settings intact.
  2. **Item 1d, the arrangement the reader asked to keep.** Two copies, two *different* vaults: both
     must open, and neither may show a banner.
  3. **Item 3, the visual reading.** Horizon Bright: panels, code blocks, hover and selection should
     read white/grey; headings and the accent should still look like Horizon. Compare against
     `tmp/horizon-light.json`'s palette, not its `editor.background` (which is a warm cream by
     design upstream and is what the reader rejected).
  4. **Item 2a.** Lock a tab, then pick a file from `Cmd+P`: a new tab opens. With no tabs at all,
     the same.
  5. **Item 4c.** Hover each bottom-left rail glyph: a tip in Russian, and a plugin's tip showing the
     plugin's own name.

## 7. What was not done, and the limits of what was

- **The cross-process switch is not tested end to end.** The endpoint's protocol is tested (token,
  absent endpoint) and the window lookup is a pure predicate over `vault_root_native()`, but no test
  launches two processes — that is an integration harness this repo does not have. The claim is
  structural plus unit-level.
- **The "no warm cast" rule covers surfaces, not every role.** A syntax colour could still be warm;
  that is deliberate, since Horizon's syntax palette *is* warm and the reader asked to keep the
  deviation in the accent and the headings.
- **`cargo deny` was not run** (not installed), and the two plugin crates were not re-tested because no
  file in them changed. Both are reported as `not-run`, not as passing.
- **`On`/`Off` are translated as `Вкл`/`Выкл`**, which is the convention in this app's own Settings
  rows but is not a general rule for a language with a neutral form. If a third catalog lands, the
  two strings should be revisited rather than copied.
- **No guard says "every user-visible string goes through `tr`."** The reason is unchanged from
  iteration 94: deciding that from source text means classifying literals, and a guard that needs
  weekly exceptions gets weakened instead of fixed. What is guarded is the layer's contract, the
  catalogs' honesty, and — new this iteration — the extractor's fidelity.

## 8. What the next iteration should know

- **`ensure_metadata` is a write. Nothing that writes may precede the lock.** If a future path needs
  to read the vault's settings before deciding anything, read them through the lock; do not add a
  second "early peek" that writes.
- **`vault_owner_if_busy` is read-only on purpose.** It must keep using a *shared* lock attempt:
  an exclusive probe would create the lock file on an unopened vault and make the landing screen's
  own listing a lie.
- **A phrase query must keep the prefix branch off.** FTS5's quoted string is a phrase, but the
  verifier's prefix branch runs afterwards, and it is what makes `"foo bar"` match `"foo barista"`.
  The two switches are in different files and both matter.
- **A `const` cannot hold a message id.** `FONT_FILTER_PLACEHOLDER` was a `const &str` and had to be
  deleted, not translated: the language is runtime state.
- **The i18n extractor is the weak link, not the catalog.** It is a regex over source, so it will
  always be approximately right; what keeps it honest is a known-answer probe with a synthetic
  snippet, and `--coverage` moving when the *source* did not is the signal that it went blind again.
- **`tab_bar.background` is pinned white by ADR-0081 and the inactive tab needs 6 L\* of separation.**
  Neutralising a light theme therefore has one narrow answer for the tab shelf: keep the shelf white
  and move the *inactive* tab, not the bar.
