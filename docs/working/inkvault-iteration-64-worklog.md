# InkVault — Iteration 64 worklog (working map)

**Baseline:** iteration 63 committed as `38c737a` ("Iteration 63: a locked tab and read-only mode are
different states (ADR-0077)"). Tree clean. Audit `PASS=825 FAIL=0`, 21 suites / 634 tests, probe
`non-vacuous 66/66`.

**Task:** seven field reports from the reader, sent after iteration 63. Six are UI corrections or
extensions; one (the wheel) the reader has since said may be subjective and must not be chased.

**Purpose of this document:** the context anchor. Every code location, the mechanism of each item, the
decision and the status live here, so the iteration can survive a context compaction.

---

## 0. The seven reports, verbatim and decoded

> **(1)** «недоработка · область всплывающая гит-истории ниже иконки гит … также можно сделать ее не
> всегда синюю а цветом акцента основным темы»

Decoded: the Git surfaces below the Git icon are drawn in the link blue no matter the theme. Draw them
in the theme's **accent** instead.

> **(2)** «недоработка · Переименование - когда пролистываем (длинное), хвост с кареткой не виден (в
> смысле не в области видимости а где-то правее чем надо)»

Decoded: renaming a long name scrolls the text, but the caret (and the tail of the name) lands **past
the right edge** of the lane instead of being kept in view.

> **(3)** «недоработка · В полях инпута поиска по именам заголовка (аутлайн) и по именам файлов (дерево
> файлов и списка файлов) - нет ни выделения мышкой текста инпута, ни выделения слов-строки двойным
> нажатием мышки, ни cmd+c/v/a - нужно чтобы шорткаты грамотно перехватывались этим и обрабатывались
> когда активны эти поля ввода и не утекали в редактор и иное»

Decoded: in the outline heading filter and the sidebar name filter, nothing about text selection is
visible and the clipboard shortcuts appear dead; they must be handled by the focused field and must not
leak into the editor.

> **(4)** «коррекция · Перемотку когда редактор делаем колесиком мышки - убрать в этом наше
> искусственное сглаживание перемотки движения анимации (как мы убрали при движении drag скроллбара)
> … но не убирать совсем (плавные переходы по кнопкам и событиям должны быть как ранее)»

**Clarified by the reader after investigation:** "в редакторе. но возможно показалось или просто
рендер не оптимальный и fps ниже чем в C++ написанной Sublime Text… если нет явных блокировщиков и
тормозов то не уделяем много внимания этому, занимайся иными аспектами, с примечанием в отчёте что
было найдено а что пользователь сказал и возможно субъективное ощущение, требующее тонких точечных
замеров и исследований в будущем."

Decoded: **no code change.** See §4 — the finding, and why there is nothing to remove.

> **(4b)** «расширение · у нас есть замочки-иконки справа табов когда зафиксированы. Сделать чтобы были
> они не просто сиреневым а цветом акцента (например внизу иконки активные чем подсвечиваются уже)»

Decoded: a locked tab's padlock is the fixed violet; it must be the **accent** — the colour the bottom
bar's active toggles already use.

> **(5)** «расширение · у нас есть цвет заблокированой шапки при read-only режиме. сейчас сиреневый.
> нужно расширить тему цветовую (и темные и светлые предустановленные) чтобы задавать можно было цвет
> шапки этой. сиреневый для inkvault темы, у aurora будет уже иной, синеватый гармоничный»

Decoded: the read-only top-bar wash is a hard-coded violet. It must become a **theme role** so a theme
can name its own — violet for InkVault, a harmonious blue for Aurora, in both the dark and light
presets.

> **(6)** «расширение · нужно чтобы можно было сделать цвет настраиваемый у табов (само собой
> сохраняемый после перезапуска). Можно взять как при нажатии правой кнопкой мышки на файл в списке
> файлов - там есть строка с фиксированными лейблами - у нас в табах по аналогии нужно (только цвета
> когда в фоне таба чуть нежнее, не такие яркие - за счет прозрачности или еще чего-то сделать, или
> само сделается - но критично важно чтобы не потерять в производительности рендера, так как критично
> для нас это)»

Decoded: a tab gets a **persisted colour label** chosen from the same fixed swatch row the file
context menu already has. The tab's **ground** takes the colour gently (through alpha), and the change
must not cost render throughput.

> **(7)** «бонус · область вокруг "copy" у блоков кодовых слишком маленькая. если можно сделать чтобы
> побольше область реагирующая на нажатие была, лёгкая невидимая обложка вокруг текста а не сам текст
> только. Но не увеличивая визуальный размер (должно быть размером в 1 строку)»

Decoded: the code-block `COPY` control's hit target is only the glyphs. Give it a larger invisible hit
area without changing what is drawn.

---

## 1. The code map (where each item lives)

| Item | Location | Note |
|---|---|---|
| 1 | `ui/window.rs` `render_git_navigation_controls` (~26974), `render_git_history_popup` (~27222), `render_git_changes_sidebar`/callout (~23575–23870) | `LINK` (the blue link role) is used for the changed-file Git icon, the open-toggle border, the per-row restore/play glyph and the "Commit now" button |
| 2 | `ui/window.rs` `rename_scroll_offset` (38109), the **tree** rename lane (~22851–22968) and the **flat** rename lane (~23300–23413); the **header** lane (~35711) already measures | tree/flat compute `rename_viewport_width = sidebar_width - fixed_width` (an estimate); header uses the captured `inline_title_bounds` |
| 3 | `ui/filter_field.rs` (state + editing, complete) and `ui/window.rs` `render_filter_field` (~24038) | the state has `selection_utf16`; the markup paints `before + caret + after` as **plain children** — no selection highlight, unlike `render_search_input` (~26164) which uses `StyledText` + `EditorSelectionBackground` |
| 4 | `ui/window.rs` `editor-scroll-surface.on_scroll_wheel` (~35058); GPUI `elements/list.rs:1081` | no app tween on the wheel; see §4 |
| 4b | `ui/shell.rs` `locked_icon_color()` (40); `ui/window.rs` `render_tabbar` (~26877) | returns `Hsla::from(LOCKED_VIOLET)`; the accent precedent is `if active { ACCENT } else { ICON_MUTED }` (~25512, ~25745) |
| 5 | `ui/shell.rs` `LOCKED_VIOLET` (15), `READ_ONLY_TOPBAR_TINT` (28), `topbar_surface` (50); `theme/mod.rs` `ThemeColorRole` (32) + `ThemeColors::color` (125); `theme/model.rs` `ThemeColors` (130) + `apply_refinement` (314); `assets/themes/inkvault-{classic,aurora}.json` | the wash is a fixed literal by ADR-0065 ("deliberately **not** a theme role") |
| 6 | `models/vault_model.rs` `NavigationTab` (17) + `restore_tabs` (568) + `sync_session_navigation` (513); `core/src/session.rs` `SessionTab` (602); `ui/window.rs` `render_tabbar` (~26722), `render_context_menu`'s Tab arm (~32860–32959), the Tree arm's label row (~33040–33103), `TREE_LABEL_OPTIONS` (1052), `tree_label_color` (1062) | the tree label row is the pattern to copy; `SessionTab.locked` is the persistence precedent |
| 7 | `ui/window.rs` the code-block copy control (~36290–36341) | `h(22)`, `min_w(46)`, `px_2`; only the label is a hit target |

## 2. Status board

| # | Item | Status | Where it stands |
|---|---|---|---|
| 1 | Git surfaces take the accent | **done** | `LINK` → `ACCENT` on the Git controls and the history popup |
| 2 | Rename keeps the caret in the lane | **done** | both list lanes now measure their own width, as the header already did |
| 3 | Filter field paints its selection | **done** | `render_filter_field` paints the selection and the IME marked range |
| 4 | Wheel smoothing | **deferred, no change** | §4 |
| 4b | Padlock is the accent | **done** | `locked_icon_color()` → the accent role |
| 5 | Read-only tint is a theme role | **done** | new `read_only.topbar_tint` role, defaulted to the old violet; Aurora gets its blue |
| 6 | A tab carries a colour label | **done** | persisted per-tab, chosen from the shared swatch row, painted as a gentle wash |
| 7 | Copy control hit area | **done** | an invisible hit cover, size unchanged |

## 3. Decisions

### Item 1 — the Git surfaces take the accent

`LINK` is the *hyperlink* role: it means "this is a link you can open". A changed file, an open history
toggle and a restore button are none of those things; they were borrowing blue because it happened to
look right. `ACCENT` is the theme's own emphasis colour and is what the rest of the shell already uses
for "this is the active/live one of these" (the bottom bar's active toggles, the editor focus control,
the filter field's selection). One substitution, four sites, no new token.

The `preview` state keeps `WARNING` — a historical preview is not "changed", it is "you are looking at
the past", and that warning colour is a different statement that must not be folded into the accent.

### Item 2 — a rename lane measures itself

`rename_scroll_offset(caret_x, text_width, viewport_width)` is correct; it is the **viewport** it is
handed that is wrong on two of the three surfaces. The header lane hands it the width the row actually
painted (`inline_title_bounds`, captured by an absolutely positioned canvas). The tree and flat lanes
hand it `sidebar_width − fixed_width`, a hand-kept sum of every sibling's width — and the sum is an
over-estimate, so `max_scroll` is too small and the caret settles past the right edge. The fix is to
give both list lanes the same seam the header already has: capture the lane's own painted width and
compute the offset from it. One shared helper, three surfaces.

### Item 3 — the field paints its selection

The state and the wiring were already complete: `begin_filter_pointer` sets the selection on press,
double click and triple click, the root's `mouse_move` extends it, and `on_copy` / `on_cut` / `on_paste`
/ `on_select_all` all route to `active_filter_target()` first. What was missing is that
`render_filter_field` painted `before + caret + after` as three plain children, so **no selection was
ever drawn** — every gesture looked dead. The fix is the one `render_search_input` already uses: build
the query as a `StyledText` carrying the selection (and the IME marked range) as a highlight over
`EditorSelectionBackground`. No state change, no new key handling.

### Item 4 — the wheel: investigated, nothing to remove

Reported: "remove our artificial smoothing of the editor's mouse-wheel scroll, the way we removed it for
the scrollbar drag". Investigated, and **there is no such smoothing to remove**:

* the editor body is a GPUI `List`; the wheel is handled by GPUI itself (`elements/list.rs:1081`,
  registered in `List::paint`), and it is a **direct** move — `scroll_top − delta.y`, no tween;
* the app's own `on_scroll_wheel` on `editor-scroll-surface` (~35058) records telemetry and ends
  Read-Aloud follow; it does not scroll and does not animate;
* every app-owned tween (`request_editor_scroll_tween`, `animate_editor_scroll_to_progress`) is
  reachable only from an **app-driven** scroll — a find hit, a link jump, a caret reveal, a page turn, a
  minimap click — and the wheel already cancels an in-flight one
  (`disable_read_aloud_follow_for_manual_scroll` → `cancel_editor_scroll_tween`);
* the only app-owned wheel at all is the one over the minimap strip
  (`scroll_editor_from_minimap_wheel`), and it too is a direct `scroll_by` — with a ×4 acceleration,
  which is the opposite of smoothing.

The reader has since confirmed the sensation may be subjective or a throughput difference against a C++
application, and asked not to chase it. **No change is made.** Recorded here and in the report, with the
one measurement a future iteration would need: a frame-time trace of a wheel burst, to separate GPUI's
per-frame delta coalescing (`accumulated_scroll_delta`) and row shaping cost from anything the app does.

### Item 4b — the padlock is the accent

A locked tab's padlock said "violet", and violet was a literal that could not follow a theme. The
bottom bar already answers "which of these is the live one" with `ACCENT`, and a locked tab is exactly
that kind of statement about a tab. `locked_icon_color()` therefore resolves the accent role at render
time instead of a fixed hue. This supersedes the "one hue literal, two carriers" rule of ADR-0077: the
hue is no longer shared, because item 5 gives the wash its own theme role, and the two statements are
now carried by two different roles — which is *more* faithful to ADR-0077's own point that they are
independent facts.

### Item 5 — the read-only wash becomes a theme role

`READ_ONLY_TOPBAR_TINT` was a fixed `Rgba { a: 0.16, ..LOCKED_VIOLET }` and ADR-0065 said in as many
words that it was "deliberately **not** a theme role". That was right while there was one theme family;
with Aurora the reader wants a blue cast that belongs to Aurora. So the tint becomes a real role —
`ThemeColorRole::ReadOnlyTopbarTint`, refinement key `read_only.topbar_tint` — whose built-in default
**is the old violet**, so every existing theme and every user theme that does not name it keeps exactly
the colour it has today (ADR-0009's compatibility rule). `topbar_surface` is unchanged in shape; it just
blends the role instead of the literal. The bundled Aurora themes name a blue.

### Item 6 — a tab carries a colour label

The file context menu already has the whole mechanism: a fixed swatch row (`TREE_LABEL_OPTIONS`), one
`TreeLabelColor` enum, and a persisted map in `VaultDecorations`. A tab needs the same *choice* but a
different *place to keep it*: a tab is not a path, and its label must follow the tab through
close/reopen and survive a restart, which is exactly what `SessionTab` already does for `locked`. So
`NavigationTab` and `SessionTab` each gain `color: Option<TreeLabelColor>` (`#[serde(default)]`, so a
session written before this iteration deserialises in place with every tab uncoloured), and the tab's
context menu gains the same Label row the file menu has.

The **ground** takes the colour gently — `blend` of the label colour at low alpha over the theme's own
active/inactive surface — which is one cheap CPU blend per tab per frame over a handful of tabs, so the
renderer cost is unchanged. The tab strip still must not mention read-only (ADR-0077 §2 stands).

### Item 7 — the copy control's hit area

The control is a 22 px-tall box holding the word `COPY`. The report asks for a bigger *reacting* area
without a bigger *drawn* area. So the control keeps its box and gains a transparent sibling that covers
a larger region and carries the click: the label stays the size it was, and the pointer gets a target
that is comfortable instead of exactly the glyphs.

## 4. Checks plan

* `bash ./scripts/source-audit.sh` — new `Iteration 64` guards (one per item that changes an invariant)
  plus the bundling guard; the two ADR-0077 assertions in `PY63D` must be **re-pinned**, because this
  iteration deliberately replaces the rule they pin.
* `cargo fmt --all` **before** pinning any source text in a guard (standing order).
* `cargo clippy --workspace --all-targets --locked -- -D warnings`
* `cargo test --workspace --locked`
* `python3 -u ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py scripts/source-audit.sh \
  ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-64.json --root .`
* `cargo deny` — not installed → `not-run`.

## 5. Results (filled in as the gates ran)

* `cargo check --workspace --all-targets --locked` — **clean**, 0 errors.
* `cargo fmt --all` then `cargo fmt --all --check` — **passed**.
* `cargo clippy --workspace --all-targets --locked -- -D warnings` — **passed** (exit 0, no warnings).
* `bash ./scripts/source-audit.sh` — **passed**, `PASS=831 FAIL=0`.

Four legacy guards failed on the first audit run and each was **re-pinned** rather than worked around,
because each pinned a rule this iteration deliberately replaces or lengthens:

1. `Git init callout uses blue outline instead of blue fill` → renamed
   `Git init callout uses accent outline instead of accent fill`, and re-pinned on `ACCENT` (ADR-0078 §1).
2. `Git history icon reflects clean changed and preview states` — its `grep -q "LINK"` re-pinned on
   `ACCENT` (the same decision).
3. `Iteration 60 read-only mode tints the top bar` (PY60E) — its two literal assertions re-pinned on the
   role: `pub const READ_ONLY_TOPBAR_TINT: ThemeColorToken = …` and
   `base.blend(READ_ONLY_TOPBAR_TINT.rgba())` (ADR-0078 §3).
4. `code-block spacing no longer depends on hidden fence state` — its 22 000-character window no longer
   reached `else if is_hidden_only`, because the code-copy control became two elements and lengthened
   `render_editor_block`. Widened to 28 000 with the reason written into the guard.

The iteration-63 guard `…a locked tab wears the violet padlock` was **renamed** to
`…a locked tab wears the accent padlock` and its two ADR-0077 assertions re-pinned (ADR-0078
*Supersedes*); its 13 probe cases were re-filed in `cases.iteration-63.json` — nine kept, four replaced,
because the four mutated text that no longer exists.

One self-inflicted failure is worth recording: `Iteration 64 the Git surfaces…` failed on its own
`assert "LINK" not in nav` because the explanatory comment named the token. The comment was reworded
rather than the assertion weakened — the assertion is the invariant; the comment is prose.

### Probe tallies

Run one file at a time, with no audit in flight (`pgrep -fl` first):

* `cases.iteration-64.json` — **`non-vacuous 31/31`**, EXIT=0.
* `cases.iteration-63.json` — **`non-vacuous 66/66`**, EXIT=0. This file takes ~3 min (66 cases, each
  running one guard body three times), so a non-verbose run under a 2-minute cap is killed before it
  prints its tally — that is a *timeout*, not a hang, and not a failure.

After both probes: no `*.probebak` anywhere in the tree, and `git status --porcelain` shows exactly the
9 modified + 7 new paths — byte-for-byte restoration held.

### Final audit

`bash ./scripts/source-audit.sh` re-run **after** the probes (probe and audit never overlap):
**`PASS=831 FAIL=0`**, EXIT=0. 863 log lines, 0 `^FAIL` lines.

### Deliverable

`dist/inkvault-iteration-64-result.zip` — 544 entries (537 at iteration 63, +7: the five ADRs, the
report, the worklog). Built with `{ git ls-files; git ls-files --others --exclude-standard; } | zip -X -q
<out> -@` (no trailing `-`). Verified: `unzip -l … | awk '{print $4}' | grep -x -- "-"` is **empty**, and
`dist/` is gitignored (`.gitignore:2:/dist/`) so the archive cannot contain itself. The report inside the
zip is byte-identical to `docs/iteration_reports/inkvault-iteration-64-report.md`, and a copy of the
report also sits at `dist/inkvault-iteration-64-report.md` (the convention iterations 58–63 followed).



---

## 6. Item 8 (reported mid-iteration): the command chooser cuts its last card

### The report
> "в корне select.png видишь низ обрезан. а точнее во время выбора уровня уценки markdown wasm плагином
> нашим - низ обрезается. может потому что перенесся текст на 2 строки (Apply где видишь), может еще
> почему-то. Но все равно обрезается и предыдущие исполнители пытались это починить и не смогли так как
> не понимали сути почему это происходит - твоя задача понять суть и починить."
> then: "эти 2 пункта пролистываются как во внутреннем списке. А визуально мы видим что если бы Apply слово
> не перенеслось бы на новую строку - вероятно было бы нормально по размерам"

Reproduced from `select.png` (1138x522 @2x = 569x261 logical). The dialog is `render_plugin_command_picker`
(`window.rs:32147`).

### Measured geometry (from the PNG, not from the comments)
| What | Device px | Logical px |
|---|---|---|
| Dialog | x 5..1122, bottom border y=500 | 558.5 wide, 250 tall |
| Dialog content box | 19..545 | 526 wide |
| Cancel button (borders at x=952, x=1088) | 952..1089 | 476..544.5 → **68.5 wide** |
| Left column (title/target/description) | 19..464 | **445 wide** |
| Description line 1 (85 chars) | x 39..897 | 19.5..448.5 → **429 wide** |
| Description line 2 ("Apply.") | x 38..95 | 19..47.5 |
| Card 1 | y 238..362 | **62 tall** |
| Card 2 | y 380..466 (clipped) | 43 of 62 |

### The essence
Two unit systems meet in this dialog:

* **chrome** — `p_4`, `gap_3`, `py_2`, `max_w(rems(560/16))`, `max_h(rems(400/16))` — is in **rem**, and the
  window's rem is `set_rem_size(px(BASE_REM_SIZE * ui_zoom))` = `16 * ui_zoom` (`window.rs:541, 2092`). So
  the chrome scales with **`ui_zoom`**.
* **text** — `ui_text_px(settings, base)` = `base * clamp(ui_font_size/13, 0.75, 1.7) * ui_zoom`
  (`window.rs:37838-37846`). So the text scales with **`ui_zoom` × `ui_font_size/13`**.

The dialog's width therefore carries a factor the text does not have — and the reader's
`settings.json` has **`ui_font_size: 15.0`, `ui_zoom: 1.0`**, i.e. **scale 15/13 = 1.1538**.

The description's box is the dialog's content width *minus the Cancel button*, because they share a row:

```
box = 526 - 12 (gap_3) - 68.5 (Cancel) = 445.5   measured 445  ✓
text needs 465 px (92 chars @ 5.05 px/char, from line 1's 429 px over 85 chars)
465 > 445  ->  the last word, "Apply.", wraps
```

At scale 1.0 the same arithmetic gives text 403 px in a box of 560-32-12-62 = 454 -> **fits with 51 px to
spare**. That is why every earlier iteration's arithmetic looked right: it was right for
`ui_font_size = 13`, which is not the font size the reader uses.

### Why the wrapped line cuts the *card*
The dialog's height is derived from an **intrinsic** measurement of its children, in which the description
is one line. In the final layout it is two, so the header is one line (~18 px) taller than the height the
dialog was sized for. A flex column absorbs that from the only child allowed to shrink — the command
viewport (`flex_initial` + `min_h(0)`) — which is exactly why the reader sees the two commands scroll
"как во внутреннем списке" and the second card cut.

The arithmetic closes: card 2 shows 43 px of its 62, and one description line at the reader's scale is
`10 * 1.1538 * 1.42 = 16.4` px. **The dialog is currently exactly as tall as the one-line prediction.**

### The fix
Remove the unit mismatch for the width that decides the wrap: size the chooser's box in the text's unit.
New helper next to `ui_text_px`:

```rust
fn ui_px(settings: &AppSettings, base: f32) -> Pixels   // base * scale(ui_font_size) * ui_zoom
```

and every length in `render_plugin_command_picker` moves from `rems(..)`/`p_4`/`gap_3`/`py_2` to `ui_px`,
so the dialog scales as one object with its text at any `ui_font_size`.

### Guards that assert the values this replaces (must be re-pinned, not weakened)
* `PY22A` (`Iteration 22 small plugin command pickers fit complete cards without scrolling`) — `.max_h(rems(400.0 / 16.0))`
* `PY49C` (`Iteration 49 the plugin command chooser keeps its last card fully visible`) — `.max_h(rems(400.0 / 16.0))`
* `PY55R` (`Iteration 55 the plugin command chooser is bounded by the window …`) — `.p(px(12.0))`
* `PY55V` (`Iteration 55 a command card is never compressed …`) — `.py_2()`, `.p_4()`, `.gap_3()`

### Outcome (item 9)

Implemented as **ADR-0083**. `ui_text_scale(ui_font_size)` is extracted from `scaled_ui_text_px`, and a new
`ui_px(settings, base)` uses the same factor times `ui_zoom`. Every length in `render_plugin_command_picker`
moved to `ui_px` — 16 call sites — except the three zero lengths (`rems(0.0 / 16.0)`: the overlay's four
insets and two `min_w` guards), which the guard explicitly allows.

Three unit tests pin it: a scaled length equals `ui_text_px` for the same base across four font sizes and two
zooms; it is its nominal value at the reference size (13); and it grows with the font size through the
clamped scale and with the zoom multiplicatively.

**Five** guards re-pinned, not weakened (one more than the four I predicted — the audit caught it):

| Guard | Was | Now |
|---|---|---|
| `Iteration 48 the plugin command chooser names its target and is height bounded` | `.max_h(rems(400.0 / 16.0))` | `.max_h(ui_px(&self.app.settings, 400.0))` |
| `Iteration 22 small plugin command pickers fit complete cards without scrolling` | a 1600-character window; the rem bound | slice from the scroll id to the first card; the scaled bound |
| `Iteration 49 the plugin command chooser keeps its last card fully visible` | the same window; two rem lengths | same re-scope; both scaled |
| `Iteration 55 the plugin command chooser is bounded by the window …` | `.p(px(12.0))` | `.p(ui_px(&self.app.settings, 12.0))` |
| `Iteration 55 a command card is never the child that gives way` | `.py_2()`, `min_h(rems)`, `.p_4()`, `.gap_3()` | each scaled |

The iteration-22/49 **character window** is worth calling out as its own lesson: it was 1600 characters after
`.id("plugin-command-picker-scroll")`, and the comment I added to that chain pushed `flex_initial`, `min_h`,
`max_h` and `overflow_y_scroll` all past the end of the window. The guard went **red**, which is the good
outcome — a windowed grep that no longer spans its subject *silently stops guarding* when the assertion
happens to be a `not in` one. Both guards now slice the construct: from the scroll id to the first card's
element id.

### Gates (item 9)

* `cargo check --workspace --all-targets --locked` — 0 errors.
* `cargo fmt --all --check` — EXIT=0.
* `cargo clippy --workspace --all-targets --locked -- -D warnings` — EXIT=0, no warnings.
* `cargo test --workspace --locked` — EXIT=0, 21 suites, **643 passed / 0 failed** (640 before item 9).
* `bash ./scripts/source-audit.sh` — **`PASS=832 FAIL=0`** (832 = 831 + the new unit guard), EXIT=0.
  An intermediate run reported `PASS=831 FAIL=1`; the one failure was the iteration-48 guard above, and it
  was re-pinned rather than worked around.
* probe `cases.iteration-64.json` — **`non-vacuous 48/48`**, EXIT=0.
* `cargo deny` — **not-run**, not installed.
