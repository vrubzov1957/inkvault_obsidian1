# Iteration 80 — worklog

Nine reports. Two are structural (the find/replace bar becomes a bottom panel; the font filter
becomes a real text field), the rest are local. The thread through them is the same one iteration 79
named: **a control that is drawn rather than implemented**, and **a constant that stands where a
theme role belongs**.

## 1. Reports, as given

1. The font filter in Settings is bad: the placeholder shifts the caret, the caret is not where the
   text is, it does not blink, and Cmd+C/V/A do nothing. Take the principle from the file/chapter
   filters and implement the field properly.
2. Keep the red and blue "difference" underlines in the colour themes — adjust the themes rather
   than remove the distinction (and check nothing else breaks).
3. Autocorrect works after a wrap, including capitalisation — but pressing Enter at the end of a word
   in a bullet does not correct that word.
4. Three separate visibility groups: (a) the name filters in the tree, the flat list and the outline
   headings (Code mode already hides the file list's); (b) the lower sidebar rows — create file,
   sort — and the right pane toggle; (c) the bottom status bar (character counter, the sidebar
   toggles). Improve what exists, add what does not. **The font-picker filter is never hidden.**
5. Rename no longer rolls back to the old name, but the file list shows the `.md` extension for a
   fraction of a second.
6. The TTS highlight is always yellow; the selection colour is themeable. Make the TTS highlight
   themeable too, and decide whether the active spoken row and the whole spoken block are one colour
   or two.
7. The TTS plugin player should open from a keyboard shortcut.
8. The in-file find is a floating popup at the top right; it should be a Sublime-style bottom panel
   above the status bar that pushes the whole content area (sidebars included) up.
9. The bottom padding at the end of the document is too large — visually misleading and it distorts
   the scrollbar's progress. Choose the right value for every subsystem that measures it.

## 2. Reconnaissance

### 2.1 The filters are one control, spelled four ways (item 1)

`crates/app/src/ui/filter_field.rs` is the control: `FilterField` carries the query, the caret in
UTF-16, a selection and its direction, and `FilterTarget` (Sidebar, Outline, GitChanges,
ReadAloudProxy) spells the four places it appears — ids, placeholder, slot index, text size. The
window routes platform input through `active_filter_target()`, and `render_filter_field` paints the
text as **two `StyledText` halves split at the caret** with the selection highlighted in the half it
falls in, and a caret `▏` drawn between them only while `self.caret_visible` says so.

The font filter is none of that. `render_font_filter_field` builds a single label whose text is
`self.font_filter` **or the placeholder**, appends `▏` unconditionally when focused, and
`handle_font_filter_key` swallows every keystroke carrying a platform/control/alt modifier. So:

* the placeholder is *text*, and the caret is drawn after it — the caret is not at the start;
* there is no caret offset at all, so the caret is always at the end of the string;
* no selection, hence no Cmd+A/C/V and no word or drag selection;
* the caret never blinks, because it is not `caret_visible`.

The fix is to make the font picker a fifth `FilterTarget` and delete the bespoke field.

### 2.2 The band paints a constant (item 6)

`crates/app/src/ui/window/editor_render.rs:1135` paints the spoken row with
`READ_ALOUD_LINE_BG.rgba()`. The theme already has `read_aloud.line_background`
(`ThemeColorRole::ReadAloudLineBackground`, `ui/shell.rs:80`) and nothing reads it. So the role
exists and the painter ignores it — the same shape as iteration 79's "computed in one place, read
from another that lags it".

The band is **one visual row**, resolved from the shaped layout (`spoken_row_extent`) because the
wrap points do not exist before shaping. There is no second, block-wide highlight in the code today.

### 2.3 The `.md` comes from the preview's label (item 5)

`PendingRenamePreview` carries both `label` (the full file name) and `stem`. The note header already
draws `preview.stem`; the tree row and the flat row draw `preview.label`, while the committed row
draws `file_stem()` for Markdown. So for one or two frames a Markdown row shows `note.md` and then
`note`.

### 2.4 Three of item 4's five groups already exist as shell rows

`ShellKey` has 18 rows, including `SidebarFilter`, `SidebarActions`, `RightPane`, `StatusBar` and
`StatusReadouts`. What does not exist is a row for the **outline's** heading filter (it is the right
pane's own field) and any explicit statement that the font-picker filter is exempt.

### 2.5 The find bar is already a module (item 8)

`crates/app/src/ui/window/find.rs` (1 553 lines) owns the query, the replacement, the options, the
match set, the steppers and the rendering. What it does not own is *where it sits*: it is composed
as an overlay. The redesign is therefore a layout change plus the row template, not a rewrite of the
find engine.

## 3. Plan

| Item | Approach | Risk |
|---|---|---|
| 1 | `FilterTarget::FontPicker` + `font_picker_filter: FilterField`; delete the bespoke renderer and key handler | Medium — the settings panel must keep focus semantics |
| 2 | Restore `error`/`info` in the four new families; assert the hue distance in a test | Low |
| 3 | Find the Enter path and run the same pass the space key runs | Medium |
| 4 | Two new shell rows (outline filter, and nothing for the font filter by design); audit the existing five | Low |
| 5 | Use `stem` for Markdown rows in tree and flat | Low |
| 6 | Paint the band from the theme role; one role, documented | Low |
| 7 | Register a keystroke where the other global shortcuts live | Low |
| 8 | Move the bar out of the overlay layer into the shell column, above the status bar | High |
| 9 | One constant for the end padding, used by paint, reveal and minimap | Medium |

## 4. Progress log

| Step | State |
|---|---|
| Reconnaissance | done |
| Item 1 | done — the field is the shared `FilterField` with the workspace's own geometry: zero-width caret between two text halves, painted selection, blink loop, platform chords (Cmd+A/C/X/V), arrows with Shift, Home/End, Backspace/Delete, click-to-place caret, double-click word, triple-click all, drag selection driven from the window, and a clear control. The recon's "make it a fifth `FilterTarget`" was **withdrawn during implementation**: a variant there would have given `index()` a slot past the end of the workspace's per-field arrays (sized from `ALL`) and a match arm in `filter_field()` for a field the workspace never paints. The Settings window keeps its own field, its own placeholder const and its own text-size const (`FONT_FILTER_TEXT_SIZE`), read by both the painter and the point-to-offset arithmetic. `FilterTarget::ALL`'s doc now states why the picker is absent. |
| Item 2 | done — `error`/`info`/`warning`/`success` stated in every family (Simplenote restored to colour); two loader tests pin red-greater-than and blue-greater-than |
| Item 3 | done — `inserted_text_closes_a_word`: a leading line break closes the word, so `"\n- "` is a boundary; unit test `enter_in_a_list_closes_the_word_before_it` |
| Item 4 | done — three preferences (`name_filters_visible`, `sidebar_actions_visible`, `status_bar_visible`) now exist, are read by the resolver's Standard arm (they used to be hard-coded `true`, which is why the switches would have been inert), are written by `set_shell_pref` and by both Settings surfaces. `SidebarFilter` is relabelled "Name filter inputs" and covers tree + flat + outline (the outline header falls back to a bare title when hidden); `SidebarActions` is relabelled "Panel action rows" and covers the sidebar toolbar **and** the right pane's mode switcher; `StatusBar` gates the whole bar, its own preference and not `show_status_bar` (ADR-0054 §3 untouched — the readouts row stays a readout row; both Settings surfaces relabelled "Status readouts"). The font-picker filter is exempt by construction — it is not a shell key — and `ALL`'s doc says so. |
| Item 5 | done — `PendingRenamePreview::row_label(markdown)` returns the stem for a Markdown row in tree and flat |
| Item 6 | done — every family names `read_aloud.line_background` (translucent, in the palette's own hue); two loader tests pin alpha range and band ≠ selection |
| Item 7 | done — `ToggleReadAloudPanel` on Cmd+Alt+P / Ctrl+Alt+P, open ⇄ minimise |
| Item 8 | done — the find bar is a **bottom panel**: a `flex_none` composition row of the window's column between the content row and the status bar, so it pushes the note *and* both sidebars up and gives the space back on close. The rows, the options and the counter keep their construction; what retired is the overlay: `FindBarWidth` (state, enum, toggle method, widen strip, both width glyphs and their assets), the four width constants, the minimap-aware right inset and the `absolute().top(10)` pin. The counter is now a sibling column of the rows instead of a floating attachment. `render_find_in_file` → `render_find_panel`; the columns test now proves the template against any panel width. |
| Item 9 | done — `EDITOR_BOTTOM_PADDING` 140 → 56, documented as content/scroll-extent and minimap-relevant |
| Docs, guards, gates | done — ADR-0100 (supersedes the width-model sentence of ADR-0050, quoted; records the chrome rows, the themeable band, the tail padding, the font filter, the bullet Enter, the player chord and the rename label); CHANGELOG entry; report. Audit **PASS=873 FAIL=14**, failure list byte-identical to the HEAD baseline (`git worktree add /tmp/iter80-base HEAD`, **PASS=866 FAIL=14**, DIFF=0); the delta is +11 guards (8 new + 3 re-pinned under new names) − 4 (3 replaced + the width-chevron guard deleted with its subject). Gates: fmt exit 0, clippy exit 0, `cargo test --workspace --locked` **934 passed / 0 failed**; `cargo deny` not-run (absent). Probe: `guard_probe.py dist/cases.iteration-80.json` — **17 cases, 17 non-vacuous, 0 failures**, exit 0; all anchors checked unique beforehand. |

## 5. Correction (same day): the active find match follows the theme (ADR-0101)

The reader compared the two highlights: the sidebar filters' match colour follows the theme, but the
in-file find's active match is always yellow. The painter was already correct — both sites
(`editor_block.rs` highlight, `find_helpers.rs` outlined-stroke) read `ACTIVE_SEARCH_MATCH_BG`, a
theme token. The break was `apply_refinement`: it had `search.match_background` and no counterpart
for the active role, so no theme JSON could reach the role and every variant fell back to the
built-in yellow.

Fix: the `search.active_match_background` token joins the refinement map; all eleven built-in
variants state it — the hue their own plain match wears, stated stronger, never equal to the plain
fill, the selection or the spoken band. `ThemeColors::classic_dark()` takes the value the portable
classic theme states (`#9A7E30FF`), keeping the fallback-agreement test true. Two loader tests: the
token is stated per variant (read from the refinement spec — a palette-only check would pass on a
default that merely happens to differ), and the resolved colour is its own in every variant.

| Step | State |
|---|---|
| Correction implemented | done — `search.active_match_background` token, 11 variants, fallback realigned, 2 loader tests |
| Guard | done — `Iteration 80 correction the active find match is a colour every theme states` (mapping pinned whole, per-variant JSON check) |
| Gates | done — fmt 0, clippy 0, `cargo test --workspace --locked` 936/0; audit PASS=874 FAIL=14, failure list byte-identical to the pre-correction baseline (76cda88, PASS=873 FAIL=14, DIFF=0) |
| Probe | done — 19/19 non-vacuous (2 new cases: the mapping severed, a variant collapsing active into plain) |

## 6. Second pass (same day): the profile chords and the menu hints (ADR-0102)

The reader asked for keyboard routes to the three shell profiles (Standard, Code, Notes) and for
the document menu to say what they are. The digits were the first candidate, but `Cmd+Alt+1/2/3`
are the three headings and `Cmd+Shift+3` is a macOS screenshot chord; the chosen family is the
profile initials — `Cmd/Ctrl+Alt+S`, `C`, `N` — three keys, mnemonic, free in the `Cmd+Alt+` family
and free system-wide on all three platforms.

Implementation: three unit actions (`SelectStandardProfile` / `SelectCodeProfile` /
`SelectNotesProfile`), six bindings, three thin `on_select_*` handlers in `shell_policy.rs` that
dispatch into `select_profile` (the refusal rules — temporary workspace, no-op on the profile in
force, in-memory save with a notice — belong to it), three `on_action` registrations in the window.
Each profile row in the `⋯` menu gains a trailing hint (`⌘⌥S` / `Ctrl+Alt+S`, muted, 11 px) beside
its check slot and label.

| Step | State |
|---|---|
| Chords + handlers + menu hints | done — actions, six bindings, three handlers, three registrations, hint helper + trailing hints |
| Test | done — `the_profile_chords_are_their_own_keys_in_the_cmd_alt_family` (each chord resolves to one binding, no shift modifier, the heading digits keep theirs) |
| Guard | done — `Iteration 80 second the profile chords are bound, dispatched and named in the menu` |
| Gates | done — fmt 0, clippy 0, `cargo test --workspace --locked` 937/0; audit PASS=875 FAIL=14, failure list byte-identical to the pre-second-pass baseline (bd9d4e7, PASS=874 FAIL=14, DIFF=0) |
| Probe | done — 21/21 non-vacuous (2 new cases: the standard chord unbound, the menu hint misspelled) |

## 7. Third pass (same day): the chords gain Control, because the OS was eating them (ADR-0103)

The reader measured the two-modifier chords in the hand: `Cmd+Alt+N` never reached the app — the OS
consumed it. A binding the system eats is worse than none, because the menu named a shortcut that
did not work. The fix is the reader's own hypothesis: four keys — `Cmd+Ctrl+Alt+<letter>` on macOS,
`Ctrl+Alt+Win+<letter>` on Windows/Linux. No OS facility and no common application claims a
three-modifier letter chord, so the binding always reaches the window.

Because GPUI's `cmd` *is* the platform key, one binding per profile now covers every platform: the
`cmd-…`/`ctrl-…` pair every other chord carries exists precisely because its halves each need a
modifier this chord already requires, so the pair would be dead weight here. The consumed
two-modifier spellings are retired outright, and the guard asserts their absence — a binding that
cannot reach the window is a hint that lies. Menu hints follow: `⌃⌥⌘S` (platform glyph order) /
`Ctrl+Alt+Win+S`. The keymap test now pins the full modifier set (platform ∧ control ∧ alt, no
shift) and the one-binding resolution.

| Step | State |
|---|---|
| Chords re-spelled to three modifiers | done — three bindings (one per profile), test updated, two-modifier spellings retired |
| Menu hints updated | done — `⌃⌥⌘S/C/N` and `Ctrl+Alt+Win+S/C/N` |
| Guard re-pinned | done — PY80I pins the three new keymap lines, the absence of the consumed spellings, and the new hints |
| Gates | done — fmt 0, clippy 0, `cargo test --workspace --locked` 937/0; audit PASS=875 FAIL=14, failure list byte-identical to the pre-third-pass baseline (2cc62bb, PASS=875 FAIL=14, DIFF=0) |
| Probe | done — 21/21 non-vacuous (both second-pass cases re-anchored: the standard binding mutated with its following line, the macOS hint misspelled) |
