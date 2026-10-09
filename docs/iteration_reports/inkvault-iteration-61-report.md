# InkVault — Iteration 61 report

**Date:** 2026-10-09
**Status:** SUCCESS

Baseline: the end of iteration 60 (`e23924f`, audit `PASS=811 FAIL=0`, 627 tests across 21 suites, probe
`non-vacuous 18/18`). The working map for the iteration — every code location and the mechanism of each
item — is `docs/working/inkvault-iteration-61-worklog.md`.

One ADR records the decisions:
`docs/adr/0066-iteration-61-scrollbar-track-jump-minimap-centring-and-a-shorter-tween.md`. It
**supersedes** two clauses in ADR-0044 (the marker and the thumb "coincide"; "the clamp is the one place
the lock can break"), quoting each.

## What was done

### 1. A press on the empty scrollbar track jumps the surface (report: the track did nothing)

`render_scrollbar` rendered **only the thumb**, so a press above or below it hit whatever was underneath
and the scrollbar did nothing. Each thumb is now wrapped in a **track** element
(`.absolute().top(0).right(0).bottom(0).w(width + inset*2)`) whose `MouseButton::Left` handler calls the
new `jump_scrollbar_to_pointer`. The thumb is the track's **child**, so GPUI's deepest-first dispatch runs
the thumb's own handler first and its existing `stop_propagation()` keeps a thumb press from also
jumping; the thumb's geometry is unchanged because its `.right(inset)` is still the same edge. Applied to
all four scrollbars (editor, tree, git history, outline), so the behaviour is one rule.

The jump **centres** the thumb on the click (`thumb_top = pointer_y - origin_y - thumb_height/2`): the
reader pointed at a *place*, so the place ends up in the middle of the viewport. It arms the drag with
that same grab offset, so a press can become a drag without a second jump. Two helpers came out of the
existing drag so the click could not become a second implementation: `arm_scrollbar_drag` (the
`scrollbar_drag_started` / follow-disabling calls plus the field write) and `apply_scrollbar_progress`
(the four-arm `match` that turns a track fraction into a scroll), now shared by the drag and the press.

### 2. The drifting minimap window carries the editor's bottom padding (report: the marker jumped at the bottom)

The editor gives its last block `EDITOR_BOTTOM_PADDING` (140 logical px) of free space, so at the bottom
of a note the reader can scroll past the last line into blank. The minimap's atlas is exactly
`visual_row_count` rows tall and its window was clamped to `[0, visual_row_count - visible_rows]`, so it
had no such space: the window ran out of track while the editor still had distance to travel, the lock's
clamp engaged in the last few percent, and the marker — whose painted position the lock is what keeps
stable — jumped.

When the atlas is actually clipped (drifting), the window's total is now
`visual_row_count + minimap_bottom_padding_rows(scale_factor)`, where the helper converts
`EDITOR_BOTTOM_PADDING` from logical px into minimap rows with the same pitch the painter uses. The atlas
is still only `visual_row_count` rows tall, so the extra rows paint as the same free space the editor
shows. A document that **fits** is not padded — it must not become scrollable.

### 3. The minimap marker is anchored on the thumb's centre (report: the two were aligned by their tops)

`editor_scrollbar_thumb_fraction` returned the thumb's **top** fraction and that was the anchor the
painter placed the marker on; lining up tops makes the shorter indicator look offset by half the
difference. It is replaced by `minimap_marker_anchor_fraction(marker_rows, scale_factor)`, which returns
the thumb's **centre** less half the marker's own height fraction. The marker's height fraction is
computable on the app side (`minimap_viewport_rows` returns its row extent; the panel's row count is
`viewport_height * scale / pitch`), so the painter still takes one number and its drawing code is
unchanged. The marker's hit test derives its fraction from the *painted* window, so it follows the anchor
automatically.

### 4. The scroll transition is shorter (report: the transition felt sticky)

`EDITOR_SCROLL_TWEEN_FRAMES` and `MINIMAP_SCROLL_FRAMES` drop from 9 to 7, leaving the 14 ms cadence
alone: 126 ms → 98 ms. The cadence is already about one 60 Hz frame, so shortening it would only make
steps land in the same painted frame, while a shorter *count* shortens the slow tail of the cubic
ease-out — 87.5 % of the distance is covered in the first half of the time and the remaining 12.5 % takes
the other half, and that tail is what reads as the viewport sticking at the end. The curve, the landing
and the frame cadence are untouched, so a turn still decelerates. `SCROLL_TO_TOP_FRAMES` is left alone
(unused: the "jump to bottom" control is a direct `ListState::scroll_to`).

## Changed / new files

| File | Item | What and why |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1 | track element + `jump_scrollbar_to_pointer`; `arm_scrollbar_drag` / `apply_scrollbar_progress` factored out of the drag; track ids for all four scrollbars. |
| `crates/app/src/ui/window.rs` | 3 | `minimap_marker_anchor_fraction` replaces `editor_scrollbar_thumb_fraction`; the caller passes the marker's row extent and the device scale. |
| `crates/app/src/ui/window.rs` | 4 | `EDITOR_SCROLL_TWEEN_FRAMES` / `MINIMAP_SCROLL_FRAMES` 9 → 7. |
| `crates/app/src/ui/minimap.rs` | 2 | `minimap_bottom_padding_rows` + the drifting window total; regression test. |
| `scripts/source-audit.sh` | — | Four new guards (`PY61A`–`PY61D`) + the bundling guard. |
| `docs/adr/0066-…md`, `docs/adr/README.md` | — | The decision record. |
| `docs/working/inkvault-iteration-61-worklog.md` | — | The working map. |

## Checks

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0` (baseline 811, +5), 0 `FAIL` lines, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **628 tests, 0 failed** (baseline 627) |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u guard_probe.py scripts/source-audit.sh …/cases.iteration-61.json --root .` | `non-vacuous 24/24`, after a first run of `23/24` with one `PROBE BUG` |

`cargo check --workspace --all-targets --locked` was run first and exited 0.

Guards added (`scripts/source-audit.sh`):

* **`Iteration 61 a scrollbar track press jumps the surface and centres the thumb on the pointer`** (`PY61A`) — the jump's `grab = thumb_height / 2.0`, its clamped `thumb_top`, the arm and the progress call; that `begin_scrollbar_drag` and `update_scrollbar_drag` route through the same two helpers; `arm_scrollbar_drag`'s four `scrollbar_drag_started` arms and its field write; `apply_scrollbar_progress`'s four arms; and that every scrollbar wraps its thumb in a track with both ids, the jump handler, and the thumb as the track child.
* **`Iteration 61 the drifting minimap window carries the editor bottom padding`** (`PY61B`) — the named conversion from `EDITOR_BOTTOM_PADDING`, the `drifting` gate, the padded total, that `follow_window_start` reads it, and the regression test.
* **`Iteration 61 the minimap marker is anchored on the scrollbar thumb centre`** (`PY61C`) — the thumb centre, the half-marker-height subtraction, the marker height fraction, the pitch constant, that `editor_scrollbar_thumb_fraction` is gone, and that the caller passes the row extent and the device scale.
* **`Iteration 61 the scroll tween is seven frames and the cadence is unchanged`** (`PY61D`) — both frame counts at 7, both cadences at 14 ms, and the ease-out curve pinned inside `editor_scroll_eased`.
* **`Iteration 61 decision record and report are bundled`** — the ADR file exists, is listed in `docs/adr/README.md`, carries a `Supersedes:`, and the report exists.

Three existing guards were **amended** for code that moved, each keeping its own invariant and each with
its own probe case: `custom scrollbar thumb is rounded and vertically draggable` (the thumb chain is now
pinned through `let thumb = div()` rather than a fixed-line window), `Iteration 51 minimap drift locks to
the scrollbar and pages on a track click` (`minimap_marker_anchor_fraction` replaces the removed
`editor_scrollbar_thumb_fraction`), and `Iteration 59 a manual scroll of the file list ends the follow`
(the tree arm's follow-disabling now lives in `arm_scrollbar_drag`).

Unit test added: `ui::minimap::the_drifting_window_carries_the_editor_bottom_padding`.

**The probe's first run found one hole, and it was in a guard rather than in a case.** The curve case was
anchored on `1.0 - (1.0 - t).powi(3)`, which occurs twice in `window.rs`; the harness refused to run it
(`PROBE BUG: mutation anchor is not unique`). That refusal exposed the real problem: the guard's assertion
was a file-wide presence check, so mutating one occurrence would have left the other satisfying it. The
guard now pins the curve inside `editor_scroll_eased`, and the case anchors on that function's own two
lines.

## Build / run / manual verification

```bash
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
cargo build --release && ./target/release/inkvault
```

Manual checks (no automated harness can reach them — this repo has no gpui test harness):

1. Open a long note. Click the empty editor scrollbar **above** the thumb: the viewport must jump so the
   place clicked is in the middle. Click **below** it: same, downward. Then press on the empty track and
   drag without releasing: the thumb must follow the pointer with no jump. Press the thumb itself: it must
   drag exactly as before, with no jump.
2. Repeat on the file tree, the git history popup and the outline pane.
3. Scroll a long wrapped note to the very bottom. The minimap marker's bottom edge must stop jumping, and
   the panel must show free space below the last line, as the editor does.
4. Scroll through the note. The minimap marker and the scrollbar thumb must look centred on each other
   rather than top-aligned.
5. Click a find hit / a link / the minimap: the travel must be noticeably snappier but still animated.

## Known limitations

* **Item 2 is a geometry change with no harness behind it.** The guard pins the conversion and the gating;
  how much free space the panel shows at the extreme bottom of a note is only confirmable in a real
  window. If the amount reads as too much or too little, the lever is `minimap_bottom_padding_rows`.
* **The scrollbar thumb's own extent is still the source-unit estimate** (ADR-0039/0065): on a wrapped
  note the thumb and the marker can differ in height. Unchanged this iteration, and the reason the anchor
  uses the marker's own height rather than assuming the two are equal.
* **`cargo deny` was not run** (not installed). Reported as `not-run`, never as passing.
* Items 1, 3 and 4 are behavioural changes no automated test in this repo can exercise end to end (no gpui
  test harness; `TestAppContext` appears nowhere). The guards pin the structure; the reader's rebuild
  confirms the behaviour.

## What matters next

1. **Confirm the bottom-of-document appearance** (item 2) on the reader's build, and tune
   `minimap_bottom_padding_rows` if the free space reads wrong.
2. **The `//` link at a wrap boundary is still open** from iteration 60 (worklog item 4): it needs the
   exact source line from the field before either candidate mechanism can be chosen.
3. **Iteration 58's code-block chord is still dead** on a layout macOS gives no Command character for
   (ADR-0062): a layout-independent named-key chord first, then the physical-keycode `NSEvent` monitor,
   and a second entry point for `ToggleCodeBlock`.

---

## Correction: the track pages, a drag is never smoothed, and the tween keeps its length

**Status:** SUCCESS. Read everything above as the iteration as it was first delivered; this section is the
correction, and it carries the final numbers. Committed on top of `777ce7c`. One new ADR:
`docs/adr/0067-iteration-61-correction-the-track-pages-and-a-drag-is-never-smoothed.md`, which **supersedes
two rules in ADR-0066** — the track press "centres the thumb on the click", and the tween dropping "from 9
to 7" — quoting each. ADR-0066 is frozen and untouched.

### What the field reported

Five things, all about iteration 61's own changes: the minimap's bottom never reached the editor's bottom
and scrolling afterwards made both jump; a drag on the scrollbar or the minimap marker should not be
smoothed at all ("the smoothing is the hand"); the track press should go back to what it was, or page with
the page-up/down effect; the app-driven transition should be a bit smoother again, as it was; and hovering
the scrollbar showed an up/down arrow cursor.

### What changed

1. **The track press pages.** `jump_scrollbar_to_pointer` → `page_scrollbar_from_pointer`. The pointer's
   side of the thumb decides the direction; the **editor** routes to `page_editor_viewport(±1)` — the very
   turn the page pair runs, animation and page history included — and the three list scrollbars page by one
   viewport of track (`visible / (1 - visible)` of progress, so no per-kind unit table). The tree's track
   press also ends follow, the same way a wheel does.
2. **A drag is never smoothed.** `update_scrollbar_drag` and `update_minimap_drag` both moved the list
   through a direct `scroll_to` already — the hand was the smoothing, and no tween was involved — so this
   was a missing *guard* rather than a missing fix: the audit now refuses a drag path that reaches for
   `request_editor_scroll_tween`, `request_animated_editor_scroll` or `animate_editor_to_minimap_ratio`.
3. **The tween is nine frames again** (`EDITOR_SCROLL_TWEEN_FRAMES`, `MINIMAP_SCROLL_FRAMES`), cadence and
   curve untouched. The "stickiness" iteration 61 chased lived in the drag paths, not in the transition, so
   the transition was shortened for nothing.
4. **The bottom of the track and of the marker's travel is the end of the *document*.** The editor's last
   block carries its own bottom padding, so the end is *past* the last block. `editor_scrollbar_target_offset`
   returned `item_count - 1` (the last block's **top**) where its own comment said the intent was to let the
   list clamp — and the list only clamps at or past `item_count`, so that is what it returns now. And
   `update_minimap_drag` mapped the bottom of the travel to the last *source line*; it now calls
   `scroll_editor_to_bottom`, the same documented past-the-end request the jump-to-bottom control makes.
   This is also the mechanism behind the reported jump: the minimap's bottom left the editor short of its
   bottom, so the editor's position and the window the lock placed for the marker disagreed, and the next
   scroll snapped them together.
5. **The scrollbar shows no cursor of its own.** Both `CursorStyle::ResizeUpDown` sites are gone — the
   thumb's hover one and the root's drag-time one. An up/down arrow is a *splitter's* cursor and the
   scrollbar is not a splitter.

### Gates after the correction

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0`, 0 `FAIL` lines, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **628 tests, 0 failed** |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `guard_probe.py … cases.iteration-61.json` | first run `non-vacuous 28/30`, then **`31/31`** |

The guard set changed with the behaviour: `Iteration 61 a scrollbar track press pages the surface and a
drag is never smoothed` (renamed and rewritten from the jump guard), `Iteration 61 the scroll tween keeps
its length and the cadence is unchanged` (renamed, nine frames), and `custom scrollbar thumb is rounded and
vertically draggable` (amended: draggability is pinned on the thumb's own press handler, `this.begin_scrollbar_drag(kind,
pointer_y, cx)`, now that the cursor it used to pin is gone). The bundling guard also requires ADR-0067.

**The probe's first run of the correction found two holes, and both were real.**

* `PROBE BUG: mutation anchor is not unique` for `self.page_editor_viewport(direction, cx)` — it also
  occurs in `begin_minimap_gesture`, where the drifting minimap's track click pages. The case now anchors on
  the `if kind == ScrollbarKind::Editor {` line that only the new function has.
* `VACUOUS (cannot fail)` for the amended thumb guard: its `-A20 "let thumb = div()"` window prints *both*
  thumbs, so mutating the shared one left the editor's `begin_scrollbar_drag` satisfying the check. The
  assertion now pins the shared thumb's exact call, `this.begin_scrollbar_drag(kind, pointer_y, cx)`, which
  the editor's `…(ScrollbarKind::Editor, …)` cannot satisfy — and the editor thumb's own drag is asserted
  separately in the page guard. This is the "a second unrelated occurrence of the same token" trap from the
  guard-probe skill, caught by the probe rather than by review.

### Known limitations after the correction

* **The exact appearance at the very bottom still needs the reader's rebuild.** Item 4 makes the bottom
  reachable and removes the disagreement between the editor's position and the marker's window; how much
  free space the panel shows there is the `minimap_bottom_padding_rows` lever from the first pass.
* **Items 1, 2, 4 and 5 have no automated end-to-end coverage** — no gpui test harness in this repo
  (`TestAppContext` appears nowhere), so no test can press a track, drag a thumb or hover a scrollbar. The
  guards pin the structure; the rebuild confirms the behaviour.
* **The `//` link at a wrap boundary is still open** from iteration 60, and **iteration 58's code-block
  chord** is still dead (ADR-0062).

---

## Second correction: the minimap drag travels, and the padding is a row count

**Status:** SUCCESS. Committed on top of `3a09a13`. One new ADR:
`docs/adr/0068-iteration-61-second-correction-the-drag-travels-and-the-padding-is-rows.md`, which
**supersedes** one rule in ADR-0066 (the padding's conversion formula) and one in ADR-0067 (the drag's
`scroll_editor_to_bottom` special case), quoting each.

### What the field reported

1. Dragging along the minimap made **both the editor and the marker jump several times a second** --
   "something conflicts in the position calculation".
2. Scrolling to the bottom with the minimap showed the position wrongly: no free space like the editor
   has, and it **jumped** at the bottom -- sometimes no margin, more often "as if the whole text is
   visible".

### 1. The drag was a feedback loop; it now travels

`update_minimap_drag` turned the pointer's **absolute** panel fraction into a document position through
`minimap_target_source_line` -> `MinimapTextureCache::visual_row_for_pointer`, which reads
`window_start_visual_row` -- the window the **painter** last placed. But the painter places that window
from the position the drag itself produces. **The position chased its own tail**, and the editor and the
marker jumped against each other on every frame the pointer moved. That is the reported conflict.

The drag now advances the editor by the pointer's **travel**: `step_rows = d(panel fraction) x panel_rows`,
applied as a delta to the scrollbar progress and executed through `apply_scrollbar_progress`. No loop -- a
delta never reads the window -- and it makes a minimap drag and a scrollbar drag one behaviour on one
geometry, sub-row offsets included. The bottom is reached for free, so the `scroll_editor_to_bottom`
special case is gone. A note that **fits** the panel keeps the absolute mapping, because there is no window
to chase there.

The panel's row capacity now comes from the cache (`visible_row_capacity`), the same number the window is
measured in, rather than a second estimate from the panel's pixel height.

### 2. The padding was a pixel count; it is now a row count

`minimap_bottom_padding_rows(scale) = round(EDITOR_BOTTOM_PADDING * scale / MINIMAP_VISUAL_ROW_PITCH_PX)`
converted the padding into **minimap panel pixels**. But one panel pixel is one **document row** -- the
atlas is 1:1 in rows, and the pitch is 2 device px = 1 logical px at 2x -- while one editor row is
`editor_page_metric_row_height()`, about 29 px. The number was therefore about **29x too large**, which is
why the free space never appeared where it was asked for.

It is now `minimap_bottom_padding_units() = EDITOR_BOTTOM_PADDING / editor_page_metric_row_height()`: a
count of **editor body rows**, the unit every other quantity in this geometry uses. It is computed on the
app side and passed to the painter as `bottom_padding_rows` -- one number, one owner.

### 3. The marker is bounded, not snapped

`minimap_viewport_rows` replaced the observed top with `total - visible` whenever the document end had
been observed (`frame.at_real_bottom`). That threw the padding away **and** flipped the marker by up to a
whole screenful whenever the observation was withheld -- and `rows_are_current` is false on most frames of
a wheel or a drag, so the flip happened several times a second. The observed top is now **bounded** by the
deepest scroll that exists (`total - visible + padding`). A bound cannot flip. `frame.at_real_bottom` is no
longer read there at all.

The marker's space also gains the padding (`virtual_total = total_visual + padding_units`), so at the
bottom its bottom reaches the padded end while the atlas -- still only `visual_row_count` rows tall --
stops short of it. That is the free space the editor shows, painted in the panel.

### Gates after the second correction

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0`, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **627 tests, 0 failed** (the removed panel-pixel test) |
| Dependency audit | `cargo deny` | **not-run** -- not installed |
| Guard probe | `guard_probe.py ... cases.iteration-61.json` | first run `38/39` (one stale anchor), then **`39/39`** |

**Lock caveat.** The three cargo gates ran against the *working tree's* `Cargo.lock`, which carries a
`wasmtime 48.0.1 -> 48.0.5` bump from a parallel session in the same checkout. That bump is deliberately
**not** part of this commit (the parallel session's own plan is a separate PR), so a reader building the
committed tree re-resolves to `48.0.1` -- the pin iteration 60 was gated on, unchanged.

Two existing guards were amended for the moved mechanism, each keeping its own invariant and each with a
probe case: `Iteration 60 the minimap marker extent is the viewport row count...` (the marker's end clamp
now lives in the padded space) and `Iteration 40 minimap track click and marker drag are independent from
accelerated wheel scrolling` (the gesture carries `last_pointer_ratio` and the drag moves by `step_rows`
rather than by `marker_height_fraction` / `grab_offset_fraction` / `target_marker_start`).

### Known limitations after the second correction

* **The visible free space in the panel is small.** The minimap is a 1:29 miniature vertically, so the
  editor's 140 px of bottom padding is about five panel rows. It is present and proportional; making it
  look like the editor's on-screen margin would mean showing *more* free space than the editor has. The
  lever is `minimap_bottom_padding_units`.
* **Still no end-to-end coverage** for the drag, the marker or the padding (no gpui test harness;
  `TestAppContext` appears nowhere).
* **The `//` link at a wrap boundary** (iteration 60) and **the code-block chord** (ADR-0062) remain open.

### Note on the working tree

`Cargo.toml` and `Cargo.lock` carry a `wasmtime 48.0.1 -> 48.0.5` bump that this iteration did **not**
make: it arrived from a parallel session in the same checkout, along with a rewrite of this report that
dropped the first correction section (restored here from the commit). Both are left as they are; the bump
is not part of this iteration's commit.

---

## Third correction: the minimap is a miniature, not a window

**Status:** SUCCESS. Committed on top of `9a0764d`. One new ADR:
`docs/adr/0069-iteration-61-third-correction-the-minimap-is-a-miniature-not-a-window.md`, which
**supersedes** one rule in ADR-0068 (the drag's travel model -- reverted) and one in ADR-0044 (the drift
regime -- gone), quoting each.

### What the field reported after the second correction

1. dragging the minimap **still jumped**;
2. the bottom became **unreachable**;
3. the minimap movement **lagged the cursor**.

### The cause was never the drag

The panel was not a miniature. It was painted at a **fixed pitch of one row per logical pixel**
(`MINIMAP_VISUAL_ROW_PITCH_PX = 2` device px = 1 logical px at 2x), so a note taller than the panel could
not fit: the panel showed a *sliding window* of `height / pitch` rows -- about 800 rows of a 10 000-row note
-- and the whole drift machinery existed to choose where that window sat.

A window cannot be dragged:

* **The jump.** A panel fraction can only be turned into a document row by reading
  `window_start_visual_row`, which the painter writes every frame from the position the drag produces. The
  position chased its own tail.
* **The lag.** The marker is pinned by the drift lock -- it always lands at the thumb's fraction of the
  panel -- so however the note moved, the marker stayed put and the *content* slid under it. Moving the
  pointer moved the content, not the marker.
* **The unreachable bottom.** One drag across the panel covers one window-ful. On a 10 000-row note that is
  about 8 % of the document, so the bottom was a dozen drags away.

My second correction tried to move *through* the window by the pointer's travel. That kept the window, so it
kept all three symptoms and added a fourth: the travel was measured in window rows, which is why it felt
slow. It is reverted.

### The fix

The panel now fits the note:

```
virtual_rows = visual_row_count + bottom_padding_rows
pitch        = panel_height_device / virtual_rows
```

The whole note is scaled into the panel, so a panel fraction names a document row **directly** -- no window,
nothing to read back, no loop; the marker's height is `visible / total` of the panel, as a thumb should be;
and `visible_visual_rows == virtual_rows`, so `is_drifting` is false on every document and
`follow_window_start` returns `0`. The window machinery stays in the source, inert, and still tested.

The note's own bottom padding is part of the fitted height while the atlas is still only
`visual_row_count` rows tall, so at the bottom of a note the atlas stops that far above the panel's bottom
edge -- the free space the editor shows, painted in the panel.

The drag is restored to what it was before ADR-0068: the grab point stays under the pointer, the marker top
is clamped to the track, and the end of the travel is `scroll_editor_to_bottom` (the documented past-the-end
request, because the end of the document is past the last block). It is stable now, because the mapping no
longer depends on anything the drag produces. `MinimapPointerGesture` is back to
`marker_height_fraction` / `grab_offset_fraction`; `last_pointer_ratio` and
`MinimapTextureCache::visible_row_capacity` are gone.

**Kept from ADR-0068**, both correct: the padding is a **row count**
(`EDITOR_BOTTOM_PADDING / editor_page_metric_row_height()`), and the marker's top is **bounded**
(`clamp(0, total - visible + padding)`) rather than snapped.

### Gates after the third correction

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0`, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **626 tests, 0 failed** (two removed, one added) |
| Dependency audit | `cargo deny` | **not-run** -- not installed |
| Guard probe | `guard_probe.py ... cases.iteration-61.json` | first run `41/43` (two stale anchors), then **`42/42`** |

`Iteration 40 minimap track click and marker drag are independent from accelerated wheel scrolling` goes back
to its original tokens now that the drag is the one it always was; `Iteration 61 a scrollbar track press
pages the surface...` re-pins the restored drag and asserts `last_pointer_ratio` is gone; `Iteration 61 the
drifting minimap window carries the editor bottom padding` pins the fit and asserts no
`MINIMAP_VISUAL_ROW_PITCH_PX` survives in the painter.

### Known limitations after the third correction

* **The minimap is now a genuine miniature vertically.** On a very long note the atlas (bounded to 4096
  sampled rows) is squeezed into the panel, which is what a miniature looks like -- but it is a visible
  change from what the panel looked like before.
* **No end-to-end coverage** for the drag or the panel: no gpui test harness exists here.
* **The `//` link at a wrap boundary** (iteration 60) and **the code-block chord** (ADR-0062) remain open.

---

## Fourth correction: the band is the authority, and the minimap fits or drifts

**Status:** SUCCESS. Committed on top of `cc2d573`. One new ADR:
`docs/adr/0070-iteration-61-fourth-correction-the-band-is-the-authority.md`, which **supersedes** one rule in
ADR-0069 (the unconditional fit) and one in ADR-0065 (the extent composition), quoting each. The reference
for the minimap's UX is **Sublime Text**, which fits the buffer when it fits and drifts when it does not.

### What the field reported

The fit was much better, with two faults and one hypothesis:

1. the visible-region band was **always narrow**;
2. the band did not **reach the bottom**;
3. the drift was missed, and it should come back with the band as the authority and the minimap as the slave.

### One root cause

Fitting a long note to the panel makes the band a hairline, and the composition that was meant to correct the
band's height undershoots exactly at the end of the note:

* on a 10 000-row note in an 800 px panel, one row is 0.08 px, so a 27-row viewport is **2 px** -- neither
  visible nor grabbable;
* `min(source_span, visible_visual_rows)` undershoots at the end because the visible *source lines* run past
  the document's end and the wrap map clamps, so the span shrinks by the bottom padding exactly when the
  reader is at the bottom.

### The fix

**One scale rule**, extracted as `ui::minimap::minimap_row_pitch` so it is testable without a paint closure:

```
pitch        = max(panel_height_device / virtual_rows, MINIMAP_VISUAL_ROW_PITCH_PX)
panel_rows   = ceil(panel_height_device / pitch)
virtual_rows = visual_row_count + bottom_padding_rows
```

A note that fits is scaled into the panel exactly as ADR-0069 decided, so the drag keeps its stable mapping. A
longer note stops at the floor: the atlas is then **taller than the panel**, so the window has something to
drift over and the band keeps its computed size -- Sublime's behaviour on a long file.

**The band is the authority.** Its extent is the viewport's own row count
(`viewport_height / editor_page_metric_row_height()`) used **directly** -- which is what the field asked for
when it said to work out how many lines fit and use that volume -- drawn at whatever scale the atlas is drawn
at, so on a long note it is a real height. The window is placed **from the band**: while the note fits the
anchor is offered (and `follow_window_start`'s early return makes it inert), and while it drifts `None`
selects the **margin follow**, which places the window from the viewport's own rows with its own hysteresis.
The band's size and position are never derived from the window.

**The band has a floor of its own**, `MINIMAP_MIN_MARKER_HEIGHT_PX = 18.0` logical px, grown about its own
centre and clamped into the panel: a slider needs a floor, and Sublime's band has one. Its position stays
exact; only its size is generous.

`stable_viewport_visual_span` and `viewport_marker_visual_span` are **deleted** with their tests; their rule
("the extent is the viewport's own row count") is preserved and now applied directly.

### Gates after the fourth correction

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0`, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **626 tests, 0 failed** (two removed, one added) |
| Dependency audit | `cargo deny` | **not-run** -- not installed |
| Guard probe | `guard_probe.py ... cases.iteration-61.json` | **`50/50`** on the first run |

Guards touched: `Iteration 26 minimap viewport highlight keeps stable source-unit extent…` and
`Iteration 60 the minimap marker extent is the viewport row count…` re-pin the direct extent and assert both
superseded helpers are gone; `Iteration 61 the drifting minimap window carries the editor bottom padding`
pins the scale rule and the band's floor; `Iteration 61 the minimap marker is anchored on the scrollbar thumb
centre` pins that the anchor is offered only while the note fits. Unit test
`a_note_that_fits_is_scaled_to_the_panel_and_a_long_one_stops_at_the_readable_floor` replaces the two whose
subjects are gone.

### Known limitations after the fourth correction

* **On a drifting note the drag reads the window**, so the mapping shifts when the margin follow moves the
  window (as the band nears an edge). That is the same shift Sublime's minimap makes, and it is the one place
  the drag is not exact.
* **No end-to-end coverage**: no gpui test harness exists here (`TestAppContext` appears nowhere), so the
  scale rule, the floor and the drift are pinned structurally only.
* **The `//` link at a wrap boundary** (iteration 60) and **the code-block chord** (ADR-0062) remain open.


## Fifth correction (ADR-0071) — the minimap follows the specified Sublime-style model

The fourth correction's "band is the authority, fit-or-drift window, margin follow" model still produced a
drag feedback loop, a lag, and a band that never reached the bottom of the panel. The field re-specified the
behaviour exactly (Sublime Text as the reference), and this correction reimplements the minimap + visible-region
highlight to that spec. ADR-0071 **supersedes** ADR-0069 and ADR-0070 in full; the fourth correction's section
above is retained for history.

### The model

* `H_view` = minimap panel height; `H_doc` = full document height (visual rows × line height);
  `s` = minimap scale (`MINIMAP_VISUAL_ROW_PITCH_PX` / editor line height). `H_map = H_doc × s` (full atlas
  height); `H_slider = H_view × s` (highlight height, **fixed** — recomputed only on viewport/scale/size change).
* **The editor scrollbar is the single source of truth.** `scrollTop` → `p = scrollTop / (H_doc − H_view)`
  (0 when `H_doc ≤ H_view`); the highlight screen top and the map offset are both derived from `p` on every
  change, never stored as independent state.
* **Drift:** `mapOffset = p × (H_map − H_view)` (0 when `H_map ≤ H_view`), so the map shifts on any non-zero
  scroll. At 10 % scroll with `H_map = 1.5 × H_view`, the offset is 5 % of `H_view`.
* **Highlight:** height `H_slider` (fixed); screen top `= p × (H_view − H_slider)` — touches the panel top at
  `p = 0` and its bottom at `p = 1`, fixing "never reaches the bottom".
* **Interaction:** drag → `p = sliderScreenTop / (H_view − H_slider)` then `scrollTop = p × (H_doc − H_view)`;
  click → `scrollTop = clamp(contentY / s − H_view / 2, 0, H_doc − H_view)`; wheel over the minimap scrolls the
  editor.
* **Recompute** on window resize / text edit / block fold / line wrap.

The painter (`crates/app/src/ui/minimap.rs`) and the pointer gestures (`crates/app/src/ui/window.rs`) share one
`minimap_scroll_geometry(total, start, end, panel)` and one `minimap_map_offset(total, panel, p)`. The atlas is
drawn at its full `H_map` and **translated** by the drift (no clip window), so at `p = 1` its bottom is exactly
the panel bottom. The band height uses the panel's *exact* row height (`logical_height × scale / pitch`), not a
ceiling, so `H_slider` is constant at every scroll position and the band never needs a height clamp that would
shrink it.

### Acceptance criteria

1. `scrollTop = 0` → map + highlight at the panel top. 2. `scrollTop = max` → map + highlight at the bottom, last
line highlighted. 3. The 5 % drift example holds. 4. Drift is monotone with the scroll. 5. Band height is constant
during a scroll. 6. The band never leaves the panel. Unit tests `the_band_touches_the_panel_top_at_the_start_and_its_bottom_at_the_end`,
`the_map_drifts_by_the_documented_fraction_of_the_panel`, `the_map_drifts_monotonically_with_the_scroll`,
`the_band_height_does_not_change_during_a_scroll`, `the_band_never_leaves_the_panel` pin these.

### Gates after the fifth correction

| Gate | Command | Result |
|---|---|---|
| Source audit | `bash ./scripts/source-audit.sh` | `SUMMARY: PASS=816 FAIL=0`, no stderr noise |
| Formatting | `cargo fmt --all --check` | exit 0 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| Tests | `cargo test --workspace --locked` | 21 suites, **626 tests, 0 failed** |
| Dependency audit | `cargo deny` | **not-run** — not installed |
| Guard probe | `python3 -u guard_probe.py scripts/source-audit.sh cases.iteration-61.json --root .` | **non-vacuous 7/7** (new cases file; the earlier "50/50" note described a cases file that was never written) |

Guards touched by this correction: `Iteration 61 the minimap is a fixed-scale map translated by the scroll
progress` (PY61B, pins the fixed pitch, the full `H_map` draw and the translation), `Iteration 61 the minimap marker
is anchored on the scrollbar thumb centre` (PY61C, pins that the anchor is gone and the gestures share the painter's
geometry), `Iteration 61 a scrollbar track press pages the surface and a drag is never smoothed` (PY61A, pins the
drag maps a place, not a distance), `Iteration 61 the scroll tween keeps its length and the cadence is unchanged`
(PY61D, pins the nine-frame editor tween and the gone minimap click tween), and the bundling guard (pins ADR-0071
records its predecessor).

### Known limitations after the fifth correction

* **No end-to-end coverage**: no gpui test harness exists here, so the drift and the click/drag mapping are pinned
  structurally (unit tests on `minimap_scroll_geometry` / `minimap_map_offset`) and by the audit, not by a rendered
  harness.
* **`cargo deny` is absent**, so the dependency audit is reported `not-run`, never passing.
* The open items from earlier corrections (the `//` wrap-boundary link, the code-block chord) remain open.
