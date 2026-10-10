# InkVault — Iteration 63 worklog (working map)

**Baseline:** iteration 62 committed as `f7f28c9` ("fix(ui): place the minimap band and the scrollbar
thumb by one progress, drift honestly, and travel a click (ADR-0072)"). Audit `PASS=819 FAIL=0`, 21
suites / 628 tests, probe `non-vacuous 37/37`.

**Task:** the reader's three reports after iteration 62.

---

## 0. The three reports, verbatim and decoded

> **(1)** «да, почти как надо, но и редактор и минимапа при попытке пролиствования drag - дергаются, а
> точнее перескакивают, почему - а долджны плавно попиксельно как обычный скролл бар двигать позицию, а
> область под минимапу плавно без рывнов сдвигать и дейфоваать корректируя немнгоо»

Decoded: dragging the editor scrollbar thumb **and** the minimap band makes the position **jump** instead
of moving smoothly. It must move **pixel by pixel like a normal scrollbar**, and the minimap's area must
shift smoothly, without jerks, drifting with a slight correction.

> **(2)** «Нажать перейти follow up по строкам в плеере tts — снах проверяет в этом активно ли табе
> играет плеер, и если нет то находит таб с этим файлом и переключается на этот таб, если нет таба
> среди активных и активный таб не заблокирован то переходит в текущем табе на тот файл, а если текущий
> таб заблокирован и нет среди табов открытых того что играет — то открывает новый таб и в нем
> показывает подсветку желтую нашу и позицию что и как играется, восстанавливая состояние. Это есть
> логика выбора куда переключаться и показывать уже есть в иконке плеера какая справа внизу появляется.
> … А то есть сначала проверяем и открываем файл если надо в фокус а потом уже переход к месту строк
> файла к нужным»

Decoded: the TTS player's "follow along the lines" control must **first resolve and focus the file** using
the route that already exists for the bottom-right player icon, and **only then** jump to the line. The
route: (a) already playing in the active tab → nothing to do; (b) an open tab holds the file → activate it;
(c) no such tab and the active tab is unlocked → retarget the current tab; (d) the active tab is locked and
no tab holds the file → open a new tab and restore the yellow highlight and the playback position there.

> **(3)** «Выделение текста таблицы в режиме чтения не работает — нужно доделать чтобы можно было
> выделять верно»

Decoded: selecting text inside a rendered Markdown table in **reading mode** does not work. Make it work
correctly.

---

## 1. Item 1 — the drag jumps instead of moving pixel by pixel

### 1.1 What a drag does today

`update_scrollbar_drag` (window.rs ~20305) and `update_minimap_drag` (~17128) both do:

```
pointer_y → thumb_top → target_progress = thumb_top / travel
         → apply_scrollbar_progress(Editor, target_progress, viewport_height, cx)
         → editor_scrollbar_target_offset(progress, vh, item_count) -> ListOffset
         → editor_list.scroll_to(ListOffset)
```

and the painted position (the thumb, and the minimap band that reads the same progress) comes back from

```
scrollbar_metrics(Editor)
  → editor_scrollbar_units(...)            // stable source-line estimate
  → editor_scrollbar_frame_units(..., editor_scrollbar_observed_units(...))
  → scrollbar_progress_from_units(frame.top_units, total, visible)
```

### 1.2 The three defects, all in the **source-line-unit** round trip

**(a) The target is quantized to a source line.** `editor_scrollbar_target_offset` does
`item_ix = map.block_index_for_source_line(target_units.floor() as usize)` and only then interpolates
`offset_in_item`. The `.floor()` is on **source lines**, and the interpolation divides by the block's
**line span**, not its painted height — so the round trip is lossy wherever a block's lines are not
uniformly tall.

**(b) The interpolation can silently collapse to zero.** `offset_in_item` is
`bounds_for_item(item_ix).map(...).unwrap_or(px(0.0))`. `ListState::bounds_for_item` returns `None` for any
item that is **not currently laid out** — and during a drag the target block is routinely outside the
current viewport. So the target snaps to the block's **top**: a jump of up to a whole block height.

**(c) The painted progress comes from a one-frame-stale prepaint capture.**
`editor_scrollbar_observed_units` reads `editor_pointer_rows`, captured at the **previous prepaint**. A drag
issues a `scroll_to` per mouse-move, which is typically faster than the frame rate, so the capture can be
several events behind and the thumb then catches up in one jump. When the capture is unusable the code
falls back to `stable_top_units` — a **different formula** — so the thumb also flips between two
authorities. The existing test `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture`
only covers a wheel gesture.

### 1.3 GPUI already has the pixel-domain protocol, and the app half-wires it

`gpui-0.2.2/src/elements/list.rs` (verified by reading the vendored crate):

| API | meaning |
|---|---|
| `scrollbar_drag_started()` | freezes `scrollbar_drag_start_height` = the content height at drag start |
| `scrollbar_drag_ended()` | releases it |
| `max_offset_for_scrollbar() -> Size<Pixels>` | `max(frozen_content_height − viewport_height, 0)` — a **pixel** range |
| `scroll_px_offset_for_scrollbar() -> Point<Pixels>` | the current scroll offset **in pixels**, drag-adjusted (negated) |
| `set_offset_from_scrollbar(point)` | set the scroll offset **in pixels** (`point.y` is `-offset`) |

`set_offset_from_scrollbar` maps the pixel offset to `ListOffset` itself, via
`items.find(Height(new_scroll_top), Bias::Right)` — **no `bounds_for_item`, no floor to a line, no
dependence on materialization**. That is the "normal scrollbar" behaviour the reader is asking for.

The app already calls `scrollbar_drag_started` / `scrollbar_drag_ended` (in `arm_scrollbar_drag` and
`end_scrollbar_drag`) but **never calls** `set_offset_from_scrollbar`, `max_offset_for_scrollbar` or
`scroll_px_offset_for_scrollbar`. Verified: `grep -rn "set_offset_from_scrollbar\|max_offset_for_scrollbar\|
scroll_px_offset_for_scrollbar\|scroll_by(" crates/` returns nothing.

The round trip is exact, by construction:

* setter: `new_scroll_top = (point.y − drag_offset).abs().clamp(0, content_live − height)`
  with `drag_offset = content_live − content_at_drag_start`;
* `max_offset_for_scrollbar().y = content_at_drag_start − height`;
* `scroll_px_offset_for_scrollbar().y = −(summary.height + offset_in_item − drag_offset)`.

So `progress → point.y = −max_offset·p` → `new_scroll_top = max_offset·p + drag_offset`, and reading back
gives `new_scroll_top − drag_offset = max_offset·p` → `p`. The `drag_offset` cancels. No stored state is
needed — the progress is **read**, not remembered, so ADR-0072's "no independent window state" holds.

The editor list has **no padding**: it is `ListState::new(0, ListAlignment::Top, px(EDITOR_LIST_OVERDRAW_PX))`
and rendered as `list(workspace.editor_list.clone()).w_full().h_full()` (window.rs ~34420, ~34926), so
`last_padding` is the default zero edges and `scroll_max == max_offset_for_scrollbar().y` exactly. The
`ListAlignment::Bottom` special case in the setter cannot fire for the editor.

### 1.4 The decision for item 1

1. `apply_scrollbar_progress`'s **Editor** arm keeps its progress semantics for the *click* path (a click
   names a scrollbar position — ADR-0072 — and reaches the padded bottom through `item_ix = item_count`).
2. The **drag** paths (`update_scrollbar_drag` for `ScrollbarKind::Editor`, and `update_minimap_drag`) drive
   the list through `set_offset_from_scrollbar`, i.e. in the pixel domain.
3. While an editor drag is in flight, `scrollbar_metrics(Editor)`'s progress is read from the pixel domain
   (`-scroll_px_offset_for_scrollbar().y / max_offset_for_scrollbar().y`, clamped), so the thumb and the
   minimap band track the pointer exactly and cannot lag or flip authority. Outside a drag the existing
   source-line progress stands, which is what keeps a short document scrollbar-free and the thumb extent
   stable during a selection repaint (ADR-0039/0065).
4. The minimap band needs no change of its own: it already reads `scrollbar_metrics(Editor).progress`, and
   the atlas offset `clamp(viewport_start_row − band_top, 0, H_map − H_view)` is continuous in `progress`
   and `viewport_start_row` (both continuous), so the drift becomes smooth once the progress is exact.

---

## 2. Item 2 — the TTS follow must resolve the file before it jumps

### 2.1 The three call sites (verified)

| site | line | what it does today |
|---|---|---|
| status-bar speaker → `follow_read_aloud_position` | 8003 | guards the reveal on `active_document != plan.document_id`, then `ensure_current_read_aloud_visible()`, then places the caret. **The correct route.** |
| player panel "To file" → `jump_to_current_read_aloud_chunk` | 7596 | `reveal_read_aloud_file(file_id)` then `ensure_current_read_aloud_visible()` |
| player panel follow toggle → `set_read_aloud_follow` | 7297 | sets the flag and, when turning follow **on**, calls `ensure_current_read_aloud_visible()` — **no file resolution at all** |

`reveal_read_aloud_file` (8045) already implements the three-way route the reader describes:
an existing tab showing the file wins → `activate_tab_flow`; else `NavigationDisposition::CurrentTab` when
there is an active tab and it is not locked; else `NavigationDisposition::NewTab`. `navigate_to_file`
(10321) is **synchronous** and refuses `CurrentTab` on a locked tab, so the route is complete.

### 2.2 The two defects

**(a) The follow toggle never resolves the file.** `set_read_aloud_follow(true)` calls
`ensure_current_read_aloud_visible()`, which scrolls **the active document's** list using a line number that
belongs to the **spoken** document. If the reader is looking at another note, nothing visible happens.

**(b) The position cannot survive an asynchronous note load.** `ensure_note_loaded` (10284) loads the file on
a **worker thread** (`thread::spawn` → `AppEvent::NoteLoaded`). So when `reveal_read_aloud_file` opens a file
that is not yet in `vault.documents`, `ensure_current_read_aloud_visible`'s
`self.vault.documents.get(&document_id)` returns `None` and it **returns early** — no scroll, no caret — and
nothing retries. That is the reader's "the new tab opens but the position is not restored".

### 2.3 The decision for item 2

1. Factor the shared route into **one** helper — `reveal_spoken_document()` — that: returns early when the
   active document is already the spoken one; otherwise resolves the spoken `FileId` and calls
   `reveal_read_aloud_file`. All three call sites use it, so the route exists in one place (the reader's
   "this logic already exists in the player icon — reuse it").
2. Make the reveal **survive an async load**: when the spoken document is not loaded yet, record a pending
   reveal (`document_id` + `SourceOffset`) and apply it when the document arrives. `ensure_current_read_aloud_visible`
   is the one place that computes the line from the source, so it is also the one place that should set and
   clear the pending reveal.

---

## 3. Item 3 — table text selection in reading mode

### 3.1 The defect, measured rather than assumed

`render_editor_block` (window.rs ~35752) branches on `block.table_row`. The table branch builds, for every
cell, its own string:

```rust
let content = if is_header && !cell.text.is_empty() {
    StyledText::new(cell.text.clone()).with_highlights(vec![(0..cell.text.len(),
        HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() })])
} else {
    StyledText::new(cell.text.clone())
};
row = row.child(cell_view.child(content));
```

and it **never sets `text_layout`**. Every other branch (code, body) renders `prepared.text` +
`prepared.highlights` and registers `text_layout = Some(PendingEditorBlockLayout { layout, visible_offset })`.

Consequences, in order of severity:

1. **No highlights at all** — the selection background lives in `prepared.highlights` (`editor_block.rs`'s
   `visible_selection`, built from the block's `runs`), so nothing is painted in a table cell.
2. **No registered layout** — `render_editor_block` returns `(element, text_layout)` and the caller
   (`~34618`) feeds `pointer_layout` / `pointer_visible_offset` into the pointer capture. With `None`, the
   pointer has nothing to map against inside a table, so a selection cannot even be *started* there.
3. **The strings differ.** Measured with a temporary test on
   `| Name | Count |` / `| :--- | ---: |` / `| **Vault** | 2 |`:
   * block 0 `visible_text() == "| Name | Count |"`, one run `T0..16 = "| Name | Count |"`;
   * block 2 `visible_text() == "| Vault | 2 |"`, runs `T"| "`, `H`(the `**`), `T"Vault"`, `H`(the `**`),
     `T" | 2 |"`.

   So the block's visible text keeps **the pipes**, and the renderer draws only `cell.text` — the pipes are
   never drawn. A highlight range in the block's visible space therefore does not address the cell's string
   at all.

### 3.2 The decision for item 3

1. **Projection**: for an inactive table row, hide the pipe chrome so the block's visible text is exactly
   the concatenation of the cell texts (each cell's visible range is then derivable from the runs, and the
   drawn text equals the prepared text).
2. **Renderer**: render every cell through `prepared.text` and `prepared.highlights`, **sliced to that
   cell's visible range**, so the selection, syntax and search backgrounds all land correctly.
3. **Pointer capture**: push one `EditorPointerRowLayout` per cell (each with the cell's own `bounds`,
   `layout` and `visible_offset`) so the pointer maps into the block's visible text, and hence into source
   offsets, inside a table. The capture's clear-once flag (`capture_pointer_rows_reset.replace(true)`) makes
   several canvases per row safe.

---

## 4. Files this iteration touches

| File | Item | Why |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1, 2, 3 | the drag's pixel domain; `scrollbar_metrics`'s drag progress; the shared read-aloud route + pending reveal; the table cell renderer and pointer capture |
| `crates/core/src/display_map/builder.rs` | 3 | hide the table pipe chrome in an inactive row |
| `crates/core/src/display_map/table.rs` / `model.rs` | 3 | only if a cell's visible range needs a home in the model |
| `scripts/source-audit.sh` | — | amend the guards that pin the superseded drag and table rendering; add the iteration-63 guards |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-63.json` | — | one probe case per amended/new guard |
| `docs/adr/0073-…md` + `docs/adr/README.md` | — | the decision record |
| `docs/iteration_reports/inkvault-iteration-63-report.md` | — | the report |

## 5. Status board

| # | Item | Status |
|---|---|---|
| A1 | editor scrollbar drag moves pixel by pixel (`set_offset_from_scrollbar`) | DONE — `set_editor_scroll_from_drag_progress` |
| A2 | the painted progress during a drag is read from the pixel domain (no stale capture, no authority flip) | DONE — `editor_drag_pixel_progress` preferred by `scrollbar_metrics` |
| A3 | the minimap band drag uses the same pixel domain, and the atlas drifts smoothly | DONE — `update_minimap_drag` calls the same setter |
| A4 | **A1–A3 were reverted** (§8) and the jerk fixed by the stable block height; the in-block offset is a **positive** distance (§9) | DONE — ADR-0074 + ADR-0075 |
| B1 | one shared `reveal_spoken_document()` route for the speaker, "To file" and the follow toggle | DONE |
| B2 | the reveal survives an asynchronous note load | DONE — **but not as planned; see §5.1** |
| C1 | the projection hides table pipe chrome so the drawn text is the prepared text | DONE — `project_table_row` / `project_table_cell`, `MarkdownTableCell::visible` |
| C2 | table cells render through `prepared.text` / `prepared.highlights` (selection paints) | DONE — sliced by `cell.visible`, `clip_highlights` rebases |
| C3 | table cells register a pointer layout (selection can be started) | DONE — **but not as planned; see §5.1** |
| E1 | double click on the file title toggles reading mode | DONE — §9.2 (a) |
| E2 | double click on a tab locks / unlocks it | DONE — §9.2 (b) |
| E3 | a locked tab wears the header's read-only purple | DONE — §9.2 (c) |
| D | gates + probe + ADR + report + archive | DONE |

### 5.1 Where the implementation diverged from this map

**B2 — the planned pending reveal was replaced by a liveness rule.** §2.3 planned to queue a pending
reveal (`document_id` + `SourceOffset`) and apply it when the async load landed. That is not what shipped,
because the premise turned out to be avoidable rather than true: a plan is `(document_id, revision)`-bound
(ADR-0035) and the vault prunes a **clean** document once no tab references it, so a plan can only name a
document nobody holds when the session is already dead. `tick` therefore **ends** such a session (the same
rule the edit-continuity path already applies), which makes "a live session always has its document in
memory" an invariant instead of a hope — and the reveal can stay synchronous with no queue, no retry and no
new state to go stale. The early return in `ensure_current_read_aloud_visible` is kept and now documented as
covering only a plan the pump has not looked at yet.

**C3 — one row layout carrying a cell list, not one row layout per cell.** §3.2 planned to push a separate
`EditorPointerRowLayout` per cell. That would have duplicated the row in `editor_pointer_row_for_point`'s
search (several rows with the same `block_index`), so instead `EditorPointerRowLayout` gained
`cells: Rc<RefCell<Vec<EditorPointerCellLayout>>>`: the row keeps its one entry, and
`source_offset_for_pointer_row` consults the cell list first. The clear-once flag then still fires exactly
once per row, as §3.2 required.

**Extra, not in this map — the session-liveness stop and the re-pinned guards.** Two guards had to be
re-pinned (`Iteration 59 the go-to-file control …` and `Iteration 51 Read Aloud follow owns the caret …`),
and a third — the iteration-26-era `editor scrollbar position and drag use whole-document source authority`,
which forbade `max_offset_for_scrollbar`/`scroll_px_offset_for_scrollbar` **outright** — had to be narrowed
rather than amended, since ADR-0073 makes that pair the *drag* authority while leaving it non-authoritative
for the resting position. That guard is the one to read if this change is ever revisited.

## 6. Gates

`bash -n scripts/source-audit.sh` before every audit run · `bash ./scripts/source-audit.sh` (redirect to a
log and `grep -E '^(FAIL|SUMMARY)'` — `tail` eats the summary) · `cargo fmt --all --check` ·
`cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` ·
the guard probe with `cases.iteration-63.json` · `cargo deny` → **not-run** (not installed).

Toolchain is not on PATH: `export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH`.

## 7. Verification notes for a future reader

* There is **no gpui test harness** (`TestAppContext` appears nowhere), so a drag's pixel-exactness and a
  table selection are provable only by guard + unit test; the runtime proof is the reader's rebuild.
* A guard body is a single-quoted shell string: a literal `'` **anywhere** in it (including prose) closes
  the string. Write "the scrollbar own", never a possessive. 8 recurrences so far.
* In a Python heredoc, never use one name for both a file-wide tightened string and a function — `flat` for
  the string, `tight(chunk)` for the function.

---

## 8. Correction — the §1 pixel-domain drag was wrong, and the drag is back on source units

### 8.1 What the reader reported on the ADR-0073 build

> "в итерации 63 поломал движение минимапы, а точнее drag скролл бара и указателя минимапы, стало хуже чем
> в 61-62 итерациях было. мы двигаем скролл бар и на самый верх страницы передвигаем, а редактор сдвигается
> всего на несколько пикселей. а также не можем до самого низа по минимапе пролистать"

Dragging the thumb over its **entire** travel moved the note a few pixels, and the **end of the note was
unreachable** by dragging. §1's whole travel was ~192 px.

### 8.2 Root cause — `items.summary().height` is not the document height

Read from the vendored crate, not inferred:

```rust
// gpui-0.2.2/src/elements/list.rs, `impl sum_tree::Item for ListItem`
ListItem::Unmeasured { focus_handle } => ListItemSummary {
    count: 1, rendered_count: 0, unrendered_count: 1,
    height: px(0.),                     // <-- an unmeasured row contributes NOTHING
    has_focus_handles: focus_handle.is_some(),
},
ListItem::Measured { size, .. } => ListItemSummary { height: size.height, .. },
```

`splice` inserts every row as `ListItem::Unmeasured`; GPUI measures a row only when it lays it out — the
viewport plus `overdraw` either side. Therefore:

```
summary().height          ≈ viewport_height + 2 * EDITOR_LIST_OVERDRAW_PX
max_offset_for_scrollbar  ≈ 2 * EDITOR_LIST_OVERDRAW_PX = 2 * 96.0 = 192 px
```

and `set_offset_from_scrollbar`'s own `scroll_max` uses the same `summary().height`, so it clamps to the same
192 px. **That is both symptoms, exactly**: the drag's whole travel is 192 px, and 192 px is the deepest
scroll any drag can reach.

§1's round-trip algebra (`drag_offset` cancels; `progress → point.y → progress` is exact) was **correct** —
it was measuring a self-consistent quantity whose *definition* had been misread. The proof was about the
round trip; it was never about whether `summary().height` describes the document.

`ListState::measure_all()` would fix the number and is not an option: it lays out every row of the document
on every `splice`, and the editor re-splices as the reader types.
`docs/architecture/inkvault-minimap-research-v1.md` already records that the minimap cannot be built through
it, and guard `editor scrollbar avoids measure_all and uses the stable source-unit path …` forbids it.

### 8.3 The change map

| # | Site | Before (ADR-0073) | After (ADR-0074) |
|---|---|---|---|
| 1 | `update_scrollbar_drag` | `if kind == Editor { set_editor_scroll_from_drag_progress(..) } else { apply_scrollbar_progress(..) }` | `apply_scrollbar_progress(drag.kind, target_progress, viewport_height, cx)` for every kind |
| 2 | `update_minimap_drag` | `set_editor_scroll_from_drag_progress(target, cx)` | `apply_scrollbar_progress(ScrollbarKind::Editor, target, viewport_height, cx)`, inside the `scrollbar_metrics` guard that supplies `viewport_height` |
| 3 | `scrollbar_metrics` (Editor arm) | `if let Some(drag_progress) = editor_drag_pixel_progress() { .. } else if at_real_bottom { .. } else { .. }` | `if frame.at_real_bottom { 1.0 } else { scrollbar_progress_from_units(..) }` |
| 4 | deleted | `editor_drag_owns_scroll`, `editor_drag_pixel_progress`, `set_editor_scroll_from_drag_progress` | gone |
| 5 | **`editor_scrollbar_target_offset`** | `offset_in_item` from `bounds_for_item(item_ix).map(..).unwrap_or(px(0.0))` | `stable_offset_within_block(target_units, range.start, self.editor_scrollbar_row_height(), span)` |
| 6 | `editor_scrollbar_units` | inline `span` + inline `stable_item_height` + inline `within_item` | `stable_block_span(&range)`, `stable_fraction_within_block(..)`, `self.editor_scrollbar_row_height()` |
| 7 | new | — | `editor_scrollbar_row_height()`, `stable_block_span`, `stable_block_height`, `stable_fraction_within_block`, `stable_offset_within_block` |
| 8 | new tests | — | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset`, `a_stable_block_height_is_at_least_one_row` |

Items 1–4 undo §1. Items 5–8 are the **actual** fix for the jerk §1 was written to remove.

### 8.4 Why item 5 is the jerk fix

`bounds_for_item(ix)` returns `None` unless that exact row is `ListItem::Measured`:

```rust
if ix < scroll_top.item_ix { return None; }
...
if let Some(&ListItem::Measured { size, .. }) = cursor.item() { if count == ix { .. Some(..) } }
```

A drag aims past the rendered band **immediately** (the band is the viewport plus `EDITOR_LIST_OVERDRAW_PX`
either side), so `None` was the common path, not the edge case — `offset_in_item` collapsed to `px(0.0)` and
the position snapped to the **top of each block in turn**. The note advanced in steps one block tall and the
sub-block part of the pointer's travel was thrown away. That is "рывки/перескакивают".

Item 5 replaces that with the **stable estimate the forward direction already divides by**, so
`progress → offset → progress` is the identity (same `stable_block_height`, same `0.0..0.999` clamp on both
sides). The mapping is then **continuous**: crossing a block boundary moves the rendered position by
`real_h(k) − est_h(k)` instead of by the whole block `real_h(k)`.

**The residual, stated rather than hidden:** a block whose real height differs from
`estimated_row × span` lands slightly off *inside* that block, bounded by that block's estimate error and
varying smoothly with the pointer. Using the **measured** height when the block happens to be laid out was
considered and rejected — the forward direction must keep the estimate (measured row bounds in the thumb's
geometry caused flicker/resize during selection drags; ADR-0039/0065), and a round trip needs both
directions in one space.

### 8.5 Acceptance against the reader's original specification

| Criterion | How it is met |
|---|---|
| 1. `scrollTop = 0` → map top and highlight flush to the panel top | `progress = 0` → `target_units = 0` → `item_ix = 0, offset_in_item = 0` |
| 2. max `scrollTop` → map bottom and highlight flush, last line highlighted | `progress ≥ 0.999` → `ListOffset { item_ix: item_count, .. }`, the documented past-the-end request |
| 3. `H_map = 1.5 × H_view`, 10 % scroll → 5 % offset | `minimap_map_offset` unchanged (ADR-0072); still a unit test |
| 4. offset monotone and smooth, no jumps or sticking | this section — the round trip is now the identity, so the mapping is continuous |
| 5. highlight height constant during scroll | unchanged (`H_slider = H_view × s`, from `minimap_band_scale`) |
| 6. highlight never leaves the panel | unchanged (`minimap_scroll_geometry` clamps `top` into `travel`) |

### 8.6 Guard changes for the correction

* `Iteration 63 an editor drag names a source-line position and its round trip is the identity` — **rewritten**
  from the ADR-0073 guard `… moves the position pixel for pixel and only a click travels`, which never
  shipped. It now pins: both drags route to `apply_scrollbar_progress` and neither mentions the pixel pair;
  `editor_scrollbar_target_offset` has **no `bounds_for_item` in its code** and does use
  `stable_offset_within_block` with the shared row metric; the forward direction uses
  `stable_fraction_within_block`; the three helpers carry their exact formulas; the past-the-end request is
  present; the two tests exist; the click still travels through the tween.
  * **New trap found:** the guard's `"bounds_for_item" not in target` was defeated by the *doc comment*
    explaining why it is gone. The guard now strips `//`-comment lines first (`code(chunk)`), because the rule
    is about the code, not about the prose that records the reason.
* `editor scrollbar position and drag use whole-document source authority` — **restored to its original form**
  (`! gq -q "\.max_offset_for_scrollbar()"`, same for `scroll_px_offset_for_scrollbar`), undoing the
  narrowing ADR-0073 required.
* `Iteration 62 a click travels through the editor tween and a drag stays a direct move` — **restored** to
  asserting that both drag bodies call `self.apply_scrollbar_progress(`.
* `Iteration 63 decision record and report are bundled` — extended to require **both** ADR-0073 and ADR-0074
  (file, README entry and `Supersedes:`).

---

## 9. Second correction — the in-block offset is a distance **into** the block

### 9.1 What the reader reported on the ADR-0074 build

> "работает, неплохо. но при drag минимапы и скролла — легкие подергивания и минимапы-битмапы и редактора — а
> точнее например тянем скроллбар вниз, страница должна вверх идти — а мы видим что и скроллбар идет вниз
> (верно) и текст редактора идет вниз (не верно) а затем рывком перескакивает вверх (направление вверх верно,
> рывок не верно). найди в чем дело"

The thumb moves down (correct), the text moves **down** (wrong), then the text **snaps up** in a jerk. Once per
block, all the way down the note.

### 9.2 Root cause — the sign of `ListOffset::offset_in_item`

`offset_in_item` is the **distance from the block's own top to the viewport's top** — a non-negative magnitude
*into* the block. Read from the vendored crate (not inferred), five sites agree:

| `gpui-0.2.2/src/elements/list.rs` | reads it as |
|---|---|
| `:333` `cursor.start().height + current_offset.offset_in_item` | the scroll top's content position |
| `:467` `summary.height + logical_scroll_top.offset_in_item - drag_offset` | the scrollbar's pixel offset |
| `:482` `let start_y = cursor.start().height + scroll_top.offset_in_item;` | where the block starts |
| `:707` `scroll_top.offset_in_item = scroll_top.offset_in_item.max(px(0.));` | a quantity clamped **up to zero** |
| `:813` `item_origin.y -= layout_response.scroll_top.offset_in_item;` | subtracted from the item's origin |

and the canonical relation is written twice — `:343` `offset_in_item: new_pixel_offset - cursor.start().height`
and `:516` `let offset_in_item = new_scroll_top - start.height;`, both `pixel_offset − item_start`.

ADR-0074 returned `px(-stable_block_height(...) * fraction)`. `:813` subtracts a negative → the block is drawn
**down**; `:707`'s `.max(px(0.))` then clamps it away → the **snap**. `scroll_editor_to_top` had the same flip
(`px(-start_offset_px * remaining_factor)`).

### 9.3 Why the round trip could not catch it

`a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` passed with **either** sign, because
`stable_fraction_within_block` takes `.abs()`. That `.abs()` is deliberate — GPUI's own autoscroll path stores
a negative offset (`list.rs:825`, `:851`), so the forward direction must read both conventions as the same
distance — and the price is that **the identity is sign-blind by construction**. A test of the round trip says
nothing about which way the block moves. Only a hand on the scrollbar could find it.

### 9.4 The change map

| Site | ADR-0074 | ADR-0075 |
|---|---|---|
| `stable_offset_within_block` | `px(-stable_block_height(estimated_row, span) * fraction)` | `px(stable_block_height(estimated_row, span) * fraction)` |
| `scroll_editor_to_top` | `offset_in_item: px(-start_offset_px * remaining_factor)` | `offset_in_item: px(start_offset_px * remaining_factor)` |
| `stable_fraction_within_block` | `.abs()` | `.abs()`, now with the reason documented |
| `stable_offset_within_block` doc | — | the five GPUI citations, the sign stated as contract |
| round-trip test | round trip only | **also** asserts `offset >= px(0.0)` |
| guard `PY63A` | — | **also** asserts no negation of the block height, and the positive `scroll_editor_to_top` |

### 9.5 The three features (same request)

**(a) double click on the file title toggles reading mode.** In `render_document_breadcrumbs`, the file-title
item gets `.on_mouse_down(MouseButton::Left, … if event.click_count >= 2 { this.toggle_read_only_mode(cx); })`
plus a tooltip line `SharedString::from("Double-click: read-only mode")`. Bound on the **name**, not the trail
— the path segments are their own segments. Routes to the existing `toggle_read_only_mode`, so the gesture and
the context menu share one toggle. It reaches the app at all because `window_control_area(Drag)` is inert on
macOS: `on_hit_test_window_control` is a no-op in `mac/window.rs:1409` and only Windows maps the area to
`HTCAPTION`.

**(b) double click on a tab locks / unlocks it.** In `render_tabbar`, each tab gets
`.on_mouse_down(MouseButton::Left, … if event.click_count >= 2 { this.toggle_tab_lock(tab_id, cx); })` — the
gesture the strip's **empty area** already answers. Bound on the **whole tab** (label, padlock, padding); the
label's single click still activates, and activation is idempotent.

**(c) a locked tab wears the header's purple.** `render_tabbar` binds `let read_only =
self.app.settings.read_only_mode;` — the same flag `render_topbar` tints on — and the background becomes
`.bg(crate::ui::shell::topbar_surface(if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE }, read_only &&
locked,))`. One helper, so the two purples cannot become two purples. `read_only && locked`, not `locked`: with
read-only off the tint is a no-op, so purple always means "locked **and** read-only".

### 9.6 Guard and probe changes

* New guard `Iteration 63 the file title and the tabs carry the read-only lock` (`PY63D`): the file-title
  double click and its tooltip; the tab double click; `toggle_tab_lock` as one shared toggle; the tab
  background `topbar_surface(…, read_only && locked)`; `render_tabbar` reading `read_only`; and
  `render_topbar` still using `bar_surface(BG_TAB_BAR, read_only)`.
* `Iteration 63 an editor drag …` (`PY63A`) gained the **sign** assertions: `stable_offset_within_block` must
  not negate `stable_block_height`, and `scroll_editor_to_top` must animate the positive form.
* `Iteration 63 decision record and report are bundled` — extended to require **all three** ADRs
  (ADR-0073/0074/0075: file, README entry and `Supersedes:`).
* Probe: `cases.iteration-63.json` grew 22 → **33** cases (7 for `PY63D`, 3 for ADR-0075 in the bundling
  guard, 2 sign cases, and the re-run of the rest). **`non-vacuous 33/33`, first run.**

  * **Anchor-uniqueness trap, hit while writing `PY63D`:** every token the guard asserts on occurs **twice**
    in `window.rs` — `this.toggle_read_only_mode(cx);` (gesture *and* context menu),
    `let read_only = self.app.settings.read_only_mode;` (`render_topbar` *and* `render_tabbar`),
    `toggle_tab_lock` (toggle, gesture, menu). The cases therefore pin the **whole multi-line listener** or
    the declaration **with its own comment line**, never the bare token. A case anchored on the token would
    have mutated the wrong site.
  * **Shell trap, hit while investigating (not a guard failure):** `grep -n "a\|b" file` returns **nothing**
    on macOS — BSD `grep` has no `\|` BRE alternation. The empty result read as "the feature was never
    applied". Use `grep -nE`, or the Grep tool. Already in the skill; this is recurrence number two.

### 9.7 Gates at the end of the iteration

`PASS=824 FAIL=0` (baseline 819; +5 = `PY63A`–`PY63D` + the bundling guard) · `cargo fmt --all --check` exit 0
· `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0 · `cargo test --workspace --locked`
21 suites / **632 tests, 0 failed** · probe **`non-vacuous 33/33`** · `cargo deny` **not-run** (not installed).


## 10. Third correction — a drag is painted where it wrote, and a block is as tall as it paints

### 10.1 What the reader reported on the ADR-0075 build

Two defects, in one message:

1. **"рывок-коррекцию … и так через определенное расстояние"** — dragging the scrollbar now goes the right
   way, but after a short distance *both* the editor and the minimap make a correction jerk, periodically.
   Reader's hypotheses: rounding, a less precise process, or a smooth move **that ignores line wrapping** and
   advances too slowly pixel by pixel, so "иной системе приходится корректировать-нагонять".
2. **"двойной клик на папку для включения/выключения read-only режима не работает"** — feature (a) of §9.5,
   shipped in the first delivery, had never worked at all.

### 10.2 Two independent causes for defect 1

**(a) The position authority is one frame stale, and a drag moves a screenful per frame.** ADR-0039 made the
previous prepaint's capture the *unconditional* authority for `top_units`, with a good reason (two
alternating formulas are a flicker). A wheel tick lags by a few pixels. A drag maps the pointer's absolute
position and its mouse moves arrive in bursts, so one frame can move the list a whole screenful — and the
thumb and band get painted where the viewport *was*, then snap forward. The indicators are the "other system"
that has to catch up.

Fix: `EditorPositionAuthority { Measured, Stable }`. `editor_scroll_owned_by_hand()` (editor thumb drag OR
minimap band drag) ⇒ `Stable`, i.e. the stable units the hand itself wrote; everything else ⇒ `Measured`.
The authority is a pure function of who owns the scroll, so it cannot alternate *inside* a gesture — the
property ADR-0039 was protecting. `at_real_bottom` stays on the capture under both arms: only a measurement
knows the tail is on screen, and dropping it would put the track bottom out of reach again (ADR-0074 §1).

**(b) A source line is not a painted line.** `stable_block_height(estimated_row, span)` sized a block as
`span` source lines of the settings row height, but the editor wraps (`EDITOR_READABLE_COLUMNS = 83.0`,
`limit_editor_width` defaults true), so a block of `span` source lines is `span` *wrapped* rows tall. Every
wrapped block was short by its wrap factor ⇒ the drag moved at `1/k` of the pointer's rate inside it and
jumped at its end. Exactly the reader's "без учета переносов".

Fix: `measured_block_line_height` takes the **mean** painted height of the block's captured lines — a line's
painted height already contains its wrapped rows, so the mean carries the wrap factor with no wrap model and
no column arithmetic. `editor_block_line_metric` prefers it, falling back to `editor_scrollbar_row_height()`
for an unpainted block. Both directions call it in the same frame, so the round trip stays the identity. The
**mean**, not the sum: a block taller than the painted band would otherwise grow as the reader scrolled it.

This is *not* what ADR-0074 §3 rejected. That rejection was about the **extent** (the quantity that resized
and flickered, ADR-0039 / ADR-0065). A per-line height cannot resize anything, and the extent line is
asserted **unchanged** in the guard.

### 10.3 Defect 2 — the file title was inside a native drag region

The `trail` div carried `.window_control_area(WindowControlArea::Drag)`. AppKit claims a double click on a
drag region as a **window zoom** before the app is asked, so the breadcrumb's own `.on_mouse_down` never
fired. Verified in the vendored crate: `on_hit_test_window_control` is a no-op at `mac/window.rs:1409`, only
Windows maps the area to `HTCAPTION` — so the region bought nothing on macOS and cost a gesture. Iteration
22's rule (native window movement on explicit *blank* regions only) already covers this; the empty-breadcrumb
placeholders and the traffic-light pad keep their `Drag`, `trail` loses it.

### 10.4 Guard and probe changes

* **`PY63A`** re-pinned: `stable_block_height` carries `(line_height * span as f32).max(line_height)`;
  `measured_block_line_height` carries its mean, its `row.block_index != block_index`, its
  `!height.is_finite() || height <= 0.0` guard and `(count > 0).then(…)`; `editor_block_line_height`'s
  signature and `editor_block_line_metric`'s `.unwrap_or_else(|| self.editor_scrollbar_row_height())`;
  **both** directions pinned to `self.editor_block_line_metric(item_ix)` as flattened whole calls; the extent
  line asserted **unchanged**; `a_block_is_as_tall_as_its_wrapped_lines_paint` must exist.
* **`PY63D`** extended: the `trail` chain (sliced `let mut trail = div()` → `.text_size(`) must not contain
  `window_control_area(WindowControlArea::Drag)`. The explanatory comment names `WindowControlArea::Drag` in
  backticks but not as a call, so it cannot defeat the negation.
* **`PY63E`** (new) — `editor_scroll_owned_by_hand` names both gestures and no other `ScrollbarKind`;
  `editor_position_authority` branches on it; the resolver takes `position: EditorPositionAuthority` and
  selects `observed_top_units` / `stable_top_units`, with `at_real_bottom` passed through from the capture
  under both arms and `None => (stable_top_units, false)`; **both** call sites pass
  `self.editor_position_authority()`; and the unit test exists.
* Probe: 33 → **59** cases.

Traps hit this round, both already known, both hit *again*:

* **BSD `grep` `\|` — recurrence number three.** `grep -n "fn a\|fn b" window.rs` printed nothing and read
  as "the code is gone". Use `grep -nE` / the Grep tool.
* **rustfmt reflow inside a flattened chain** — `|| self\n    .minimap_pointer_gesture` flattens to
  `self .minimap_pointer_gesture`, so `"self.minimap_pointer_gesture" in flat` fails. Same class as the §9.6
  note, now solved once and for all in `PY63E` by a `chain()` helper that collapses `" ."` → `"."`.
* **Two probe cases needed a second pass:** the forward-call anchor was missing `let within_item = ` and its
  trailing `;` (PROBE BUG: target not found), and `.is_some_and(|gesture| gesture.dragging)` occurs **twice**
  (PROBE BUG: anchor not unique) — fixed by anchoring on the three-line `|| self / .minimap_pointer_gesture /
  .is_some_and(…)` block.
* **Apostrophe closes the `bash -c '…'` body** — a comment saying `bar's` inside `PY63D` broke the whole
  script's syntax (`bash -n` caught it). Recurrence of the documented trap.

### 10.5 Gates

See the report: `PASS=825 FAIL=0` · `cargo fmt --all --check` exit 0 · clippy `-D warnings` exit 0 ·
`cargo test --workspace --locked` · probe `non-vacuous 59/59` · `cargo deny` **not-run** (not installed).

## 11. Fourth correction — a locked tab and read-only mode are different states (ADR-0077)

### 11.1 What the reader reported on the ADR-0076 build

> "у табов сейчас фон-редим цветной ставится фиолетовый лишь когда стоит режим read only — не верно, должны
> быть независимы эти стейты — заморозка таба и заморозка рид онли это разное"
>
> "уберем управление цветм фона у табов, вместо этого делаем такой пурпурным именно замочек иконку в табе,
> какой появляется когда таб заблокирован"

Not a bug — a **modelling error**, and one that passes every gate. Feature (c) had shipped a locked tab
wearing the header's read-only wash, gated on `read_only && locked`.

### 11.2 Why the coupling is wrong

Freezing a tab and switching the vault to read-only are facts about **different things**: a tab can be
frozen while the vault is writable, and the vault can be read-only with nothing locked. Compositing them
gave the worst of both — the purple meant two things at once, and because the gate needed *both* flags, a
locked tab looked ordinary whenever read-only was off, i.e. almost always. The signal was invisible exactly
when it mattered.

Second reason, independent of the modelling: a wash works on a **surface** (there is a ground underneath it
to leave visible), while a padlock is a 12 px **glyph** with nothing beneath it — 16 % of a violet over a tab
is a muddy grey with a hint of purple. The lock had to be carried by something that takes the hue at full
strength.

### 11.3 What changed

* `render_tabbar`: `.bg(if active { BG_TAB_ACTIVE } else { BG_TAB_INACTIVE })` — no `topbar_surface`, and
  `read_only` no longer appears anywhere in the function. `locked` still exists (it selects the padlock).
* The padlock: `icons::icon(icons::LOCK, 12.0, crate::ui::shell::locked_icon_color())` instead of
  `ICON_MUTED`.
* `shell.rs`: one hue literal — `LOCKED_VIOLET` (`#8250DF`) — with `READ_ONLY_TOPBAR_TINT` now derived as
  `Rgba { a: 0.16, ..LOCKED_VIOLET }`, and `locked_icon_color()` = `Hsla::from(LOCKED_VIOLET)`. The
  duplication is gone instead of being doubled.
* `render_topbar` untouched: the header still carries reading mode on its own three grounds.

Why not just drop the `read_only &&` and tint on `locked`? That would make a locked tab purple — the signal
the reader wants — but in the **read-only** colour, so the tab would say "the vault is read-only" while
meaning "this tab is pinned". Independence of *states* requires independence of *signals*.

### 11.4 Guard and probe changes

* **`PY63D` re-pinned and renamed** — it was called `Iteration 63 the file title and the tabs carry the
  read-only lock`, which asserted the coupling ADR-0077 removes. It is now `Iteration 63 the breadcrumb
  toggles reading mode and a locked tab wears the violet padlock`. New assertions: the tab ground is the
  plain token expression; `topbar_surface` must **not** appear in `render_tabbar`; `read_only` must **not**
  appear anywhere in `render_tabbar`; the padlock must be the violet call and **not** `ICON_MUTED`; the wash
  derives from `..LOCKED_VIOLET`; `locked_icon_color` is `Hsla::from(LOCKED_VIOLET)` and never
  `Hsla::from(READ_ONLY_TOPBAR_TINT)`; the header still calls `bar_surface(BG_TAB_BAR, read_only)`.
* Probe 61 → **66** cases (5 new over `PY63D`, 2 new over the bundling guard for ADR-0077).
* The bundling guard now requires `docs/adr/0077-…md`, its `ADR-0077` line in `README.md` and its
  `Supersedes:`.

Traps hit this round:

* **A comment defeats a `not in` assertion — again.** My own comment explaining the removed coupling said
  "`read_only && locked`", which made `"read_only" not in tabs` fail on the clean tree. The comment was
  reworded. This is the third recurrence; the rule is: a negation over a flattened function body scans the
  comments too.
* **rustfmt breaks the icon call onto five lines**, so the flattened anchor is
  `icons::icon( icons::LOCK, 12.0, crate::ui::shell::locked_icon_color(), )` with spaces after `(` — not
  the single-line form.
* **BSD `grep` `\|` — recurrence number four.** `grep -n "a\|b"` printed nothing; use `grep -nE`.
* **`Rgba { a: 0.16, ..LOCKED_VIOLET }`** compiles fine in a `const` (functional record update is allowed in
  const context), so the two purples can be one literal without a helper function.

### 11.5 Gates

See the report: `PASS=825 FAIL=0` · `cargo fmt --all --check` exit 0 · clippy `-D warnings` exit 0 ·
`cargo test --workspace --locked` 21 suites / 634 tests, 0 failed · probe `non-vacuous 66/66` ·
`cargo deny` **not-run** (not installed).
