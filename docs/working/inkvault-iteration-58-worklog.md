# InkVault — iteration 58 worklog (survives context compression)

**Task:** five follow-up changes to the workspace shell and the editor.
**Baseline:** end of iteration 57 (`f0f27f0`; audit `PASS=788 FAIL=0`, 788 guards; 605 tests, 21 suites).
**Deliverables:** this worklog → implementation → guard updates → `docs/iteration_reports/inkvault-iteration-58-report.md`
→ `dist/inkvault-iteration-58-result.zip`.

`project-id` = `inkvault` (report `inkvault-iteration-58-report.md`; zip `inkvault-iteration-58-result.zip`).

---

## 0. Repo facts (do not re-derive)

- Workspace crates: `crates/{app,core,markdown-cleanup,plugin-runtime,search-index}`; Rust 2024, gpui `=0.2.2`.
- The workspace UI lives in **`crates/app/src/ui/window.rs`** (~38k lines). The right pane's chrome lives in
  **`crates/app/src/ui/right_pane.rs`**; the editor core in `crates/core/src/document/editor_adapter.rs`.
- Toolchain is NOT on PATH: `export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`.
- Verification gate (all four):
  1. `bash ./scripts/source-audit.sh` (= `just audit-source`) — must be `FAIL=0`. Run `bash -n` first.
  2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
  3. `cargo fmt --all --check` (run `cargo fmt --all` first)
  4. `cargo test --workspace --locked`
  `cargo deny` is **not installed** → report `not-run`, never passing.
- Docs are append-only. New ADR in `docs/adr/` with `Supersedes:` in the NEW file only; append to
  `docs/adr/README.md`. **The handbook is frozen** — never edit it.
- **Never edit `scripts/source-audit.sh` while an audit runs**; never run audit + guard probe concurrently.
  `pgrep -fl "source-audit.sh|guard_probe.py"` first.

---

## 1. The five requests, mapped to code

| # | Request (RU → intent) | Where | Status |
|---|---|---|---|
| 1 | The right pane's top **"Outline" header block** becomes a **filter field for headings** — same input as the left sidebar's flat-list filter (type to narrow the heading list) with a **clear (×)** control. | `render_right_pane` (`right_pane::header(mode.label(), …)`); `render_outline_pane`; new `outline_filter` state | TODO |
| 2 | The **"Outline" text label is not needed** — the bottom switcher icon already carries the meaning via its hover tooltip. | `right_pane::header`; `right_pane_mode_button` (tooltip already `mode.label()`) | TODO |
| 3 | Clicking the **outline icon** (bottom switcher; the control that makes the right pane an outline) must **centre the list on the heading that contains the caret** — the active heading is already highlighted; now bring it into view. Skip it when the filter has removed that heading. | `right_pane_mode_button` `on_click` → `set_right_pane_mode`; new scroll-to-active on the `outline_list` | TODO |
| 4 | **Turn the selection into a fenced code block** (```` ``` ````), like Obsidian's `cmd+§` (the key above Tab). Selected text → convert it; no selection → convert the current line. | `keymap.rs` (already binds `cmd-§` / `cmd-\`` → `ToggleCodeBlock`); `on_toggle_code_block` → `apply_markdown_code_block` → `EditorAdapter::toggle_markdown_code_block` | **ALREADY EXISTS** — verify + close the gaps |
| 5 | Make the **topbar a little shorter** again. | `NORMAL_TOPBAR_HEIGHT` (window.rs:234) and its four dependents | TODO |

### Request 4 — what already exists (verified by reading)

- `crates/app/src/keymap.rs:70-74`: `KeyBinding::new("cmd-§", ToggleCodeBlock, None)` + `ctrl-§` + `cmd-\`` + `ctrl-\``.
- `window.rs:20317` `on_toggle_code_block` → `apply_markdown_code_block` (window.rs:20264) →
  `EditorAdapter::toggle_markdown_code_block` (`editor_adapter.rs:599`).
- The core routine already implements exactly the asked-for semantics: with a selection it fences every
  physical line the selection touches; with no selection it fences the current line; if the target is already
  inside a fence it removes that fence (toggle); all one undo step.
- **Why `cmd-§` reaches it on macOS** (checked against gpui 0.2.2, not assumed):
  `Keystroke::parse` splits `"cmd-§"` on `-` → `["cmd", "§"]`; `§` is 2 bytes so the `len() == 1` shift rule
  does not apply and the key string stays `"§"`. The macOS backend (`platform/mac/events.rs::parse_keystroke`)
  takes `charactersIgnoringModifiers`, and under `command` uses `chars_for_modified_key(keyCode, CMD_MOD)`,
  which is the cmd layout — the ISO key above Tab yields `§` there. So the parsed binding and the incoming
  keystroke agree.
- **The real gaps found:**
  1. `apply_markdown_code_block` does **not** check the document is Markdown, while its sibling
     `apply_markdown_wrap` does (`window.rs:20176-20186`). A fenced block inserted into a `.rs`/`.json` file
     is a corruption, not a feature. **Fix.**
  2. Nothing in the app tells the reader the chord exists — there is no in-app discoverability for it.
     **Fix** by listing it where the other editor formatting chords are surfaced.

### Request 3 — how the outline list scrolls

`outline_list` is a `ListState` (window.rs:6226) with fixed `RIGHT_PANE_ROW_HEIGHT` rows, so centring is one
`scroll_to(ListOffset { item_ix, offset_in_item })` — the same address iteration 57 established. The index to
centre is the **filtered** index of the caret's heading, which is why the filter and the centring have to be
designed together: the filter produces the row list, and the centring needs the index *within that list*.

---

## 2. Key code locations (verified by reading, iteration 58)

- `crates/app/src/ui/right_pane.rs`
  - `RIGHT_PANE_HEADER_HEIGHT = 34.0` (32), `RIGHT_PANE_ROW_HEIGHT = 24.0` (41),
    `RIGHT_PANE_SWITCHER_HEIGHT = 32.0` (34), `RIGHT_PANE_SWITCH_SIZE = 26.0` (37).
  - `RightPaneContent::Outline { headings: Arc<[OutlineHeading]>, active: Option<usize> }` (53-59).
  - `fn header(label: &'static str, text_size: Pixels) -> Div` (133) — the block to replace.
  - `fn outline_row_indent(level: u8) -> f32` (66).
- `crates/app/src/ui/window.rs`
  - `NORMAL_TOPBAR_HEIGHT = 40.0` (234). Dependents: `render_topbar` h (25758), git popup `popup_top`
    (26448), document menu anchor `.top(...)` (29765), `git_popup_right` sum (31669).
  - Right pane: `render_right_pane` (23544) — `.child(right_pane::header(mode.label(), text_size))` (23562);
    `render_right_pane_body` (23638); `right_pane_content` (23649); `right_pane_outline` (23656);
    `render_outline_pane` (23680); `sync_outline_list_rows` (23763); `activate_outline_heading` (23806);
    `render_right_pane_switcher` (23844); `right_pane_mode_button` (23862);
    `status_right_pane_toggle` (23902).
  - `set_right_pane_mode` (19437), `set_right_pane_visible` (19421), `toggle_right_pane` (19417).
  - Sidebar filter (the model to mirror): `struct SidebarFilterState` (4831);
    constants `SIDEBAR_FILTER_HEIGHT/INPUT_HEIGHT/CLEAR_SIZE/CLEAR_INSET/CLEAR_RESERVE` (190-202);
    `render_sidebar_filter` (23237); text methods `12563-12935`; `handle_sidebar_filter_key` (12861);
    `clear_sidebar_filter` (12849); `focus_sidebar_filter` (12633).
  - `impl EntityInputHandler for WorkspaceWindow` (32495) — routes by "which field accepts platform input",
    in priority order: vault switcher → sidebar filter → search → find → editor.
  - Editor formatting: `formatting_targets_editor` (20160), `apply_markdown_wrap` (20169),
    `apply_markdown_code_block` (20264), `on_toggle_code_block` (20317); actions registered at 34361-34369.
- `crates/core/src/document/editor_adapter.rs`: `toggle_markdown_wrap` (530), `toggle_markdown_code_block`
  (599), `toggle_markdown_heading` (667).
- `crates/core/src/markdown/outline.rs`: `outline_headings`, `OutlineHeading { level, text, offset }`,
  `active_outline_index` (in `crates/core/src/markdown/`).

---

## 3. Design decisions

### 3.0 What was actually implemented (running log)

Baseline verified: `f0f27f0`, toolchain `1.98.0` on PATH via the export below. `cargo check
--workspace --all-targets --locked` clean (no warnings) after the refactor below.

- **`ui/filter_field.rs`** — the shared state + text editing, plus `FilterTarget` gaining `index()`
  (the per-field cell slot), `text_size()`, and the four element ids (`row_id`/`input_id`/`text_id`/
  `clear_id`). `FilterField` gained `select_all()`. Tests added for all three.
- **`window.rs`** — `SidebarFilterState` is now a type alias of `FilterField`; `outline_filter` added;
  `filter_bounds` is `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` and
  `filter_mouse_selection_anchor_utf16` is `[Option<usize>; 2]`, both indexed by `FilterTarget::index()`.
  Every sidebar-named filter method became a *target-parameterised* one
  (`filter_field`/`filter_field_mut`, `active_filter_target`, `focus_filter`, `release_filter_fields`,
  `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`,
  `update_filter_drag`, `end_filter_drag`, `move_filter_caret`, `move_filter_caret_to_edge`,
  `replace_filter_text`, `delete_filter_text`, `clear_filter`, `handle_filter_key`,
  `copy/cut/paste_filter_*`, `select_all_filter`). `sidebar_filter_folded` stayed (guarded by name).
- **The render builder** — `render_filter_field(target, row_height, cx)`; `render_sidebar_filter` is a
  two-line delegate passing `FilterTarget::Sidebar` + `SIDEBAR_FILTER_HEIGHT`.
- **The pane header** — `render_right_pane_header(mode, cx)`; `right_pane::header` is **deleted** (the
  mode's name lives in the switcher's tooltip, which `RightPaneMode::label` is documented for).
- **The outline projection** — `right_pane_outline` filters with `outline_filter.matches` and resolves
  `active` **in filtered space** by offset. An empty filtered list is an empty pane, not
  "No headings in this note" (that message is about the note).
- **Centring** — `pending_outline_center` set by `set_right_pane_mode` (before its early return, so a
  second click on the icon re-centres) and by `set_right_pane_visible(true)`; consumed by
  `render_outline_pane` **after** `sync_outline_list_rows`. `centre_outline_row` chooses the row that
  should sit at the *top* (`offset_in_item` stays 0, index never negative) so the ADR-0058 anchor rule
  holds.
- **Request 4** — the chord and the routine already existed; the defect fixed is the **missing Markdown
  guard**. It is now one shared predicate, `markdown_formatting_document()`, asked by **all four**
  Markdown commands (wrap/heading/separator/code-block), not just the code block: three siblings had
  the check and the fourth silently did not, which is the shape of defect a shared predicate removes.
- **Request 4, discoverability — deliberately NOT done.** The worklog's original gap #2 was "surface the
  chord". There is **no** surface that lists the editor's formatting chords: the spotlight command
  palette (`crates/app/src/spotlight/commands.rs`) carries nine navigation/file commands and **zero**
  formatting commands. Adding one entry for the code block alone would be an arbitrary partial list, so
  the honest next-iteration item is "surface the editor's formatting chords as a group". Recorded in the
  report's "what matters next iteration".
- **Request 5** — `NORMAL_TOPBAR_HEIGHT` 40.0 → **36.0** (28 px control + 4 px either side). The four
  dependents all read the constant: `render_topbar` h (25779), git popup `popup_top` (26469),
  vault-switcher popup `.top(... + 4.0)` (29786), document menu anchor (31690). `git_popup_right` is a
  horizontal sum and does not move.

### 3.1 One filter field, two users (requests 1 + 2)

The sidebar filter is ~40 methods of hand-written text input (caret, UTF-16 selection, word motion, drag,
IME marked range, clipboard). Copying it for the outline would guarantee the two drift. So:

- New module **`crates/app/src/ui/filter_field.rs`** holding the *pure* field state and its text editing:
  `FilterField { query, focused, selection_utf16, selection_reversed, marked_range_utf16 }` plus the methods
  the sidebar's free-standing functions currently spell out (normalized range, caret, set-selection, word,
  adjacent caret, move caret, move to edge, replace text, delete text, selected text, clear).
- `SidebarFilterState` becomes an **alias** of `FilterField`, so every existing `self.sidebar_filter.<field>`
  access compiles unchanged and the guard's pinned method names keep working.
- The field's *markup* moves to one builder, `render_filter_field(target, cx)`, parameterised by a
  `FilterTarget { Sidebar, Outline }` so the pointer/clear handlers can be routed to the right field.
- `render_sidebar_filter` and the outline's header both call it.

**Consequence for the audit:** the sidebar-filter guard asserts strings inside `body("render_sidebar_filter")`.
Those assertions move to `body("render_filter_field")`, and the guard additionally asserts that
`render_sidebar_filter` *delegates* to it — so the sidebar cannot silently lose its field. This is a guard
change that preserves intent; it is recorded in the ADR and the report.

### 3.2 The outline header becomes the filter (requests 1 + 2)

`render_right_pane` stops calling `right_pane::header(mode.label(), …)`. The header strip is now the filter
field, at the same height, so the pane's vertical rhythm does not change. The mode label is not lost: the
bottom switcher button's hover tooltip already carries `mode.label()`.

### 3.3 Centring the caret's heading (request 3)

- The filter produces the visible heading list. `active` must be recomputed **against the filtered list**, not
  the raw heading list, or the highlight and the centring point at the wrong row.
- On `set_right_pane_mode` / pane reveal, request a one-shot "centre the outline on the active row" — a
  pending field on the window consumed by `render_outline_pane`, so it happens after the list has the rows
  (the list's item count is spliced during render, and `scroll_to` before that would clamp against a stale
  count).
- If the active heading is filtered out, no scroll happens (nothing to centre).

### 3.4 Request 4

- Add the missing Markdown guard so the chord cannot fence a non-Markdown document.
- Surface the chord where the editor's other formatting chords are surfaced (discoverability).

### 3.5 Request 5

- Lower `NORMAL_TOPBAR_HEIGHT` by one step and re-check the four dependents, all of which read the constant
  rather than a literal, so a single change moves them together. The one hand-computed value to re-check is
  `git_popup_right` (31669).

### 3.6 Requests 6 + 7 (added mid-iteration) — the two speakers, and the copy confirmation

**6. The code block's copy control says `COPIED` for three seconds.**
- The control is built in the **free function** `render_editor_block` (34948), which has no `&mut self`; it
  reaches the window through `copy_weak.update(app, |this, cx| …)`. So the confirmation has to be *state on
  the window*, not a local: `code_copied: Option<CodeCopyConfirmation>` + `code_copy_token: u64`.
- `CodeCopyConfirmation { document_id, block_index, token }`. Keyed on the document as well as the index,
  because every note has a block 3; the token is what lets the expiry task retire *its own* confirmation
  (a second copy replaces the slot and bumps the token, so the older timer finds a token it does not own).
- `confirm_code_copy` sets the slot and `cx.spawn`s `Timer::after(CODE_COPY_CONFIRMATION_TTL)` — the same
  `cx.spawn(async move |this, cx| { Timer::after(…).await; this.update(cx, …) })` shape the file tooltip
  already uses (18968).
- The flag reaches the row as a **plain pair** captured before the list closure
  (`workspace.code_copied.map(|c| (c.document_id, c.block_index))`), not as a borrow of the workspace during
  prepaint — the row closure is rebuilt every render, so the snapshot is current.
- The control gets `min_w(CODE_COPY_CONTROL_MIN_WIDTH)` so the longer label does not reflow the language
  chip beside it.
- **The existing `show_notice("Code copied")` toast is kept.** A guard pins it
  (`code copy gives transient feedback`, audit line 406) and it is not what the request asked to change; the
  label is the in-place confirmation, the toast is the window-wide one. Both are documented in the report.

**7. Two speaker indicators.**
- **Breadcrumb (top right of the file name, right of the read-only lock).** Shown when Read Aloud is
  *engaged on this note*: `read_aloud_targets_active_document()` = a plan exists whose `document_id` is the
  active document, **and** the status is not `Idle`/`Finished`/`Error`. `Paused` counts, because a pause is a
  session the reader has not stopped. Painted in `ACCENT`, because unlike the lock it marks something in
  flight; appended **after** the lock so it is the trail's last element.
- **Bottom bar (immediately left of the save readout).** Shown when sound is actually playing:
  `read_aloud_is_audible()` — the worker's own `audible` flag, true only while a chunk is being produced.
  `Preparing` is silent, a pause is silent. It is **outside** the `show_status_bar` gate, like the rail and
  the pane toggle, because it is a control: clicking it calls `follow_read_aloud_position`, which opens the
  spoken note (`file_id_for_document` → `navigate_to_file(…, CurrentTab)`) and scrolls/places the caret at
  the chunk being spoken. It does **not** turn `follow` on — that is a mode, and the click is a one-off move.
- `Document::file_id` (core) is what makes the document→file hop one field read; `vault.tree.node(file_id)`
  supplies the name for the tooltip.

### 3.7 The third pass — three corrections to what 3.6 had just built

Three requests arrived after §3.6 landed, all of them corrections to it. Recorded in **ADR-0061**, which
supersedes two rules in ADR-0060.

**8. The two speakers wear the chrome grey, not the accent.**
- `icons::icon(icons::TTS_SPEAKER, 12.0, ACCENT)` → `ICON_MUTED`, at **both** call sites: the breadcrumb in
  `render_document_breadcrumbs` and the status strip in `status_read_aloud_button`. The read-only lock beside
  the breadcrumb speaker is already `ICON_MUTED`, so the pair now reads as one family of statements *about the
  file*; the accent stays for the control the reader is acting on.
- Nothing else moved: the breadcrumb speaker is still the trail's last element (after the lock), the status
  speaker still leads the strip left of `Saved`, and both gates are unchanged.

**9. A pause must remove the status-bar speaker.**
- Root cause found by reading `ReadAloudState` (in `plugins/read_aloud.rs`), **not** by guessing:
  - `started()` sets the private `audible = true` — "this chunk has begun";
  - `pause()` sets `status = Paused` and **deliberately leaves `audible` alone**, because `resume()` reads it to
    choose between returning straight to `Playing` and going back to `Preparing`;
  - `completed()` while paused clears `audible` and defers the terminal event.
- So `audible` is the **resume's input**, not the speaker's answer, and `read_aloud_is_audible()` deferring to
  it was wrong. The fix is at the **question**:
  `self.read_aloud.is_audible() && self.read_aloud.status == PlaybackStatus::Playing`. Clearing `audible` in
  `pause()` would have silenced the glyph *and* broken the resume transition in the same edit — the wrong fix,
  and the one the request's wording invites.
- The **breadcrumb** predicate (`read_aloud_targets_active_document`) is deliberately untouched: a pause still
  shows "this note is being read". The two glyphs answer two different questions and only one of them is about
  sound.
- The **editor's spoken-chunk highlight** (`read_aloud_highlights`) also still calls
  `ReadAloudState::is_audible()` directly, so a paused session keeps showing the passage. The in-chunk band was
  *already* silent on pause, because `pause_read_aloud_clock` freezes the anchor and
  `estimate_read_aloud_offset` returns `None` without it — so nothing there needed changing.
- Because the predicate reads the status rather than a list of silent states, `Preparing` and any future
  non-`Playing` status are covered for free.

**10. The filtered lists mark the text that matched.**
- **`FilterField::match_range(&self, text) -> Option<Range<usize>>`** returns the byte range of the first
  case-insensitive occurrence of the folded query. `matches()` is rewritten in terms of the same free
  `folded_match(needle, text)` helper, so "does it match" and "where did it match" are one rule — two
  implementations would be two chances to mark a row the filter kept for a different reason.
- The range is measured in `text`'s **own** bytes, which is what a highlight needs. A lowercased *copy* is not
  a usable index space: lowercasing can change a character's byte length — `İ` (U+0130) folds to `i` + U+0307 —
  so an offset found in the copy can land inside a character of the original. Hence folding one character at a
  time and comparing as it goes, rather than `to_lowercase()` on the whole string.
- **ASCII fast path** compares bytes via `eq_ignore_ascii_case` and allocates nothing, because the sidebar asks
  this **once per row per frame** over every file in the vault. The Unicode path allocates per candidate start,
  bounded by the label's length, and is only reached by a non-ASCII query.
- **`filter_match_highlights(filter, text)`** (a free function beside `trailing_ellipsis_to_width`) builds the
  mark: the matched span in `TEXT` over `SEARCH_MATCH_BG` — deliberately the *same* look the spotlight palette
  already puts on its matched terms.
- **Three surfaces, each cloning the field it filtered with** into the `list` closure (the closure cannot
  borrow the window): `let tree_filter = self.sidebar_filter.clone();` in `render_tree`,
  `let flat_filter = self.sidebar_filter.clone();` in `render_flat_files`, and
  `let outline_filter = self.outline_filter.clone();` in `render_outline_pane`. Passing the *filtered* field
  is what stops a mark pointing at text the filter never read.
- The paint site is `StyledText::new(<label>).with_highlights(<highlights>)`. In the outline the label is the
  **painted** one (after `trailing_ellipsis_to_width`), because the ellipsis may have cut the match off and a
  range past the visible text would mark nothing at best.

### 3.8 The fourth pass — the code block chord on a layout with no Command character

The reader reported that request 4's chord does nothing: pressing `Cmd` and the key above Tab (which is `ё` on
their layout) produces nothing. Recorded in **ADR-0062**, which supersedes nothing — the chord had no ADR and
no guard, which is why it could be dead with four gates green.

**The measurement (do not re-derive; do re-run if the layout changes).**
- GPUI names a keystroke by the character macOS derives for the physical key **under the Command layout**:
  `parse_keystroke` (`gpui-0.2.2/src/platform/mac/events.rs:297`) sets
  `key = chars_for_modified_key(keyCode, CMD_MOD)` whenever Command is held; `Keystroke::should_match`
  (`src/platform/keystroke.rs:82`) has one fallback (binding key vs typed `key_char`) and macOS sets
  `key_char = None` whenever control/Command/fn is down, so under Command the `key` string is the whole story.
- Measured with a Swift replica of `chars_for_modified_key` (`UCKeyTranslate`, `modifierKeyState` for Command is
  `cmdKey >> 8` = **1**, layout data from `TISGetInputSourceProperty(src, kTISPropertyUnicodeKeyLayoutData)`):
  - ABC — keycode 10: none `§`, **cmd `§`**; keycode 50: none `` ` ``, **cmd `` ` ``**.
  - **Russian – PC — keycode 10: none `ё`, cmd EMPTY**; keycode 50: none `]`, **cmd `` ` ``**.
- Keycode 10 is the ISO-section position (the key above Tab on an ISO keyboard); keycode 50 is the ANSI grave
  position. The reader's `ё` is keycode 10, so under Command macOS gives that key **no character at all** and
  GPUI builds `Keystroke { key: "", modifiers: { platform } }`.
- Scan of keycodes 0..=127: on Russian – PC the only **printable** key with an empty cmd translation is 10
  (the rest are modifier/F-keys, which GPUI names from the `NSF1..NSF35`/arrow constants, so they never arrive
  empty). On ABC there is no printable one.
- Consequence: `cmd-§` cannot match, `cmd-\`` cannot match, and **`cmd-ё` could not match either** — `ё` never
  reaches the keymap while Command is down. The obvious reading of the bug is the wrong one.

**The fix — bind the empty key.**
- `bind` gains `KeyBinding::new("cmd-", ToggleCodeBlock, None)` and `KeyBinding::new("ctrl-", …)`. `"cmd-"`
  parses to `key == ""` with only Command set: `"cmd-".split('-')` yields `["cmd", ""]`, `cmd` takes the
  modifier `continue`, and the trailing empty component falls through to `key = Some("")`. **Proven by
  running it**, not by reading: a temporary test asserting exactly that was compiled and passed, then removed
  and re-added as the permanent test below.
- This is a rule, not a table: it names the keys a layout gives **no** Command character, which is a
  structural condition. A per-language list would be incomplete by construction, because for some layouts
  there is no character to name.
- The rule is written at the binding (keycode, layout, the measured fact, and the counter-example `cmd-ё`),
  pinned by `the_code_block_chord_can_name_a_key_the_command_layout_has_no_character_for` in a new
  `#[cfg(test)] mod tests` in `keymap.rs`, and covered by guard `PY58L`.
- Rejected and recorded in the ADR: `cmd-ё` (dead code that looks alive); a per-language table (incomplete by
  construction); a local `NSEvent` monitor matching the physical keycode (the literal fix — layout-proof, but
  needs a new platform module, `objc2-app-kit`'s `NSEvent` feature which is currently off, and unsafe FFI,
  macOS-only, for one chord; it is the recorded fallback).
- **CONFIRMED NOT WORKING.** The reader tried it on the reporting machine, on Russian – PC, and `Cmd+ё` still
  does nothing. The measurement above is necessary but not sufficient: it proves the binding *can* name the
  key; the chord still does not fire. Two explanations survive and cannot be told apart today:
  1. **The keystroke never reaches the keymap.** GPUI's macOS `keyDown` hands a Command press with no `key_char`
     to the **input context first** (`src/platform/mac/window.rs:1709`) and only runs the keymap if it declines;
     and the focus path's key listeners can stop propagation before the keymap runs (`src/window.rs:3878`).
  2. **The binding fires and `ToggleCodeBlock` refuses** — it is gated by `markdown_formatting_document()`.
  The second cannot be ruled out because **`ToggleCodeBlock` has no second entry point**: it is registered in
  `keymap.rs`, handled in `window.rs:20430` and declared in `commands.rs:37`, with no palette, menu or toolbar
  entry. So a failure cannot be localised, and every fix is a guess.

**The remaining work, in order (this is the "needs further work" note the reader asked for).**
1. **Give the command a layout-independent way in, first.** GPUI resolves a *named* key from the keycode, not
   from the layout, so a chord such as `Cmd+Alt+Enter` is identical on every layout. Binding it is two lines and
   it settles the question by experiment: if it fences a code block, the command and its gate are fine and the
   problem is the key name; if it does nothing, the gate is the problem and the chord was never the cause.
2. **Then the physical-keycode `NSEvent` monitor recorded in ADR-0062**, if (1) points at the naming — a local
   monitor matching keycode 10 (and 50), layout-proof by construction. It is the right *final* answer for the
   key above Tab and the wrong thing to build before knowing whether the keymap is reached at all.
3. **Give `ToggleCodeBlock` a second entry point** (the "Formatting" palette group, item 1 of "What matters
   next" in the report) — not only discoverability, but the only way to tell "the chord did not fire" from
   "the command refused".

The empty-key bindings are **kept**: they are correct wherever they can fire, inert on a layout where every
printable key has a Command character, and removing them would discard the only name that can reach a key whose
Command translation is empty. They are simply not sufficient on their own. ADR-0062's Verification section
anticipated exactly this (*"Not verified … whether the event actually reaches the keymap"*) and its
Consequences claim is now **falsified by observation**; the record stays frozen, as append-only requires.

---

## 4. Order of work

1. `filter_field.rs` (state + pure methods + the shared builder); make `SidebarFilterState` an alias; move the
   sidebar's method bodies onto it. `cargo check` after this step alone — it touches the most call sites.
2. Add `outline_filter: FilterField`; route `EntityInputHandler`, `on_key_down`, clipboard, select-all and
   caret/drag dispatch to whichever field is focused.
3. Filter the outline rows; recompute `active` in filtered space; render the field as the pane header; delete
   the header label.
4. Centre the active row on activate.
5. Request 4 guard + discoverability.
6. `NORMAL_TOPBAR_HEIGHT`.
7. Guards (new + amended), probe, four gates, ADR-0059, report, archive.

---

## 5. Things that WILL break (check these first when something fails)

- **The audit's sidebar-filter guard anchors on `render_sidebar_filter`'s body.** After the extraction those
  strings live in `render_filter_field`. Update the guard in the same change or the audit fails with a message
  naming the sidebar filter.
- **`EntityInputHandler`'s priority order is load-bearing.** A second filter field must be mutually exclusive
  with the first (`focused` flags), or a paste lands in both. The guard counts
  `self.sidebar_filter_accepts_platform_input()` occurrences (`>= 15`); adding call sites is safe, removing is not.
- **`scroll_to` on a list whose item count has not been spliced yet clamps against the old count.** The
  outline's row count is only correct after `sync_outline_list_rows` has run inside `render_outline_pane`, so
  the centring request must be consumed there, not at the click.
- **`active_outline_index` indexes the raw heading list.** Any filtered view needs the index mapped through
  the filter, or the highlight lands on the wrong heading.
- **`apply_markdown_code_block` currently has no Markdown check** — adding one changes behaviour for
  non-Markdown documents only, which is the intent; do not add the check to the *wrap* path (it already has one).
- **`NORMAL_TOPBAR_HEIGHT` is load-bearing** for the git popup top, the document context-menu anchor and the
  vault switcher popup top. `render_git_history_popup`'s `git_popup_right` is a hand-computed sum over the
  topbar cluster order; changing the height alone does not change it, but changing the *cluster* does.

---

## 6. Final state (closing log — gates, records, and what the gates caught)

**Four gates green** on the formatted tree:

| gate | result |
|---|---|
| `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=800 FAIL=0` (baseline 788; +12) |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0, 21 suites, **622** tests, 0 failed (baseline 605) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed |

**Guard probe:** `non-vacuous 85/85` (`cases.iteration-58.json`, 85 cases over 13 distinct guard labels).
The **first** run reported `59/60` — one `VACUOUS` case, and it was the "assertion weaker than the invariant"
trap in its purest form: the mutation *appended* `| PlaybackStatus::Paused` to the `Idle | Finished | Error`
arm, and the guard's substring assertion still matched the extended text. The fix was to make the mutation
*drop* the asserted arm (`Idle` → `Paused`). Two later cases were added for ADR-0060, then 14 for the third
pass's colour/pause/highlight invariants, then three for ADR-0061's bundle requirements, then six for the
chord. Cases **53 and 54** had pinned the accent text the third pass removed; they were *repurposed*, not
deleted — 53 now mutates the breadcrumb's element **order** (swapping the lock and speaker blocks so the
speaker is no longer further right), 54 the **gate** (`if self.read_aloud_targets_active_document() {` →
`if true {`).

**Records:** ADR-0059 (first five requests, supersedes the ADR-0056 topbar height 40 → 36), ADR-0060 (the two
later requests, supersedes nothing), **ADR-0061** (the third pass, supersedes two ADR-0060 rules: the
speakers' accent treatment, and the claim that `is_audible()` alone answers "is sound playing"), and
**ADR-0062** (the fourth pass, supersedes nothing — it creates the rule the chord never had). All four are
listed in `docs/adr/README.md`, and the `Iteration 58 decision record and report are bundled` guard now
requires all four files, all four index lines, and the `Supersedes:` marker in ADR-0061.

**What the gates caught that a passive review did not:**

1. **`editor_accepts_platform_input` was missing `&& !self.outline_filter.focused`.** The audit's
   *pre-existing* iteration-55 guard (`PY55P`) failed on the first run. `formatting_targets_editor` had the
   term; `editor_accepts_platform_input` did not, so the editor kept claiming platform input while the outline
   filter had the keyboard. A guard written two iterations earlier for a different field caught the omission.
2. **A new unit test asserted the wrong thing.** `a_stale_selection_clamps_instead_of_panicking` expected a
   backspace with a stale selection to "delete nothing". The implementation clamps the stale range to a caret
   at the end, where a backspace *does* remove the last character — it is a **forward** delete that is the
   no-op. The test now asserts the documented behaviour; the invariant it was written for (clamp, do not
   panic) is unchanged.
3. **A guard pinned pre-`cargo fmt` text.** `cargo fmt --all` wrapped the `copy_label` `if/else` (its
   single-line form is 51 chars, one over rustfmt's `single_line_if_else_max_width` of 50), so
   `PY58H` failed on the first post-fmt audit. The guard and its probe case were re-pinned to the canonical
   multi-line form. **Standing order: run `cargo fmt` before pinning text in a guard.** The same reflow also
   invalidated probe case 59 (`follow_read_aloud_position`), re-pinned to the canonical block.
4. **A probe case can be VACUOUS by *extending* the asserted text.** See the `59/60` note above. The harness
   cannot detect this class (a mutation that only *adds* text cannot falsify a substring pin), so it is
   written down in the probe skill's `SKILL.md`: the mutation has to **remove** the asserted text.
5. **A guard pinned a chain as if it were a call.** The match-highlight guard asserted
   `filter.match_range(text)`, but the source is chained across a line break
   (`filter\n        .match_range(text)`), so the assertion failed on a *correct* tree. Fixed to pin
   `.match_range(text)` — the call, not a formatting rustfmt is free to choose.
6. **An apostrophe ended a guard body early.** A guard message containing `the shell's mark` terminated the
   single-quoted `bash -c '…'` body, and `bash -n` caught it as a syntax error at the line. The messages were
   reworded. A guard body is *shell source*, not prose. **It fired a second time in the fourth pass, from a new
   direction:** a single quote inside the guard's *Python* (`'KeyBinding::new("%s", …)' % chord`) did the same
   thing. The general rule: inside a single-quoted guard body, **no** apostrophe is safe, in prose or in code.
7. **A prefix assertion fails on a correct tree — and the dangerous direction is the vacuous one.** The chord
   guard first asserted `assert_eq!(empty.key, "")`, which does not occur in the source; the real line is
   `assert_eq!(empty.key, "", "the binding is on the empty key or it is on nothing");`. It failed harmlessly.
   Had the prefix *matched*, it would have accepted a call asserting something else — the same mistake in the
   dangerous direction. Guard and probe case were re-pinned to the whole call with its whole message.
8. **The defect that survived four gates had no guard and no ADR.** The code-block chord was present, spelled
   correctly, and dead on a whole family of layouts, and nothing could have caught it because *nothing
   asserted it*: 799 guards covered the command's routine, its Markdown gate and the shared predicate, but not
   the binding that reaches it. A gate proves what it looks at and nothing else — so the pass added the missing
   assertion, not only the fix.

**One clippy finding, fixed:** `filter_bounds_for` cloned an `Option<Bounds<Pixels>>` that is `Copy`
(`clone_on_copy`). The only remaining clippy output is a `future-incompat` warning about the transitive
`block` / `proc-macro-error2` crates — informational, not a lint.

**The one failure.** Four gates green, probe 85/85 non-vacuous, and the iteration still ships one broken
request: the code-block chord does not fire on Russian – PC. It is worth stating plainly in the closing log
because the gates cannot see it. A gate proves what it looks at; the manual check is the only gate that looks
at the *reader's keyboard*, and it is the only one that failed. The report's status line is qualified for this
reason, the "Checks" table carries the failure as a row, and the ordered remaining work is in §3.8 above and
in "What matters next" item 7 of the report.

**Tree pristine** after every probe run: no `*.probebak`, `git status` shows only the intended iteration-58
paths.
