# Iteration 94 worklog — selection marks for glyph-less rows, a caret that takes no space, default themes, the fullscreen inset, and the i18n layer

**Baseline:** `2fbc9a9` (iteration 93 merged). Clean worktree at the start (`git status --short` empty).
**Host:** macOS (`darwin`, 26.x), toolchain 1.98.0 through `scripts/cargo_toolchain.sh`.
**Scope:** the reader's five items. Item 5 (localization) is the large one.

This file is the iteration's memory. Update it after every completed step, not at the end.

---

## 1. The task, numbered, with a verifiable done-criterion

| # | Item | Done when |
|---|---|---|
| 1a | A selection that crosses an **empty line** paints nothing there | Dragging a selection across empty lines paints a one-space-wide band on every empty row it covers. Nothing is painted while nothing is selected, and no glyph is added to the source. Regression test fails on the baseline. |
| 1b | A selected **horizontal rule** (`---`, painted as a continuous line) must show the selection | A selection covering a rule row paints the selection ground across the row's readable column, and only then. Pure predicate tested; the renderer branch is the one that already exists for a rule. |
| 2 | The find/replace fields shift their glyphs by the caret's position | The caret in both find fields occupies **no layout space**: typing, moving the caret and selecting never move a glyph. The same rule the sidebar filter, the rename field, the search palette and the settings field already obey. |
| 3 | Default themes: light = the current classic light, dark = **Horizon Dark** | A fresh profile resolves to `InkVault Light` / `Horizon Dark`, in both `System` and explicit modes. An existing settings file that still carries the *previous* dark default (`InkVault Classic Dark`) is migrated by a schema bump; a deliberately chosen Classic Dark is indistinguishable from the default and is migrated too — recorded in the ADR. |
| 4 | The macOS **fullscreen** inset above the vault selector must go | On macOS in native fullscreen the workspace top bar reserves no traffic-light strip: the vault selector starts at the bar's own padding. Windowed macOS keeps 76 px; Windows and Linux are untouched. Pure function `(arrangement, fullscreen) -> lead` tested. |
| 5 | Prepare localization (i18n) and route every UI label through it; English stays the active language | One translation layer (`crates/app/src/i18n/`), an embedded English catalog that is the inventory of every translatable message, `tr()`/`t!()` used by every user-visible label in `crates/app/src/ui/**` and the user-facing model labels, a `language` setting with a Settings row, and guards that keep the catalog honest (no missing key, no dead key, no raw label left in the UI modules). |

> **Correction, written after item 5 was built.** The plan above assumed a separate `en.json` and a
> `t!()` macro. Neither survived contact: the message id **is** the English text, so English needs no
> file at all, and a plain `tr()`/`tr_args()` pair covers every call site without a macro (see §7).
> There is no "no raw label left" guard either — that is not a property a source guard can decide
> honestly, and §7 says what is guarded instead.

## 2. Code map

| Area | Files | What changes |
|---|---|---|
| Selection marker, empty rows (1a) | `crates/app/src/ui/window/editor_shaping.rs` (`editor_block_has_dynamic_decorations`), `ui/editor_block.rs` (`selection_covers_block`, `prepare`), `ui/window/editor_render.rs` (band) | the gate that decides whether a row is prepared *with* decorations must use the same predicate the band does |
| Selection marker, rules (1b) | same three files | verify the rule row reaches the dynamic path and the band; add the missing test |
| Find caret (2) | `crates/app/src/ui/window/find.rs` (`render_find_field`) | the caret slot becomes zero-width; the caret is painted inside it |
| Default themes (3) | `crates/core/src/session.rs` (`ThemeSelection::default`, `normalize`, `APP_SETTINGS_SCHEMA`), `crates/app/src/theme/model.rs` | dark default → `Horizon Dark`; schema 14 migration |
| Fullscreen inset (4) | `crates/app/src/ui/window/chrome_helpers.rs` (new pure `topbar_lead`), `ui/window/mod.rs` (`render_topbar`) | macOS: 76 windowed, 0 fullscreen + the bar's own padding |
| i18n (5) | new `crates/app/src/i18n/`, new `crates/app/assets/locales/en.json`, `crates/core/src/session.rs` (`language`), `ui/window/settings.rs` (row), `ui/window/mod.rs` (apply + refresh), `crates/app/src/main.rs` (install at startup) | the layer, the catalog, the setting, the call sites |

## 3. Hypotheses and how each was checked

| # | Hypothesis | Check | Result |
|---|---|---|---|
| 1a | The band code exists but is **unreachable for empty rows** | `prepare` computes `selection_covers_row`, but `mod.rs:25121` only prepares with real decorations when `editor_block_has_dynamic_decorations` is true; that function's selection arm is `range.start < block_end && range.end > block_start`, which is **always false** for a zero-length block (`block_start == block_end`). An empty line has `source.start == source.end`. | **Confirmed by reading** — the row takes the static cache with `BlockDecorations::default()`, so `selection_covers_row` is false and the band is never built. Iteration 93's item 8 was therefore dead code for the rows it was written for. |
| 1b | A rule row does reach the dynamic path | a rule's `VisualBlock::source` is `line.start..line.end` with three bytes of `---` plus the newline, so the interval test can be true | **Confirmed by reading** (`builder.rs:434`); the rule branch paints `.bg(EDITOR_SELECTION_BG)`. Needs a test that pins the *gate* for a rule, not just the branch. |
| 2 | The find field's caret is a 1 px **layout** child, so the run after it is always 1 px right of where it belongs and steps when the caret moves past a glyph | `find.rs:1067`: `div().flex_none().w(rems(1.0/16.0)).h(16px).when(show_caret, bg(TEXT))` — always present, in flow, between the head run and the tail run. Every other single-line field (`mod.rs:17589`, `19883`, `22507`, `settings.rs:1383`) paints its caret inside a **zero-width** box. | **Confirmed by reading.** The find fields are the only two that take layout space. |
| 3 | The default dark theme is `InkVault Classic Dark` and there is no migration | `ThemeSelection::default()` (`session.rs:206`) names it; `normalize` has no theme migration; `APP_SETTINGS_SCHEMA = 13` | **Confirmed.** `Horizon Dark` exists in `assets/themes/inkvault-horizon.json`. |
| 4 | The workspace top bar reserves the strip unconditionally on every non-Windows build | `mod.rs:20288` `#[cfg(not(target_os = "windows"))] chrome.child(drag_pad("traffic-light-drag", 76.0))`; `mod.rs:20322` the focus-mode `controls.pl(76px)`. Iteration 93 changed only `landing.rs`. | **Confirmed.** This is why the reader still sees the inset: the fix landed in the vault *chooser*, not in the workspace. |
| 4b | `window.is_fullscreen()` is live on macOS | gpui 0.2.2 `platform/mac/window.rs:508` reads `NSWindow.styleMask` for `NSFullScreenWindowMask` | **Confirmed** (source). The window repaints on the transition because the content view resizes (`set_frame_size` → `resize_callback` → `bounds_changed` → `Window::refresh`). |
| 5 | UI labels are inline `&'static str` literals spread over the render modules | 2802 prose-looking literals in `crates/app/src`, of which the text sinks (`.child(`, `.label(`, `setting_row(`, `show_notice(`, `format!` templates) are the translatable ones | **Confirmed.** No i18n layer exists (`grep -r "i18n\|locale"` finds only `locale`-free code). |

## 4. Plan and progress

- [x] Reconnaissance, worklog
- [x] Item 4 — fullscreen lead for the workspace top bar (and the Windows dead-code warning it exposed)
- [x] Item 3 — default themes + schema-14 migration
- [x] Item 2 — find caret takes no layout space
- [x] Item 1a — the band itself works (verified live); the gate now shares the band's predicate
- [x] Item 1b — rule rows pinned by two tests; the branch, the flag and the branch *order* all asserted
- [ ] Item 5 — i18n layer, catalog, setting, call sites, guards
- [ ] Gates: fmt, check, clippy, tests, audit
- [ ] ADRs, CHANGELOG, iteration report

## 4a. What each finished item actually is, and why that way

**Item 4 — the fullscreen lead, and the Windows warning.** `chrome_helpers.rs` gained
`topbar_lead(fullscreen) -> TopbarLead { pad, pad_id, padding, clearance }`: one answer for every
platform, so `render_topbar` has **no `#[cfg]` left**. macOS windowed: a 76 px strip that is both the
traffic lights' corner and the drag region (`clearance` 76). macOS fullscreen: no strip, 8 px of the
bar's own padding, `clearance` 0 — there is nothing to clear and a fullscreen window cannot be
dragged. Windows: a 12 px drag pad plus the bar's padding, `clearance` 0 (its caption is at the top
*right*). Linux: the 76 px strip, kept as the only drag handle of an undecorated window. The three
numbers are separate fields because they are three different things that happen to coincide on
macOS, which is exactly how the fullscreen case went missing.
The Windows build the reader ran reported `variant MacosTrafficLights is never constructed`: the
variant is constructed only by the tests on a non-macOS host. It now carries
`#[cfg_attr(not(target_os = "macos"), allow(dead_code))]`, the exact mirror of the attribute
`NoReservedCorner` has carried since iteration 93. The platform question is asked once per frame from
the window's own style mask; the transition resizes the content view, and that resize is what
repaints the bar.

**Item 3 — Horizon Dark by default.** `ThemeSelection::default()` names `Horizon Dark`; the light
default is unchanged. `APP_SETTINGS_SCHEMA` 13 → 14 and `normalize` migrates a stored
`InkVault Classic Dark` (the previous default) to the new one — the same rule the schema-2 font
migration follows, because a value equal to the old default is the only one that cannot be told
apart from "never chose". The three constants live in `session.rs` next to the schema. The fallback
*registry* entry keeps `InkVault Classic Dark` as its emergency palette (`DEFAULT_DARK_THEME` is a
palette name, not a preference), so a missing theme still resolves to something this build can paint.
One pre-existing test pinned the old default (`legacy_settings_load_missing_font_and_workspace_fields_from_defaults`);
it was updated, not relaxed — a legacy `"theme":"dark"` names an *appearance*, so it now resolves to
this build's default dark appearance.

**Item 2 — the caret takes no space.** `render_find_field`'s caret was a 1 px slot *in flow* between
the run before it and the run after it, so every glyph to its right sat one pixel off and stepped
sideways as the caret crossed it. It is now a zero-width box with the bar painted absolutely inside
it — the same shape the app's four other single-line fields use. The audit guard that had pinned the
old shape (`the caret slot is always in the layout and only its colour changes`) asserted the defect
as if it were the contract; it was re-pinned as `the find caret is painted inside a zero-width slot
and never moves the text`, with the reason written next to it.

**Item 1a — the band was already right; the gate was not the cause.** My first hypothesis (the
`editor_block_has_dynamic_decorations` interval test cannot see a zero-length block) is **wrong**:
`a < end && b > start` still holds when a selection straddles a zero-length block, because the
comparison is against the selection. A live probe with the iteration-92 debug bridge confirmed the
whole chain: rows 1 and 3 of `alpha / (blank) / beta / (blank) / gamma` reported
`selection_covers_row = true` with `space = 4.27`, and the band was built on every frame. The reader
then confirmed it visually. The gate change is still kept, for the one case the old test genuinely
missed: a selection whose **start** is exactly the empty row's offset (dragging downward from the
empty line itself), which `start < end` rejects. The gate now calls
`editor_block::selection_covers_block` — the renderer's own predicate — so the two cannot disagree
again.

**Correction to the paragraph above, made while writing the guard.** The first version of that test
asserted a selection that *straddles* the empty row (`0..blank+1`), and I claimed in its doc comment
that the old interval test also **accepted** a selection ending exactly at the row's edge. Both were
wrong, and a mutation probe is what showed it: with the old expression restored the straddling
assertion failed only because the guard's first case is the `start == n` one, and the
"stops at the edge" case passes on the old code too (`end > start` is false there, so the old test
rejected it as well). So the old test was too **strict in exactly one place**, not wrong in two
directions. The guard now pins that one place — `blank_offset..blank_offset + 1`, a drag from the
start of the empty line — and says so; the edge case is kept as an assertion with a comment that it
agrees with the old code, so the two predicates are shown to agree where they should. Probe result:
with the interval test restored, the guard fails at that assertion with its own message; with
`selection_covers_block` back, all four tests pass.

**Item 1b — a selected rule.** A `---` row owns three real bytes (`7..10` in `alpha\n\n---\n\nbeta`),
so it always reached the dynamic path; what needed pinning was the *branch*, not the gate. A
diagnostic run of `prepare` over that document showed the row reporting `is_rule = true`,
`is_blank = false`, `is_hidden_only = false`, `selection_covers_row = true` — i.e. it lands on the
`is_rule` arm, which paints `.bg(EDITOR_SELECTION_BG)` on the row and draws the border that *is* the
rule. The renderer asks `is_hidden_only` **before** `is_rule`, so the two flags are not
interchangeable: a rule that started reporting `is_hidden_only` would lose its border and the
document would show a blank line where the author wrote `---`. Two tests now pin that: one asserts the
four flags for a selected rule (and that nothing is marked while nothing is selected), the other that
a rule outside the selection stays unmarked. The band on a rule is the full readable column and the
rule's own height, not the one-space band an empty line gets — an empty line has no width, a rule has
all of it — and the renderer comment now says that instead of claiming the width matches the
paragraphs around it.

## 5. Decisions and risks

- **D1 — the top bar's lead is one struct, not three `cfg` arms.** `pad`, `pad_id`, `padding` and
  `clearance` are separate because the corner serves three purposes that coincide on macOS only.
- **D2 — the theme default migrates through the schema, not through a "first run" flag.** A stored
  value equal to the previous default is migrated; a deliberately chosen Classic Dark is
  indistinguishable from it and is migrated too. Recorded in the ADR.
- **D3 — the caret is an annotation on a position, so it occupies no layout space.** Five fields,
  one rule; the find bar was the last pair that broke it.

## 6. Check log

| Command | Result |
|---|---|
| `git status --short` (start) | clean |
| `cargo test -p inkvault-core --lib session::` | pass (30 tests) after the theme migration |
| `cargo test -p inkvault-app --bins chrome_helpers` | pass (5 tests) |
| `cargo test -p inkvault-app --bins editor_shaping` | pass (2 tests); probed against the old expression — see §4a 1a |
| `cargo check -p inkvault-app --bins` | pass |
| Live probe (debug bridge 7426, macOS, scratch vault) | `alpha / blank / beta / blank / gamma`, `cmd-a`: blank rows report `selection_covers_row = true`, `space = 4.27`; band built on every frame; reader confirmed visually |


---

## 7. Item 5 as built — the interface is translatable, and the message id is the English text

### 7.1 The one decision everything else follows from

`tr("Editor width")`, not `tr("settings.editor_width")`. The source language **is** the key.

| Consequence | Why it matters here |
|---|---|
| A missing translation cannot become a blank label | The fallback is the id, and the id is a finished English sentence. There is no failure mode that shows `settings.editor_width` or nothing. |
| English needs no file | English is the identity function, so there is no `en.json` to drift from the source. The source *is* the English catalog — 507 ids, counted by `scripts/i18n_catalog.py`. |
| A label keeps its text beside its code | A wording change is a one-line edit, not a two-file edit. |
| The ~950 existing guards survive | Many of them assert on UI *text* (`grep -q "Preparing…"`). `tr("Preparing…")` still contains the literal, so the bulk conversion did not invalidate the audit. Nine guards did need re-pinning, all because the call shape changed, not the text. |

The cost is the usual gettext one: rewording an English message retires its translations. That is
made **visible** rather than silent — the checker names every catalog entry no `tr` call uses.

### 7.2 The layer — `crates/app/src/i18n/mod.rs`

| Piece | Shape | Why |
|---|---|---|
| `tr(msgid) -> &'static str` | one relaxed atomic load, then a `HashMap` hit | ~500 calls per paint. `&'static str` lets a call site pass the result to `.child()`, to a `&'static str` field or to `.into()` with no allocation. |
| the table | `OnceLock<Vec<Table>>`, strings `Box::leak`ed once | A bounded, one-time allocation the size of the catalog, in exchange for a lock-free read path. No `Mutex`, no `RwLock`, no per-frame clone. |
| `tr_in(language, msgid)` | the pure half | A test that asserted through `tr` would depend on process-wide state and race every other test in the binary — the tests run in threads. |
| `tr_args(msgid, &[("name", value)])` | the *translated* template is substituted | `"Saved {n} notes"` and its translation put the number in different places, so the caller names the slot instead of building the sentence around it. |
| `set_language` | demotes an unavailable language to English **at the request** | One place decides, so the file, the picked button and the text on screen cannot disagree. Same rule `AppSettings::normalize` applies to a right-pane mode whose feature is off. |
| `is_available` / `available` | English always; any other language exactly when its catalog holds ≥1 message | An empty catalog is not a broken catalog — it is the honest state of a language nobody has translated. It keeps the picker from offering a button that changes nothing. |
| `catalog_source` / `index_of` | exhaustive `match`, no `_` arm | A new `Language` variant must fail to compile until it has a table *and* an index. A catch-all would let it read the wrong catalog, silently, because every table is non-empty. |

`Language` lives in **core** (`AppSettings.language`), the strings live in **app** (the core has no
interface). `serde(default)` and no schema bump: an absent field and `"en"` mean the same thing, so
there is nothing to migrate.

### 7.3 What ships, and what deliberately does not

`ru.json` is `{}`. The user's instruction was explicit: translating the Russian catalog now costs time
and buys nothing while the English text is still moving. So the layer, the tooling, the setting and
all 507 message ids (615 call sites) are finished, and a translation is now a **data change**. Until one arrives:

- `available()` is one long, so the Settings row is **not built at all** — a picker with one option is
  not a choice. The moment a catalog holds a message the row appears, with no code change and no flag
  to find. Guarded by `a language is offered only where it can change a word`.
- `"language": "ru"` in an older file still loads and resolves to English rather than refusing to
  start.

One string is never translated: a language button is labelled `Language::native_name()`, in its own
language. A reader who has landed in a language they cannot read has to recognise their own in the
list.

### 7.4 The conversion — and the tooling defects it found

`scripts/i18n_convert.py` wraps UI literals in `tr("…")`; `scripts/i18n_catalog.py --check` audits the
catalogs. Both were written because 615 call sites across 19 files is not a hand edit. The
conversion was developed **entirely in a throwaway worktree** (`/Users/user/Dev/inkvault-i18n-probe`,
branch `i18n-probe`) on the user's instruction, and applied to `main` only once that tree was green on
every gate and the remaining work was cosmetic. `diff -r` between the two trees was byte-identical
apart from the new tests.

Eight defects, each found by a gate rather than by reading:

| Defect | Symptom | Fix |
|---|---|---|
| line-continuation `\` in a Rust literal | the literal scan went unbalanced and swallowed following lines | `re.S` on the literal pattern |
| import inserted after the last `use` | it landed inside a function body | insert before the **first** top-level `use` |
| `unreachable!(…)` not seen as a macro | converted the inside of a panic payload | consume `!` before the identifier |
| `const fn` bodies | literals in them were converted, which does not compile | check the nearest `fn` **and** `const fn` header |
| `#[test] fn`, `mod tests` | test fixtures and assertion messages were "translated" | three test-region shapes are skipped |
| doc comments | produced `tr("Save")` inside a `///` line | `comment_spans()` |
| `.expect("…")` | clippy `expect_fun_call` | developer messages are exempt |
| inventory regex matched `as_str("…")` | 164 bogus ids | `(?<![A-Za-z0-9_])` lookbehind |

Two of the checker's own findings were **code** defects, not rule defects, and were fixed as code:
`tr(match mode { … })` hid nine ids from a literal-only checker (now one `tr` per arm), and
`SettingsSection::title`/`FontSettingTarget::title` were `const fn` and could not call `tr` (now plain
`fn`). The checker itself reported its own documentation once — `a tr(match …) would hide nine ids`
in a doc comment — which is why it strips comments before scanning.

### 7.5 The three guards, and the probes that prove them

| Guard | Pins |
|---|---|
| `every locale catalog parses, no key is dead and no message id is computed` | runs `scripts/i18n_catalog.py --check`: every catalog parses, every value is a non-empty string, no dead key, no duplicate key (checked on the raw text, because a JSON parser keeps the last one silently), no `tr(computed)`, and every `{slot}` set agrees between a message and its translation. |
| `the layer reads one atomic and hands out static text` | one `AtomicUsize`, relaxed load/store, no lock import; `tr`/`tr_in` return `&'static str`; `tr_args` returns `String`; `Box::leak` is the only leak; `OnceLock<Vec<Table>>`; `.unwrap_or(msgid)` is the fallback; `set_language` consults `is_available`; `catalog_source`/`index_of` are exhaustive with no `_` arm. |
| `a language is offered only where it can change a word` | the row is drawn only when `available().len() > 1`; a button is labelled `native_name()` and never `tr(native_name())`; `choose_language` tells the layer **first** and persists what it *resolved*, not what was clicked; both entry points (`launch`, `reopen_main_window`) set the language before the first frame. |

All three were mutation-probed (one at a time, with a backup and a restore, and never while an audit
ran): a dead key in `ru.json`, `.unwrap_or(msgid)` → `.unwrap_or("")`, and re-inserting the raw-click
assignment each turned **its own** guard red and no other. `ru.json` is `{}` again and
`python3 scripts/i18n_catalog.py --check` reports `ok: 507 message ids, 1 catalog(s)`.

One guard-writing trap, hit again: the first version of the layer guard had
`` `&'static str` `` in a **comment inside the heredoc**, which closed the `bash -c` string and turned
the rest of the guard into shell commands — the iteration-74 failure. `scripts/audit-quote-check.py`
caught it (`line 11314 col 4`), and the fix is `q = chr(39)` plus reworded prose, the same escape hatch
five other guards already use.

### 7.6 What is *not* guarded, and why

There is no guard that says "every user-visible string goes through `tr`". Deciding that from source
text means classifying literals — font names, theme names, paths, element ids, `format!` fragments and
CSS-ish tokens all look like labels — and a guard that has to be taught exceptions every week is a
guard that gets weakened instead of fixed. What *is* guarded is the layer's contract and the catalogs'
honesty; a new label written without `tr` stays English, which is the active language, so it fails
visibly in the first translation rather than silently in the code.

### 7.7 Check log — item 5 and the guards

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` (probe worktree, after the conversion) | 0 errors, 0 warnings |
| `cargo test --workspace --locked` (probe worktree) | 27 test binaries ok |
| `bash scripts/source-audit.sh` (probe worktree) | 954/954 PASS |
| `diff -r` probe tree ↔ main | byte-identical apart from the new `editor_block.rs` tests |
| `cargo check -p inkvault-app --all-targets` (main, after the Language row) | 3 errors → fixed: `render_language_row` returned `Stateful<Div>` where `setting_row` returns `Div`; two `&[("name", active_name)]` borrowed a `String` as `&str` (`active_name.as_str()`); and a redundant `self.settings.language = language;` was removed from `choose_language` rather than kept as dead code. Re-check: clean. |
| `python3 scripts/i18n_catalog.py --check` | `ok: 507 message ids, 1 catalog(s)` |
| `python3 scripts/i18n_catalog.py --report` | `ru: 0/507 (0%)` |
| three iteration-94 guards, run in isolation | 3/3 PASS |
| mutation probes on all three | each turned its own guard red; files restored (`ru.json` is `{}`) |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK` (after the `&'static str` comment was reworded) |

---

## 8. Final gates in the main tree, and what they caught

| Command | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo check --workspace --all-targets --locked` | clean |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **red at first** — `collapsible_if` in `crates/app/src/git/command.rs:1312`, iteration 93's copy-boundary code, untouched by this iteration. Fixed as a `let` chain; green afterwards. |
| `cargo test --workspace --locked` | all test binaries pass |
| `bash scripts/source-audit.sh` | **957/957** after the first run reported 3 failures |
| `python3 scripts/i18n_catalog.py --check` | `ok: 507 message ids, 1 catalog(s)` |
| `python3 scripts/audit-quote-check.py scripts/source-audit.sh` | `OK` |
| `bash scripts/source-audit.sh` (after the docs guard) | **958/958** |

The three audit failures were all **re-pins**, not regressions — the invariant held and the literal
moved:

| Guard | Why it broke | Re-pinned to |
|---|---|---|
| `the read-only lock refuses every editor change and shows the lock in the chrome` | `checked_row(…, tr("Read-only"), …)` is now five lines after rustfmt, and the pin was one line | the whole call, over **whitespace-flattened** source — a formatting change can no longer fail it, a hard-coded checked state still can |
| `Iteration 54 a windowless app reopens its main window` | `open_main_window_with(load_settings(), …)` became `open_main_window_with(settings, …)`, because the language layer reads the settings before the window opens | the new call **plus** the ordering: the settings are read before the window is opened |
| `Iteration 79 the theme decision block carries Apply and Reset defaults in one row` | the pending sentence became a `tr_args` id | `Previewing {name} — not applied yet` |

A fourth guard was added last — `Iteration 94 the decision records, worklog and report are bundled` —
and probed by changing one ADR's date: it failed, and passed again after the restore.

**The probe worktree is gone.** `/Users/user/Dev/inkvault-i18n-probe` and branch `i18n-probe` were
removed after `diff -r` showed `main` holding the newer version of every file that differed (the probe
had the pre-`tr_args` snapshot of both scripts). Nothing unique to it survived; the gates it was
created to validate are the ones recorded above.

---

## 9. The translator handoff, and the id that was not a message

`scripts/i18n_task.py` is the other half of "a translation is a data change": `--export` writes one
self-describing Markdown file (the ids, the rules, the exact answer format, a glossary), `--import`
reads it back, validates it and writes `crates/app/assets/locales/<code>.json`.

**The export found a defect in the checker.** It reported **508** ids where the source draws **507**:
`i18n/mod.rs` holds `tr_args("Saved {n} notes", …)` in a *test*, and `message_ids()` scanned the layer
as if it were a call site. A translator would have been handed a fixture, and every coverage figure
was one too high. `message_ids()` now skips `crates/app/src/i18n/` for the same reason
`computed_calls()` already did, so `--check`, `--report` and `--export` agree on 507.

Measured, after the fix: **507 message ids**, **615 call sites** in **19 files**, **4** ids with a
placeholder. The 4 are the whole plural problem — `Active now: {name}`, `Previewing {name} — not
applied yet`, `Previewing {mode} mode — Apply keeps this selection.`, `Preview selection changed to
{name}. The currently active appearance updates immediately.`

Round trip verified end to end, then reverted:

| Step | Result |
|---|---|
| `--export` | 507 lines, 4 with placeholders |
| `--import` on the untouched file, `--dry-run` | `0/507 translated (0%)`, 507 named as untranslated |
| `--import` with one translation that drops `{name}` | `FAIL line 6: 'Active now: {name}' has slots ['name'] but the translation has []`, nothing written |
| `--import` with all 507 filled by a synthetic value | `507/507 (100%)`, `ru.json` written |
| `i18n_catalog.py --check` on that catalog | `ok: 507 message ids, 1 catalog(s)`; `--report` → `ru: 507/507 (100%)` |
| `git checkout crates/app/assets/locales/ru.json` | back to `{}` — the synthetic catalog was a test, not a translation |

The file is at `/tmp/inkvault-i18n-ru/TRANSLATION-TASK.md` (regenerate with
`python3 scripts/i18n_task.py --export --language ru --out <dir>`).

---

## 10. The translation landed

The translator's answer came back as a bare JSONL file (`tmp/deepseek_jsonl_20261022_cdc254.txt`,
506 newlines = 507 objects, the last without a trailing newline). The importer was taught that shape:
**a file with no fence is read whole**, because the format is the contract, not the wrapper.

### 10.1 Acceptance — what was checked before the merge

Mechanical, all 507:

| Check | Result |
|---|---|
| every id known, none duplicated, every `ru` a non-empty string | pass (importer) |
| `{placeholder}` sets agree with the id | pass (importer) |
| `ru` identical to the id (a copy-paste masquerading as a translation) | 0 |
| `ru` with no Cyrillic at all | 0 |
| `...` where the English has `…` | 0 |
| `--` where the English has `—` | 0 |
| English curly quotes left un-russified | 0 |
| non-breaking spaces introduced | 0 |
| terminal period added where the id has none / dropped where it has one | 0 / 0 |
| `KEEP_VERBATIM` terms (InkVault, Git, Markdown, macOS, PT Sans, TTS, …) surviving inside a translation | pass, sampled across ten terms |
| glossary adherence (vault → хранилище, note → заметка, plugin → плагин, theme → тема, folder → папка) | pass, sampled |
| `ё` written where the word has it | 51 strings use it, none avoid it inconsistently |

Judgement calls, read rather than computed: 152 strings are more than 1.3× the English length, but
nearly all of that is short words where Russian is structurally longer (`Stop` → `Остановить`); on
sentences ≥ 25 characters the worst ratio is 1.68 (`Historical preview is read-only` → `Исторический
предпросмотр доступен только для чтения`), which reads correctly and sits in a status line. Accepted.

### 10.2 What was re-enabled, and what the landing broke

- **The Settings row is back without a code change** — `available()` is two long, so the
  `available().len() > 1` gate opens by itself. That was the design; this is it working.
- **One test broke, and it was the test's fault.** `the_active_language_only_ever_becomes_one_this_
  build_can_draw` asserted `set_language(Ru)` demotes to English — an assertion about the *data*,
  not the rule. It now walks `Language::ALL` and asserts the rule: the request resolves to itself
  when `is_available`, and to English when it is not. When the catalog was empty it took the demotion
  branch; today it takes the other, and neither is special.
- **The module docs said `ru.json` is `{}` deliberately** — true at delivery, false now. Rewritten.
  Same for the call-site comment above the language row. The ADR is **not** touched: it is frozen,
  and it records the decision at acceptance; the data change it anticipated is recorded here.
- **The importer accepts a bare JSONL answer** (no fence, no prose). The exported task file remains
  the canonical shape for a translator agent, because the rules and the payload travel together.

### 10.3 The drift guard

`scripts/i18n_catalog.py --coverage` — invariant 6, and the answer to "how do we notice a label that
lands without a translation": **every shipped catalog must translate every message id the source
draws.** It names the catalog and the missing ids and fails. The unified audit (`scripts/source-audit.sh`)
runs it as its own guard next to the honesty guard (`--check`), so there is still one gate and one
place to look; a language still being translated stays out of `assets/locales/`, because that
directory is what the binary embeds and the fallback makes an *absent* file safe while a half-file is
a promise.

Probed: removing one key from `ru.json` → `FAIL ru.json: 1 untranslated message id(s)` naming the id;
restored, `ok: every catalog covers all 507 message ids`.
