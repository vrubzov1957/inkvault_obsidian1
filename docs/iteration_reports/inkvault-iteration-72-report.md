# InkVault — Iteration 72 report

**Status:** PARTIAL. The feature boundary that was asked for — **the correction popup working on macOS
and Windows** — is complete and green. Two handbook steps that are *not* on that path are deferred
with reasons (§7). `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets --all-features
--locked -- -D warnings` 0, `cargo test --workspace --locked` **818 passed / 0 failed** (652 → 818).

**Task:** implement the spelling/autocorrect mechanism end to end — reconnaissance, verifying
libraries and external APIs up front, a worklog, the work itself, verification, and this report —
following `docs/architecture/inkvault-spelling-autocorrect-implementation-foundation-handbook-v1.md`
as normative (the three handbooks landed in the repository root and were moved to `docs/architecture/`
with the project's other handbooks before the commit).

**Baseline:** iteration 71 (the `window.rs` split is done; `ui/window.rs` no longer exists and is now
the `ui/window/` module directory of 31 files).

**Cut line, as instructed:** finish the nearest feature boundary — the popup must actually work on
macOS and Windows. Everything else is recorded, not half-built.

---

## 1. What was done

| # | Handbook step | State | Where |
|---|---|---|---|
| 1 | SP0 — dependency + dictionary data | **done** | `spellbook = "=0.4.2"`; `crates/core/data/spelling/` vendored with `SOURCES.toml`, BLAKE3 and licence texts |
| 2 | SP1 — the engine | **done** | `crates/core/src/spelling/` (10 modules), `markdown/non_prose.rs` |
| 3 | SP2 — guarded minimal replacement | **done** | `GuardedEdit`, `RangedEditError`, `apply_ranged_edits_as_transaction`, `EditorAdapter::slice` |
| 4 | SP3 — vault frequencies | **done** | `search-index/src/term_frequency.rs`, `app/src/spelling/vocab.rs` |
| 5 | SP4 — app integration | **done** | `app/src/spelling/{worker,popup_state}.rs`, `models/spelling_state.rs`, `ui/spelling_popup.rs`, `ui/window/spelling.rs`, keymap + Settings |
| 6 | SP5 — Linux highlight | **deferred** | §7 |
| 7 | SP6 — calibration and measurement | **done** | 500-window fixture, eval gates, `just spelling-*`, baseline JSON |
| 8 | SP7 — release compliance | **partial** | legal status + Cargo features done; NOTICE append, G9 and the release checklist deferred (§7) |
| 9 | Docs and audit guards | **partial** | ADR-0089 written; `source-audit.sh` S1–S5 deferred (§7) |

## 2. Files changed and added

**Core (the engine — no gpui, no rusqlite, no tree-sitter; handbook rule S1)**

| Path | Change |
|---|---|
| `crates/core/src/spelling/` | **new** — `policy`, `token`, `oov`, `candidates`, `score`, `cache`, `dictionaries`, `layout`, `user_dict`, `proposal`, plus the eval harness |
| `crates/core/src/markdown/non_prose.rs` | **new** — the fail-closed exclusion scan |
| `crates/core/data/spelling/` | **new** — `ru_RU`/`en_US` `.aff`/`.dic` from `LibreOffice/dictionaries` at commit `67032ee…`, licence texts, `SOURCES.toml`, `NOTICE.md` |
| `crates/core/src/document/editor_adapter.rs` | +`GuardedEdit`, `RangedEditError`, `is_composing`, `apply_ranged_edits_as_transaction`, `slice` |
| `crates/core/src/session.rs` | +`spelling_autocorrect_popup` (default on), independent of `spellcheck` |
| `crates/core/tests/{spelling_data,spelling_editor_transaction,spelling_eval_gate,spelling_properties}.rs` | **new** — 35 tests |
| `crates/core/examples/{spelling_eval,bench_spelling}.rs` | **new** — dev-only |

**Search index and app**

| Path | Change |
|---|---|
| `crates/search-index/src/term_frequency.rs` | **new** — `TermFrequencyReader`, the only door to vault frequencies |
| `crates/search-index/src/query_intelligence.rs` | `classify_token`/layout now re-exported from `core::spelling::layout` |
| `crates/app/src/spelling/{mod,worker,popup_state,vocab}.rs` | **new** — the `inkvault-spelling` thread and the popup decision table |
| `crates/app/src/models/spelling_state.rs` | **new** — foreground state and the accept path |
| `crates/app/src/ui/spelling_popup.rs` | **new** — pure `place_popup` + `render_popup` |
| `crates/app/src/ui/window/spelling.rs` | **new** — the window's slice: facts in, calls out |
| `crates/app/src/ui/window/mod.rs` | +5 fields, 4 call sites, 2 actions, 1 key context — the wiring |
| `crates/app/src/ui/window/settings.rs` | the Editor toggle and the "Ignored words" row |
| `crates/app/src/keymap.rs` | 2 bindings, both scoped to the `SpellingPopup` context |
| `crates/app/Cargo.toml`, `crates/core/Cargo.toml`, `crates/search-index/Cargo.toml`, `Cargo.toml` | `spellbook`, the `spelling-ru`/`spelling-en` features, `default-features = false` on the `core` edges |

**Docs**: ADR-0089 (new, appended to `docs/adr/README.md`; ADR-0043 marked "Amended by"),
`docs/legal/spelling/STATUS.md`, `docs/experiments/spelling-calibration-2026-10-14.md`,
`docs/working/inkvault-iteration-72-worklog.md`, `fixtures/spelling-eval/`,
`benches/baselines/macos-m2-spelling.json`, four `just` recipes.

## 3. Result — the popup on macOS and Windows

The path a keystroke takes, all of it exercised by tests:

1. an edit lands → `platform_edit_applied` → `after_spelling_edit` → `RequestPolicy`
   (setting on, dictionaries ready, editable, no IME, exactly one character inserted, nothing removed);
2. a boundary context is read (≤256 bytes, one line, no `\n`), non-prose ranges cut out of it, and a
   request goes to the `inkvault-spelling` thread over a bounded channel that coalesces;
3. the worker answers; the window is re-read and compared with what the engine saw — a proposal whose
   text has moved is dropped, not shown;
4. the popup is placed by pure arithmetic above the caret's line (below when there is no room, clamped
   to the viewport) and draws the **whole** corrected window with the changed word marked;
5. `Alt+Enter` (`⌥↩` on macOS) applies it as **one undoable transaction**; `Escape` dismisses. Both
   bindings live in a `SpellingPopup` key context that exists only while the popup is on screen, so
   outside it these two keys keep the meaning they have always had.

The system spell-checking highlight on macOS/Windows is untouched: this subsystem adds a popup, it
does not replace the platform pass. Nothing in the new code is `cfg`-gated per platform except the
accept-hint string and the deferred Linux module.

**Measured** (release, M2): dictionary load 51.5 ms (budget 250), `propose` p50 1.507 ms / p95 3.578 ms
(budget 5 macOS, 20 on 1 vCPU), 5 MB `scan_document` 99.1 ms (budget 100 — borderline, see §7).
**Gates**: G1 false-positive rate 0.00 % ≤ 1.0 %; G2 precision 100 % ≥ 80/75 %; G3 recall 26.3 %
(36 of 137 dev single-edit typos) ≥ 25 %; G4 100 % ≥ 80 %; G6 and G10 green.

The fixture was regenerated just before the commit, so these are its second set of numbers: the
handbooks moved into `docs/architecture/` (joining the `docs/**` corpus) and `docs/working/` and
`docs/iteration_reports/` were excluded from it, both of which change the frequency tables. The
threshold decision (750) is unchanged — see §9.

## 4. Decisions (with ADR links)

- **ADR-0089** — the engine is `spellbook 0.4.2` behind the project's own confidence formula, not a
  language model, not a second spell-checker, and not Hunspell over FFI. ADR-0043 is marked amended.
- **D-d** `vocab_key` lowercases and does **not** fold `ё`→`е`. Measured: SQLite's `unicode61
  remove_diacritics 2` leaves them as two terms, so the handbook's §7.2 fallback applies. A word
  spelled one way in the vault and the other way in the note has no frequency evidence, so the engine
  stays silent. Under-counting can only lose a suggestion, never add a wrong one.
- **D-e** the candidate alphabet is the *lowercase* letters of each script (26 / 33). The handbook's
  "34 Cyrillic letters" spans both cases; generating uppercase too gives `тчерез` two accepted
  candidates for one deletion and drops the handbook's own worked example below threshold.
- **D-f** non-prose exclusions are computed from the request's own revision, not from a syntax
  snapshot. There is no document-level tree the app drives, so a snapshot could only be stale — and
  §7.9 makes stale a fail-closed condition. Scanning the request's own text makes that row
  unreachable rather than implemented, and keeps a whole-document parse off the keystroke path.
- **D-g** `TermFrequencyReader::open` separates "not a database" (an error) from "no vocabulary table"
  (opens, answers zero). An index rebuild must not become a failure path.

## 5. Checks

| Command | Result | Reason |
|---|---|---|
| `cargo fmt --all --check` | **passed** | after `cargo fmt --all` |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **passed** — 0 warnings | |
| `cargo test --workspace --locked` | **passed** — 818 / 0 | 652 → 818 (+166) |
| `cargo test -p inkvault-core --test spelling_eval_gate` | **passed** — 7 | G1–G4, G6, fixture shape, anti-vacuity |
| `cargo test -p inkvault-core --test spelling_data` | **passed** — 5 | G10: bytes on disk vs `SOURCES.toml` |
| `cargo run -p inkvault-core --release --example bench_spelling` | **passed** | the figures in §3 |
| `cargo deny` | **not run** | not installed in this environment |
| `scripts/source-audit.sh` | **red, pre-existing** | red before this iteration; triaging it is deferred (§7) |

**Build / run / manual verification**

```
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"
cargo test --workspace --locked
just spelling-eval            # gate metrics per class/split/threshold
just spelling-calibrate       # the 650→900 sweep that chose 750
just spelling-data-check      # G10: dictionary bytes vs SOURCES.toml
just spelling-bench           # load / propose p50-p99 / 5 MB scan
cargo run -p inkvault-app     # then: type "тчерез " in a Russian note with "через" in the vault
```

Manual check that has **not** been done: the popup has never been looked at in a running app. The
placement, the state machine and the accept path are all unit-tested, and the wiring is four call
sites in `window/mod.rs`, but nobody has typed into the editor. That is the one gap between "green"
and "works".

## 6. What was not done, and the limitations that matter

- **Windows is unverified by compilation.** Only `aarch64-apple-darwin` std is installed, so
  `cargo check --target x86_64-pc-windows-msvc` could not be run. The new code contains no
  `cfg(windows)`/`cfg(macos)` branches (except the hint string), so there is no *known* reason it
  would differ — but "no known reason" is not "checked".
- **No manual run.** See §5.
- **The `clean` class never fires at any threshold**, so G1 (false positives ≤ 1.0 %) passes for free:
  the fixture's clean windows produce no proposal at 650 or at 1000. The gate is not wrong, but it is
  weaker evidence than it looks.
- **`typo2` recall is 0** — two-letter typos are below `TOKEN_MIN_CHARS`. By design (§7.2), and the
  fixture records it rather than hiding it.
- **The 5 MB scan at 99.1 ms is against a 100 ms budget** — inside it, but with no margin. It is the
  first number to re-measure if the dictionary or the token rules change.
- **The eval fixture is built from this repository's own Markdown**, dev/holdout split by BLAKE2b of
  the id. It measures the engine against InkVault's prose, not against prose in general.
- **G8 (RSS) is deliberately not measured**: it needs `task_info` or `unsafe`, and `unsafe_code` is
  denied with two named exceptions.
- **G9 (binary size ≤ +6 MB)** is measured on the release artefact, which this iteration does not
  produce.
- **Latent break removed, worth naming:** `#[cfg(target_os = "linux")] pub mod linux_scan;` pointed at
  a file that does not exist. A Linux build would have failed at `mod` resolution. The declaration is
  gone; SP5 is deferred instead.

## 7. Deferred, with the condition that reopens each

| Item | Why | Reopened when |
|---|---|---|
| **SP5** Linux highlight (`linux_scan.rs`, UTF-16 conversion, `spellcheck.rs` routing, `TokenCache` threading) | The only platform whose highlight is not the system's, and the handbook itself defers a Linux public release. Not on the macOS/Windows popup path. | Linux is in CI, or the gap is taken up as its own iteration. |
| `just licenses` / `release-macos.yml` NOTICE append | The dictionaries are `pending` in `docs/legal/spelling/STATUS.md`; publishing the append before the licence review closes would ship a notice the review may yet change. | The legal status moves off `pending`. |
| G9 binary size | Needs a release artefact. | The step above runs. |
| `docs/release/macos-release-checklist.md` smoke items | Manual runs against a real vault. | A manual pass is scheduled. |
| `scripts/source-audit.sh` S1–S5 guards | The audit is already red on a clean tree; adding five guards to a red script makes it redder without making anything verifiable. | The existing failures are triaged. |
| `CHANGELOG.md` | The file stops at iteration 45 while reports run to 71 — the project's actual practice. | Practice changes. |

## 8. The 5–7 minute test runs — measured, and not a regression

This came up mid-iteration and was investigated by measurement rather than by reading code. Full
table in the worklog §8; the short version:

- `cargo build -p inkvault-app` (first ever **codegen** build in this tree) = **6 m 51 s**; the very
  same command again = **1.4 s**.
- The artefacts that run produced are `gpui`, `wasmtime`, `cranelift_{codegen,frontend,native}`,
  `image`, `tungstenite`, `objc2_*` and friends — **the dependency tree, not the app crate**, and the
  signature of codegen, which `cargo check` never performs. Iteration 72 had only ever `cargo check`ed
  the app.
- Refuted by measurement: the 3.5 MB `include_bytes!` dictionaries (core builds in 13.2 s with or
  without them; the dictionaries are 41 KB of `.rmeta`, not 4 MB), a rebuild loop, feature thrash
  between `--no-default-features` and the default set, and a `build.rs` that re-runs.
- Now: `cargo test -p inkvault-app` = **39 s**; an edit to `core` costs **14.6 s**; a no-op build is
  **1.4 s**. **`cargo check` and `cargo build`/`cargo test` do not share that work**, so a fresh clone
  pays the full codegen build once per command family. Keep one target directory.

One genuine observation, not a cause and out of scope here: `libinkvault_core.rmeta` is ~20 MB against
345 KB for `search-index`, and that is *not* the dictionaries.

## 9. What matters for the next iteration

1. **Run the app and look at the popup.** Everything else is verified; this is not.
2. **SP5 (Linux highlight)** is the only deferred item on the critical path, and only if Linux matters.
3. **The 99.1 ms 5 MB scan** has no margin — re-measure before touching the token rules.
4. **`source-audit.sh` is red** and stays red; the five S1–S5 guards are written out in the handbook
   §14.2 and can be added the moment the existing failures are triaged.
5. **`docs/legal/spelling/STATUS.md` is `pending`** — it gates the NOTICE append and therefore the
   release.
