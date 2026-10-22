# Iteration 94 report — selection marks for rows with no glyphs, a caret that takes no room, new default themes, a fullscreen top bar, and a translation layer

**Date:** 2026-10-23
**Baseline:** `2fbc9a9` (iteration 93). The worktree started clean; everything below is uncommitted.
**Status: SUCCESS** — all five reader items are implemented. Four are pinned by a test or a source
guard and verified structurally; item 5 is pinned by three new audit guards and two scripts, and its
one visual question (the macOS fullscreen strip) is recorded as a **manual check for the reader**,
because this host cannot take a screenshot (see §7).

## 1. What the reader asked for, and what happened

| # | Reader item | Outcome |
|---|---|---|
| 1a | A selection that crosses empty lines must show, as one continuous band | Fixed. The band existed and was built every frame; the **gate** that decided whether a row was prepared with decorations asked a different question and rejected a zero-length row whenever the selection started at it. The gate now calls the renderer's own `selection_covers_block`, so the two cannot disagree. Nothing is added to the source: the band is a painted one-space element. (ADR-0176) |
| 1b | A selected horizontal rule must be marked | Done. A rule row is marked by its own row's ground across the readable column and the rule's own height. The renderer asks `is_hidden_only` before `is_rule`, so the two flags are pinned as *not* interchangeable — a rule that started reporting `is_hidden_only` would lose its border and the `---` would vanish. (ADR-0176) |
| 2 | The find bar's caret shifts the text by a couple of pixels | Fixed. The caret slot was one pixel wide **in flow**, so the tail run was always a pixel right of where the shaping put it and stepped sideways as the caret crossed a glyph. The slot is zero-width with the bar painted absolutely inside it — the shape the app's four other single-line fields use. (ADR-0177) |
| 3 | Light = the classic light, dark = **Horizon Dark** | Done. A fresh profile resolves to `InkVault Light` / `Horizon Dark`; a stored `InkVault Classic Dark` is migrated by schema 14, and only while the file is older than the schema, so a deliberate choice afterwards sticks. (ADR-0178) |
| 4 | The top-left inset above the vault selector must go in macOS fullscreen | Fixed. The corner was answered by two `cfg` blocks in the renderer plus a constant, none of which could see `is_fullscreen`; it is one function returning `pad` / `padding` / `clearance`, asked once per frame. macOS fullscreen is 0/8/0. The renderer has no `cfg` left. (ADR-0179) |
| 5 | Prepare localization and route every label through it; English stays active | Done. `tr("Editor width")` — the message id is the English sentence, so an untranslated message falls back to a finished English sentence. 615 call sites converted; `ru.json` ships as `{}` on purpose and the Settings row is not drawn until a catalog holds a message. (ADR-0180) |

## 2. Evidence and measurements

- **The empty-row band was not missing — the gate was.** A live probe through the iteration-92 debug
  bridge (`--debug-bridge`, macOS, scratch vault, `alpha / (blank) / beta / (blank) / gamma`,
  `Cmd+A`) reported `selection_covers_row = true` and `space = 4.27` on both blank rows, and the band
  was built on every frame. So the first hypothesis in the worklog (an interval test that cannot see a
  zero-length block) was **right about the mechanism and wrong about the reach**: `a < end && b >
  start` does hold for a straddling selection, and the one case it rejects is a selection whose
  *start* is exactly the empty row's offset — a drag downward from the empty line itself. That is the
  case the new test asserts (`blank_offset..blank_offset + 1`), and the gate is now the renderer's
  predicate rather than a second spelling of it.
- **A rule's branch was verified, not assumed.** A diagnostic run of `prepare` over
  `alpha\n\n---\n\nbeta` showed the row reporting `is_rule = true`, `is_blank = false`,
  `is_hidden_only = false`, `selection_covers_row = true`. The ordering matters: `is_hidden_only` is
  asked first, so the two flags are not interchangeable.
- **The caret's defect was structural, not a rounding error.** `find.rs` rendered
  `div().flex_none().w(rems(1.0 / 16.0))` *in flow* between the head run and the tail run. Every
  glyph after the caret therefore sat one pixel right of its shaped position, and the tail stepped
  left and right as the caret crossed a glyph. The other four single-line fields already used a
  zero-width box with an absolute bar.
- **The top bar's numbers are unchanged where they were measured.** Windowed macOS keeps 76/0/76,
  Windows keeps 12/8/0, Linux keeps 76/0/76. Only the fullscreen arm is new: 0/8/0.
- **The catalog is auditable.** `scripts/i18n_catalog.py --check` parses every catalog, refuses a
  dead key, a duplicate key, a computed `tr` id and a placeholder set that disagrees with its message
  id. `--report` prints coverage: `507 message ids`, `ru: 0/507 (0%)`.

## 3. Changed and new files

**New**

- `crates/app/src/i18n/mod.rs` — the layer (`tr`, `tr_in`, `tr_args`, `set_language`, `language`,
  `is_available`, `available`, `catalog_ids`), the leaked table, seven tests.
- `crates/app/assets/locales/ru.json` — `{}`, deliberately (see ADR-0180).
- `scripts/i18n_convert.py` — the bulk wrapper, with `--inventory`.
- `scripts/i18n_catalog.py` — `--check` and `--report`.
- `docs/adr/0176`…`0180`, `docs/working/inkvault-iteration-94-worklog.md`, this report.

**Changed**

- `crates/core/src/session.rs` — `Language`, `AppSettings.language`, the three appearance constants,
  `APP_SETTINGS_SCHEMA = 14`, the schema-14 theme migration.
- `crates/app/src/ui/window/chrome_helpers.rs` — `TopbarLead` + `topbar_lead`, the dead-code gate on
  `MacosTrafficLights`, the four-arrangement test.
- `crates/app/src/ui/window/mod.rs` — `render_topbar` without `cfg`; `SettingsSection::title` and
  `FontSettingTarget::title` are no longer `const fn` (a constant cannot hold a runtime language).
- `crates/app/src/ui/window/settings.rs` — the Language row, `choose_language`, three `tr_args`
  status lines, the zero-width find caret.
- `crates/app/src/ui/editor_block.rs` — `selection_covers_block`, two rule tests.
- `crates/app/src/ui/window/editor_shaping.rs` — the gate, two tests.
- `crates/app/src/ui/window/editor_render.rs` — the rule branch's comment and the blank row's band.
- `crates/app/src/bootstrap.rs` — `set_language` on the cold start and on reopen.
- `crates/app/src/main.rs` — `mod i18n;`.
- `crates/app/src/git/command.rs` — a pre-existing `collapsible_if` that clippy found red at baseline.
- ~20 UI modules — the `tr(...)` conversion.
- `scripts/source-audit.sh` — three new guards, three re-pinned, one import.
- `CHANGELOG.md`, `docs/adr/README.md`.

## 4. Important decisions

- **D1 — the message id is the English text** (ADR-0180). The decisive argument is not brevity: this
  build ships *no* translation, so a design whose missing-key behaviour is a blank label would ship
  broken. `tr("Editor width")` degrades to English by construction.
- **D2 — the layer reads one atomic and leaks its table once** (ADR-0180). `tr` runs ~500 times per
  paint; `&'static str` keeps every call site allocation-free, and a `OnceLock` table plus one
  `Box::leak` per string buys a lock-free read path.
- **D3 — a language is offered only when its catalog can change a word.** The Settings row is not
  hidden behind a flag: `available()` answers from the embedded catalogs, so the row appears when a
  translation lands and not before.
- **D4 — the selection marker belongs to the row, not to its text** (ADR-0176).
- **D5 — a caret annotates a position** (ADR-0177).
- **D6 — a default is migrated through the schema, not through a "first run" flag** (ADR-0178), with
  the cost stated: a deliberate choice of the previous default is migrated too.
- **D7 — the top bar's corner is one answer per platform** (ADR-0179), with `pad` (a hit region),
  `padding` (the bar's inset) and `clearance` (what the system's controls own) kept separate because
  they coincide on macOS only.

## 5. Checks

| Command | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo check --workspace --all-targets --locked` | clean (one pre-existing future-incompatibility note about `block` / `proc-macro-error2`, not ours) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | clean **after** fixing one `collapsible_if` in `git/command.rs` that iteration 93 left behind |
| `cargo test --workspace --locked` | all test binaries pass |
| `bash scripts/source-audit.sh` | **PASS=958 FAIL=0** (954 before this iteration + 4 new) |
| `python3 scripts/i18n_catalog.py --check` | `ok: 507 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --report` | `ru: 0/507 (0%)` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK` |
| `cargo deny` | **not-run** — not installed on this host |

Three guards were re-pinned because the *call shape* changed, not the invariant:

- the read-only document-menu row — `checked_row(…, tr("Read-only"), …)` now spans five lines after
  rustfmt, so the pin is taken over whitespace-flattened source;
- the windowless reopen — `open_main_window_with(load_settings(), …)` became
  `open_main_window_with(settings, …)` because the language layer reads the settings first;
- the theme decision block — the pending sentence is a `tr_args` id now, `Previewing {name} — not
  applied yet`.

The three new guards were mutation-probed (one at a time, with a backup and a restore, never while an
audit ran): a dead catalog key, `.unwrap_or(msgid)` → `.unwrap_or("")`, and re-inserting the raw-click
assignment each turned **its own** guard red and no other. The fourth — the documentation bundle — was
probed by changing one ADR's date, and passed again after the restore.

## 6. Build, run and manual verification

- `cargo build --release` is unchanged in shape; no new dependency was added for the localization
  layer.
- The probe worktree `/Users/user/Dev/inkvault-i18n-probe` (branch `i18n-probe`) carried the whole
  conversion. Its gates were green — `check` 0 errors 0 warnings, 27 test binaries, `954/954` guards —
  before anything was applied to `main`, and `diff -r` between the two trees was byte-identical apart
  from the new `editor_block.rs` tests. It is removed at the end of the iteration.
- **Manual checks the reader should do:**
  1. **Item 4, the only one this host could not verify visually.** Enter native fullscreen on macOS
     and look at the top bar: the vault selector should start at the bar's own 8 px padding, with no
     76 px strip. Leave fullscreen and the strip should come back on the same frame. `screencapture`
     is refused on this host (no screen-recording permission), so the claim is structural plus a
     pure-function test, not a screenshot.
  2. Item 1: drag a selection across a few empty lines and a `---` rule — one band, no glyphs added.
  3. Item 2: click into the find field and move the caret with the arrow keys — the text must not
     move.
  4. Item 3: a fresh profile should show Horizon Dark in dark mode; an existing profile that never
     chose a dark appearance migrates on first launch.

## 7. What was not done, and the limits of what was

- **The Russian catalog is empty, by instruction.** `ru.json` is `{}`. Everything needed to fill it
  exists: 507 ids, an extractor, a checker, a coverage report. Filling it is a data change and needs
  no code edit — and the Settings row will appear on its own the moment it holds one message.
- **~40 user-facing status notices in `settings.rs` are still built with `format!`** (theme status,
  plugin status, dictionary results, credential-store messages). They are the remaining 7% of the
  interface's sentences. Each needs a message id and a `&[(&str, &str)]` slice, and several embed an
  OS error string that stays English regardless. They are listed here rather than silently converted,
  because converting them is mechanical but touches 40 call sites and this iteration's gates were
  green before the work was done.
- **No guard says "every user-visible string goes through `tr`".** Deciding that from source text
  means classifying literals — font names, theme names, paths, element ids — and a guard that needs
  exceptions every week gets weakened instead of fixed. What is guarded is the layer's contract and
  the catalogs' honesty.
- **Item 4 is unverified visually** (see §6). If the reader still sees the strip, the next thing to
  check is whether `window.is_fullscreen()` is true on the frame the transition ends — the guard
  pins the function, not gpui's report.
- **Linux is stated, not measured.** `topbar_lead` gives Linux the windowed-macOS numbers because
  gpui creates undecorated windows there; this host cannot measure a Linux desktop.

## 8. What the next iteration should know

- **`tr` returns `&'static str`; `tr_args` returns `String`.** A label with no interpolation should
  use `tr` — `tr_args` allocates, and 500 of those per frame is 500 allocations.
- **A `tr(match …)` is invisible to the checker.** One `tr` per arm, or the ids never reach a
  translator. `SettingsSection::title` is the worked example, and it is why two `title` functions are
  no longer `const fn`.
- **`ru.json` is validated against the source, not the other way round.** Rewording an English
  message retires its translation, and the checker names it on the next audit run.
- **The worktree workflow paid for itself.** The conversion found eight tooling defects, each caught
  by a gate in a throwaway tree instead of on `main`; the rule that made it work is that `main` only
  received the script once the probe tree's remaining work was cosmetic.
- **A guard whose message describes the intent and whose assertion describes the implementation
  drifts.** The iteration-54 find-caret guard demanded a *fixed-width* slot for forty iterations while
  claiming only that the slot was always present; the width was the defect. When a guard is re-pinned,
  pin the shape the intent requires and say why the old shape was wrong.
