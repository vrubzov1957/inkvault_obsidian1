# InkVault — Iteration 64 report

**Date:** 2026-10-12
**Status:** SUCCESS

Baseline: the end of iteration 63 (`38c737a`, "Iteration 63: a locked tab and read-only mode are
different states (ADR-0077)"; tree clean). Items 1–8 were committed as `3c5b5c6` while the iteration was in
progress, so item 9 (the command chooser, ADR-0083) is the uncommitted working-tree change this report also
delivers. The working map for the iteration — every code location, the mechanism of each item and the status
board — is `docs/working/inkvault-iteration-64-worklog.md`.

Five ADRs record the decisions, and a sixth records the mid-iteration defect:

* `docs/adr/0078-iteration-64-the-git-surfaces-and-the-padlock-take-the-accent-and-the-wash-is-a-theme-role.md`
  — **supersedes** two rules, quoting each: ADR-0065 §5's "It is deliberately **not** a theme role …", and
  ADR-0077's "The hue is still one literal, shared by two carriers that now say two different things."
* `docs/adr/0079-iteration-64-second-a-rename-lane-measures-its-own-width.md` — **supersedes** one clause
  of ADR-0044 §1 ("… and wraps the text in `div().relative().left(px(-rename_scroll))` exactly as the tree
  does"). The shift mechanism and the shared `rename_scroll_offset` are unchanged; what the tree lane
  handed it is what changed.
* `docs/adr/0080-iteration-64-third-the-filter-field-paints-its-selection.md` — supersedes **nothing**.
* `docs/adr/0081-iteration-64-fourth-a-tab-carries-a-persisted-colour-label.md` — **supersedes** ADR-0077
  §1 ("**A tab's ground is the theme's own surface and nothing else.**"), quoting it. ADR-0077's actual
  subject — that the tab strip says nothing about read-only — is untouched and still guarded.
* `docs/adr/0082-iteration-64-fifth-the-code-copy-control-is-hit-at-a-size-it-is-not-drawn-at.md` —
  supersedes **nothing**.
* `docs/adr/0083-iteration-64-sixth-the-command-chooser-is-measured-in-the-unit-its-text-is-measured-in.md`
  — **supersedes** one clause of ADR-0055 §16, quoting it: the rule that a bounded dialog is made to fit by
  *compacting the fixed chrome*. The other half of that rule — "never let a content row be the child that
  gives way" — stands and is still guarded. Report item 8.

## Что сделано

The sections below are numbered by **shipped change**, and each heading names the reader item it answers —
the two numbers are not the same. Reader item 4 (the wheel) shipped no change and has its own section after
these seven; reader items 5 and 6 are one change and share section 4 here; and item 9 was reported
mid-iteration, after the first six were already built.

### 1. The Git surfaces take the theme accent — reader item 1

`LINK` is the *hyperlink* role — "this text is a link you can open". A changed file, an open history
toggle, a restore glyph and a "Commit now" button are none of those; they were borrowing the link blue
because it happened to look right, which is why the reader saw the same blue in every theme. They now use
`ACCENT`, the role the shell already uses for "this is the live/primary one of these" (the bottom bar's
active toggles, the editor focus control). Four call sites in `window.rs`: the changed-file glyph and the
open-toggle border in `render_git_navigation_controls`, the per-row restore glyph and the "Commit now"
button in `render_git_history_popup`, and the "Initialize Git" button in `render_git_sidebar_callout`. The
`preview` state keeps `WARNING` — "you are looking at the past" is a different statement, and folding it
into the accent would make one colour say two things.

### 2. A rename lane measures its own width — reader item 2

`rename_scroll_offset(caret_x, text_width, viewport_width)` was already correct; two of the three lanes
handed it an over-estimate. The editor's inline title captures the width its row painted; the file tree
and the flat file list passed `sidebar_width − fixed_width`, a hand-kept sum of the row's siblings. Because
the helper clamps its travel to `text_width − viewport_width`, an over-estimated viewport means **too
little** scroll, and the caret settled past the right edge — exactly what was reported.

`WorkspaceWindow` gains `rename_lane_bounds`, the same `Rc<RefCell<Option<Bounds<Pixels>>>>` seam
`inline_title_bounds` already uses; both list lanes now add an absolutely positioned `canvas` to the label
they were building and read the measured width through a new `rename_lane_width(captured, estimate)`.
The estimate stays as the **first-frame fallback** — the one frame of a rename that began before any paint
— which is what preserves ADR-0044 §1's own consequence ("an unmeasured row produces an offset of 0, not a
guess"): a lane captured as no wider than its own short text yields `max_scroll == 0`.

### 3. The filter fields paint their selection — reader item 3

Everything the reader asked for was already implemented — the UTF-16 selection state, the press /
double-click / triple-click gestures, the drag, the key handler and the clipboard routing that puts
`active_filter_target()` ahead of the editor — except that `render_filter_field` painted the query as three
**plain** children and never drew the selection. An invisible selection looks like no selection, so every
gesture read as dead and `Cmd+C`/`Cmd+V`/`Cmd+A` read as broken.

Both halves of the query are now `StyledText` carrying the selection as a `HighlightStyle` over
`EditorSelectionBackground` — the same role and the same treatment `render_search_input` already uses. A
small free helper, `selection_highlight_halves`, owns the geometry (a forward selection ends on the caret
and so lies wholly before it; a reversed one begins on the caret and so lies wholly after it) and asserts
the two equalities the split relies on rather than assuming them.

### 4. The padlock is the accent; the read-only wash is a theme role — reader items 5 and 6

`shell::locked_icon_color()` returned a fixed violet (`LOCKED_VIOLET`, `#8250DF`). It now resolves the
theme's `ACCENT`, which is the precedent the reader named ("внизу иконки активные чем подсвечиваются уже").

`READ_ONLY_TOPBAR_TINT` was a fixed `Rgba { a: 0.16, ..LOCKED_VIOLET }` and ADR-0065 said in as many words
that it was deliberately not a theme role. It is one now: `ThemeColorRole::ReadOnlyTopbarTint`, refinement
key `read_only.topbar_tint`, whose **built-in default is the old violet**
(`DEFAULT_READ_ONLY_TOPBAR_TINT`) so every theme that does not name it — bundled or user-written —
resolves to exactly the colour it has today. That is ADR-0009's compatibility rule for a new token, applied
rather than restated. The bundled Aurora themes name a blue (`#65B8FF29` Night, `#1769AA29` Day), which is
what the reader asked for; the InkVault Classic themes deliberately do **not** name it, because falling
back to the built-in default is what keeps "Portable Classic Dark resolves to the same runtime palette as
the hard fallback" true. `shell::topbar_surface` is unchanged in shape — it blends the role instead of the
literal, so the bar's three grounds still cannot drift apart. `LOCKED_VIOLET` is deleted.

### 5. A tab carries a persisted colour label — reader item 7

The file list already had the whole mechanism (a fixed swatch row, one `TreeLabelColor` enum, a persisted
map keyed by path). A tab needs the same *choice* but a different *home*: a tab is not a path, and its
colour has to travel with it through close, reopen and reorder and survive a restart — which is exactly
what `SessionTab.locked` already does. So:

* `NavigationTab` and `SessionTab` each gain `color: Option<TreeLabelColor>` (`#[serde(default)]`, so a
  session written before tab colours existed loads in place with every tab uncoloured);
  `VaultModel::tab_color` / `set_tab_color` read and write it, `restore_tabs` and
  `sync_session_navigation` carry it both ways, and the legacy `open_tabs` path restores `None`.
* The tab's context menu gains the same Label row the file menu has — a caption, a cross that clears, and
  the seven shared swatches — and the menu's estimated height grows by it.
* `tab_ground(active, color)` returns the theme's own tab surface **unchanged** when the tab has no label,
  and composites the label over it at 20 % (inactive) / 30 % (active) otherwise. One `Rgba::blend` per tab
  per frame over a handful of tabs: nothing cached, nothing measured, nothing on the editor's row-shaping
  path — the performance the reader flagged as critical is the editor's, and it does not see this.

### 6. The code-copy control is hit at a size it is not drawn at — reader item 8 (the bonus)

The control's own box was its hitbox, so the target was exactly the word `COPY`. It is now two elements: a
**visual** label with no id and no handler, and an **invisible cover** laid over it and 4 px past it top
and bottom, 6 px right, 3 px left, carrying the id, the cursor and the click. The hover feedback stays on
the label through a `group`, so the highlight is still exactly the size of the control. The left inset is
deliberately smaller than the row's `gap_1` (4 px) so the cover can never swallow the language chip beside
it. Nothing about the drawn size, the layout or the payload path changed.

### 7. The command chooser is measured in the unit its text is measured in — reader item 9 (reported mid-iteration)

The report, with `select.png` of the open chooser: the bottom is cut off when picking a Markdown cleanup
level, and "предыдущие исполнители пытались это починить и не смогли так как не понимали сути почему это
происходит — твоя задача понять суть и починить". The reader then supplied the clue that closes it: the
items "пролистываются как во внутреннем списке", and "если бы Apply слово не перенеслось бы на новую строку —
вероятно было бы нормально по размерам".

**The measurement.** From the PNG (1138x522 at 2x), not from the comments: the dialog is 558.5 x 250
logical; the Cancel button is 68.5 px wide (its own border runs are at x=952 and x=1088); the description's
box is therefore `526 − 12 − 68.5 = 445` px; the description's first line is 429 px for 85 characters, so its
92 characters need **465 px**. It wraps, and the word that wraps is the last one — `Apply.`. Card 1 is 62 px
tall, card 2 shows 43 of its 62. The window is 1224x702 (read from `main_window_state`), so the dialog's cap
is 678 px and the content needs about 270 — **the dialog is nowhere near its cap.**

**The essence.** Two unit systems meet in this dialog:

* the **chrome** is `rems(..)` and rem-derived steps (`p_4`, `gap_3`, `py_2`, `px_3`), and the window's rem
  size is `set_rem_size(px(BASE_REM_SIZE * ui_zoom))` — so it scales with **`ui_zoom`**;
* the **text** is `ui_text_px(settings, base)` = `base * clamp(ui_font_size / 13.0, 0.75, 1.7) * ui_zoom` —
  so it scales with **`ui_zoom` × `ui_font_size / 13`**.

The reader's `settings.json` says `ui_font_size: 15.0`, `ui_zoom: 1.0`. The text is **1.1538x** the size the
constants were tuned for; the box is 1.0x. At `ui_font_size = 13` the same arithmetic gives 403 px of text in
a 454 px box — a comfortable fit. **That is why three previous rounds of "fixing" this surface all
converged and all failed: every one of them measured a window and a padding, and the thing that had changed
was a font size.** The headroom one of them recorded ("14.5 px") is smaller than a single 15.4 % growth step.

The two symptoms follow from that one cause. The **wrap** is the description's box being 445 px against a
text that needs 465. The **cut card** is subtler: the dialog's height comes from an *intrinsic* measurement
of its children, in which the description is one line; in the final layout it is two, so the header is one
line taller than the height the dialog was sized for — and a flex column takes that from the only child
allowed to shrink, the command viewport. One description line at this scale is `10 * 1.1538 * 1.42 = 16.4`
px, which is exactly the shortfall. **The dialog is currently exactly as tall as the one-line prediction.**

**The fix (ADR-0083).** The expression that scales interface text is extracted as `ui_text_scale`, and a new
length helper uses the same factor:

```rust
fn ui_px(settings: &AppSettings, base: f32) -> Pixels {
    px(base * ui_text_scale(settings.ui_font_size) * settings.ui_zoom)
}
```

Every length in `render_plugin_command_picker` moves to it — the dialog's `max_w` and padding, the viewport's
`max_h`/`min_h`, the cards' `px`/`py`/`gap`, the header's gaps, the Cancel button's padding, the target row's
gap and the overlay's margin. The dialog is then one object measured in one unit. A **zero** length stays in
`rems` (`rems(0.0 / 16.0)`, for the overlay's insets and two `min_w` guards): zero is zero in every unit, and
the guard says so explicitly rather than by omission. `max_h(relative(1.0))` stays — the cap is the window,
and a window is not a text.

At the reader's settings the dialog is now 646 px wide, the description's box is 533 px and its text needs
465 — one line, so the header's laid-out height equals the height the dialog was sized for and nothing is
taken from the list. At `ui_font_size = 13` every length is byte-identical to before, so the change is
invisible at the default.



## Reader item 4 — the mouse-wheel "smoothing": investigated, no change

The reader asked to remove "our artificial smoothing of the editor's mouse-wheel scroll, the way we removed
it for the scrollbar drag", and then, after being asked where exactly they saw it, said:

> "в редакторе. но возможно показалось или просто рендер не оптимальный и fps ниже чем в C++ написанной
> Sublime Text … если нет явных блокировщиков и тормозов то не уделяем много внимания этому, занимайся
> иными аспектами, с примечанием в отчёте что было найдено а что пользователь сказал и возможно
> субъективное ощущение, требующее тонких точечных замеров и исследований в будущем"

**What was found (and what was not).** There is no app-level smoothing on the editor's wheel to remove:

* the editor body is a GPUI `List`, and the wheel is handled by **GPUI itself** (`elements/list.rs:1081`,
  registered in `List::paint`); it is a direct move — `scroll_top − delta.y` — with no tween;
* the app's own `on_scroll_wheel` on `editor-scroll-surface` (`window.rs` ~35058) records telemetry and
  ends Read-Aloud follow; it does not scroll and does not animate;
* every app-owned tween (`request_editor_scroll_tween`, `animate_editor_scroll_to_progress`) is reachable
  only from an **app-driven** scroll — a find hit, a link jump, a caret reveal, a page turn, a minimap
  click — and the wheel already cancels an in-flight one
  (`disable_read_aloud_follow_for_manual_scroll` → `cancel_editor_scroll_tween`);
* the only app-owned wheel at all is the one over the minimap strip
  (`scroll_editor_from_minimap_wheel`), and it too is a direct `scroll_by` — with a ×4 acceleration, which
  is the opposite of smoothing.

**Conclusion:** the sensation is most plausibly a throughput difference against a native C++ application,
not an animation this app adds. The reader has asked not to chase it, so **no code changed for item 4**.

**What a future iteration would need to settle it:** a frame-time trace of a wheel burst (the app already
has `render_telemetry` stages and counters, and `EditorScrollDistancePx`), to separate three candidates
that cannot be told apart by reading source: (a) GPUI's per-frame delta coalescing
(`accumulated_scroll_delta` in `elements/list.rs`), (b) per-frame row shaping cost in `EditorSurface`, and
(c) macOS's own scroll momentum. Until such a trace exists, any change here would be a guess — and
iteration 63's history is a warning about guessing on the scroll path.

## Изменённые/новые файлы

| Path | What and why |
|---|---|
| `crates/app/src/ui/window.rs` | Git surfaces → `ACCENT`; `rename_lane_bounds` + `rename_lane_width` + two lane captures; `selection_highlight_halves` + the filter field's styled halves; `tab_ground`, `tab_label_color_name`, `set_tab_color`, the tab menu's Label row, `render_tabbar`'s ground; the two-element copy control; **`ui_text_scale` + `ui_px` and the whole command chooser moved onto them**; eight new unit tests |
| `crates/app/src/ui/shell.rs` | `LOCKED_VIOLET` deleted; `READ_ONLY_TOPBAR_TINT` is a `ThemeColorToken`; `locked_icon_color()` → the accent; `topbar_surface` blends the role |
| `crates/app/src/theme/mod.rs` | `ThemeColorRole::ReadOnlyTopbarTint` + its arm in `ThemeColors::color` + the role list in the test |
| `crates/app/src/theme/model.rs` | `read_only_topbar_tint` field, `DEFAULT_READ_ONLY_TOPBAR_TINT`, both built-in palettes, the JSON key and the `apply!` |
| `crates/app/src/models/vault_model.rs` | `NavigationTab::color`; `tab_color` / `set_tab_color` + the testable `tab_color_in` / `set_tab_color_in`; `restore_tabs` and `sync_session_navigation` carry it; a new unit test |
| `crates/core/src/session.rs` | `SessionTab::color` (`#[serde(default)]`) and a round-trip + legacy-load test |
| `crates/app/assets/themes/inkvault-aurora.json` | `read_only.topbar_tint` for both appearances |
| `docs/adr/0078…0083-*.md`, `docs/adr/README.md` | Six decision records and their index entries |
| `docs/working/inkvault-iteration-64-worklog.md` | The working map (new) |
| `scripts/source-audit.sh` | Six new guards, the bundling guard, the two re-pinned ADR-0077 assertions (and that guard's rename), a widened window on the code-copy guard, and the four command-chooser guards re-pinned onto the scaled lengths — two of them re-scoped from a character window to the construct itself |

No dependency was added, removed or upgraded; `Cargo.lock` is untouched.

## Важные архитектурные решения

1. **A role that does not mean what it says is a bug, not a style choice.** `LINK` on a Git control and a
   fixed violet on a padlock were both roles borrowed for a statement they do not make. The accent is the
   shell's own word for "this is the live one of these", and both now use it.
2. **A signal the reader wants to belong to the theme becomes a theme role — with the old value as the
   default.** ADR-0065 was right while there was one theme family; the reader now wants the read-only cast
   to be the theme's. Making it a role *and* defaulting it to the exact literal it replaces is what makes
   the change invisible to every existing theme.
3. **A measurement beats a prediction, and the prediction stays as the first-frame fallback.** The rename
   lane's estimate was plausible term by term and wrong in sum; the fix is to measure the lane, not to
   correct the sum. Keeping the estimate means the one frame that has no measurement still shows the start
   of the name.
4. **A field with an invisible selection is a field with no selection.** The filter fields' state and
   routing were complete; the defect was one missing paint. The fix is a paint, and the geometry behind it
   is a named, tested helper rather than two inline range computations.
5. **A tab's colour belongs to the tab, not to a path.** The label is persisted on the tab (the `locked`
   precedent) rather than in the vault decorations (the file-label precedent), because a tab has no path
   until the reader navigates in it and its colour must survive close/reopen/reorder.
6. **A bigger hit target is a hit target, not a bigger control.** The copy control gains an invisible
   cover and keeps its drawn size, its hover footprint and its layout.
7. **A box that has to hold a line of text is measured in the text's unit.** The chooser was one object
   measured in two units: `rems` chrome that follows `ui_zoom`, and `ui_text_px` text that follows
   `ui_zoom × ui_font_size / 13`. Three previous rounds tuned the constants of a hand-computed height budget
   and each one moved a knife edge instead of removing it, because the missing factor was never in the
   arithmetic. The rule this iteration adds is not "make the dialog bigger" but "make the dialog and its
   text share a unit" — which is why the fix is a helper and a sweep, not a new number.

## Checks

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | **passed** — 0 errors (8m28s cold) |
| `cargo fmt --all --check` | **passed** — EXIT=0, no diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — EXIT=0, no warnings |
| `cargo test --workspace --locked` | **passed** — EXIT=0, 21 suites, **643 passed / 0 failed** |
| `bash ./scripts/source-audit.sh` | **passed** — `PASS=832 FAIL=0` (EXIT=0) |
| `python3 guard_probe.py scripts/source-audit.sh cases.iteration-64.json --root .` | **passed** — `non-vacuous 47/47` (EXIT=0) |
| `python3 guard_probe.py scripts/source-audit.sh cases.iteration-63.json --root .` | **passed** — `non-vacuous 66/66` (EXIT=0); the file was re-filed for the renamed guard |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |

The four gates are green. `cargo deny` is reported as `not-run`, never as passing, because the binary is
absent — that is the standing rule for this repo.

**Re-pinned guards.** Four guards written for earlier iterations asserted a colour or a window that this
iteration legitimately changed, so each was re-pinned to the new truth rather than deleted or weakened:

| Guard | Was | Now |
|---|---|---|
| `Git init callout uses accent outline instead of accent fill` | asserted the init button's fill/outline pair around `LINK` | re-pinned to `ACCENT` (and renamed from the old "blue outline / blue fill" label) |
| `Git history icon reflects clean changed and preview states` | `grep -q "LINK"` for the changed-state glyph | `grep -q "ACCENT"` |
| `Iteration 60 read-only mode tints the top bar` (`PY60E`) | asserted the fixed `LOCKED_VIOLET` literal | asserts the `ReadOnlyTopbarTint` role and the blend that consumes it |
| `code-block spacing no longer depends on hidden fence state` | a 22 000-character scan window | widened to 28 000 — the file grew by the new code-copy markup, and the guard is a windowed grep, so the window has to grow with the file or the guard silently stops reaching its subject |
| `code-copy payload allocation is deferred until click` | a 70-character window | widened to 110 for the same reason |
| `Iteration 22 small plugin command pickers fit complete cards without scrolling` | a 1600-character window after the scroll id, and `.max_h(rems(400.0 / 16.0))` | the window no longer reached its own subject once the viewport chain grew a comment, so it now slices the chain from the scroll id to the first card; the bound is re-pinned to `.max_h(ui_px(&self.app.settings, 400.0))` |
| `Iteration 49 the plugin command chooser keeps its last card fully visible` | the same 1600-character window; `.min_h(rems(0.0 / 16.0))` and the rem bound | same re-scope; both lengths re-pinned to their `ui_px` forms |
| `Iteration 55 the plugin command chooser is bounded by the window …` | `.p(px(12.0))` on the overlay | `.p(ui_px(&self.app.settings, 12.0))` |
| `Iteration 55 a command card is never the child that gives way` | a card's `.py_2()`, the viewport's `.min_h(rems(0.0 / 16.0))`, the dialog's `.p_4()`/`.gap_3()` | each re-pinned to its `ui_px` form; the rule the guard exists for — that a content row is never the child that gives way — is unchanged |

Widening a *window* is not weakening an *assertion*: the asserted construct and its context are still
pinned; only the distance the scan looks back is re-sized to a file that got longer.

## Точные команды build / run / manual verify

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo build --release -p inkvault-app          # build the app
cargo run  -p inkvault-app                     # run it against a vault

# The four gates
bash ./scripts/source-audit.sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo test --workspace --locked

# Guard probes (writes to the tree; run alone)
python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
  scripts/source-audit.sh \
  ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-64.json --root .
```

Manual verification of the six shipped items:

1. **Git accent** — open a note in a repo, change it: the Git glyph is the theme's accent. Open the history
   popup: the restore glyph and "Commit now" are the accent. Switch to Aurora: they change with the theme.
2. **Rename lane** — rename a file in the tree and in the flat list with a name longer than the sidebar;
   the caret stays inside the lane and the tail of the name is visible. Same for the editor's inline title.
3. **Filter selection** — focus the sidebar name filter, drag across the text (a visible highlight), double
   click a word (the word is highlighted), `Cmd+A`/`Cmd+C`/`Cmd+X`/`Cmd+V` act on the field and never on the
   note behind it. Same for the outline heading filter.
4. **Padlock + read-only wash** — lock a tab: the padlock is the accent. Toggle read-only (double-click the
   breadcrumb): the top bar takes the theme's cast — violet on InkVault, blue on Aurora.
5. **Tab colour** — right-click a tab, pick a swatch: the tab's ground takes a gentle tint of it, the
   notice names the colour. Restart the app: the colour is still there. Clear it with the cross.
6. **Copy hit area** — hover and click a little outside the word `COPY` (a few pixels above, below and to
   the right): the click lands, and the hover highlight is still only as big as the word.
7. **Command chooser** — with `ui_font_size` at 15 (Settings → Appearance → Interface font), run the
   Markdown cleanup plugin on a note with two commands: the dialog shows both cards whole, with no inner
   scrollbar and no cut card. Then set the interface font back to 13 and confirm the dialog looks exactly as
   it did before this iteration; then try 20 and confirm both cards are still whole.

## Известные ограничения

* **Item 4 (the wheel) is not fixed, by the reader's own instruction.** See the section above: there is no
  app-level smoothing to remove, and the remaining candidates need a frame-time trace to separate.
* The rename lane's width is captured **one frame stale** — the same seam `inline_title_bounds` uses. The
  width of a lane does not change while a name is being typed, so the staleness is invisible; the first
  frame of a rename falls back to the estimate.
* The tab's colour is a *tint*, not a painted block, by the reader's request. On a very light label (Gray)
  over a light theme the tint is subtle by construction.
* The IME marked range is still not painted in the filter fields, deliberately: no single-line field in
  this shell paints one (the find bar's fields hold none, the search field only reports one), so adding it
  here would be a second, inconsistent notion of what a composition looks like.
* A user theme that names `read_only.topbar_tint` and is loaded by a build older than this iteration
  reports it as an unknown token and ignores it — the pre-existing forward-compatibility path, unchanged.
* `cargo deny` is not installed, so the dependency policy check is **not-run** rather than passing.
* **The command chooser's unit mismatch is fixed for the chooser, not for the shell.** `window.rs` still
  contains ~65 `.px_3()`, ~24 `.py_2()`, 12 `.gap_3()`, one `.p_4()` and one `rems(560.0 / 16.0)` outside
  `render_plugin_command_picker`, and every one of them is a length that does not carry
  `ui_font_size / 13`. None is *known* to be broken — the defect needs a wrap whose extra line is then paid
  for by a shrinkable sibling — but the reasoning that found this one applies to all of them. Any future
  report of a cut or overlapping dialog should start by asking what font size the reporter uses.
* **The dialog's height is still computed from an intrinsic measurement.** The fix removes the wrap at the
  dialog's own width; it does not make a wrapped header free. A window narrow enough to force the
  description to wrap would still pay for that line out of the command list. Making that impossible needs a
  second layout pass or a scrollable dialog body — a different decision, not this one.

## Что важно следующей итерации

1. **The wheel trace.** If the reader still feels the editor scroll is "viscous", the next step is a
   measurement, not a change: a frame-time trace of a wheel burst through `render_telemetry`, to decide
   between GPUI's delta coalescing, row-shaping cost, and macOS momentum. Do not touch the scroll path
   without one — iteration 63 needed four corrections on that path.
2. **The tab colour's sibling.** A tab colour is chosen from the same swatches a file label is, but the two
   are stored in different places (session vs. vault decorations). If a future request wants a file's
   colour and a tab's colour to follow each other, that is a new decision, not a refactor.
3. **`render_git_changes_sidebar` was not touched.** Only the surfaces the report named were changed. If
   the Git *changes* list still reads blue anywhere, it is a separate report.
4. The re-pinned ADR-0077 guard's name changed ("violet padlock" → "accent padlock"). The iteration-63 case
   file was re-filed for it; any other document that names the old guard label is stale.
5. **The other dialogs' lengths.** `ui_px` now exists and the chooser uses it, but every other surface still
   mixes `rems`/`px` chrome with `ui_text_px` text. Converting them is mechanical, but it is not free: it
   makes each dialog taller at large font sizes, so it wants a decision (ADR) and a check at
   `ui_font_size = 22`, not a sweep. If the reader reports another cut dialog, that is where to look first —
   and the measurement to take first is the reporter's `ui_font_size`, which lives in
   `settings.json` and is not visible in a screenshot.
