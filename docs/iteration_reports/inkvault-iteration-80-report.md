# InkVault — Iteration 80 report

**Status:** **nine of nine reports fixed.** Every item is a change to existing code — no new
dependency, no new subsystem. The iteration's centre of gravity is the pair iteration 79 named and
this one confirmed as recurring: **a control that is drawn rather than implemented**, and **a
constant that stands where a decision belongs**. The font filter was drawn. The find bar hung over
the editor instead of composing with it. The spoken band was a constant while the selection was a
theme role. The tail padding was a number the scrollbar could not be honest about. Each is fixed at
the place that decides.

**Task:** nine reports, numbered in the worklog. One decision record (ADR-0100) supersedes one
sentence of ADR-0050 (the width model) and records the chrome rows, the themeable band and the
shrunken tail; the rest of the iteration changes no recorded rule.

**Baseline:** clean tree. `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets
--locked -- -D warnings` exit 0, `cargo check --workspace --locked` exit 0.

**After:** all four gates green — see §7.

---

## 1. The font filter is the shared control's geometry (item 1)

### 1.1 What was wrong

`render_font_filter_field` was a hand-painted label: the text was `self.font_filter` *or the
placeholder*, the caret `▏` was appended unconditionally when focused, and
`handle_font_filter_key` swallowed every keystroke carrying a modifier. So the caret sat after the
placeholder (not where typing starts), moved with the text it shifted, never blinked (it was not
`caret_visible`), and Cmd+C/V/A did nothing because there was no selection to act on.

### 1.2 The fix, and the variant that was withdrawn

The reconnaissance plan was to make the picker a fifth `FilterTarget` and delete the bespoke field.
**That variant was withdrawn during implementation.** `FilterTarget::ALL` sizes the workspace's
per-field slot arrays and drives `filter_field()`/`filter_field_mut()` match arms; a variant there
gives `index()` a slot past those arrays and a match arm for a field the workspace never paints.
The Settings window keeps its own `FilterField` (the same type — query, caret in UTF-16, selection
and direction, `replace_text`/`delete_text`/`move_caret`) with its own placeholder const
(`FONT_FILTER_PLACEHOLDER`) and text-size const (`FONT_FILTER_TEXT_SIZE = 11.5`), and `ALL`'s doc
states why the picker is absent.

The field paints with the workspace's own construction: two `StyledText` halves split at the caret,
and between them a **zero-width caret child** (`div().w(px(0.0))` — a caret with a width of its own
pushes the text one glyph aside). The blink loop is one per window, guarded by a flag that retires
when the field loses focus or the picker closes (`close_font_picker` stands both down at the four
close sites). The key handler answers the platform chords (Cmd/Ctrl+A/C/X/V), arrows with Shift,
Home/End, Backspace/Delete. Pointer interaction reads the painted bounds
(`font_filter_bounds`): click places, double-click takes a word, triple-click takes all, and the
drag is driven from the window's `on_mouse_move`/`on_mouse_up`/`on_mouse_up_out` so it survives
leaving the field.

---

## 2. Red and blue stay apart; the spoken band belongs to the theme (item 2, item 6)

### 2.1 The diagnostic pair

The reader asked to keep the red/blue "difference" underlines, so the check is stated per variant
rather than left to goodwill: `error` and `info` are stated in every built-in family, and the
loader test asserts the channels — red greater than green and blue for `error`, blue greater than
red for `info` — so a palette that collapses the distinction names itself.

### 2.2 The band is a role the themes state

The painter read `READ_ALOUD_LINE_BG.rgba()` — yellow in every theme — although
`ThemeColorRole::ReadAloudLineBackground` existed and nothing consumed it. Now the painter reads
the role, and every variant of every family states `read_aloud.line_background` as a **translucent**
colour in its own palette (the loader test pins `0 < alpha < 255` per variant).

**One colour, not two.** The spoken band is one visual row, resolved from the shaped layout
(`spoken_row_extent`) because the wrap points do not exist before shaping; there is no block-wide
highlight in the code, and a second role would state a distinction the painter does not draw. If a
block highlight is ever added, it earns its own role then.

---

## 3. Enter inside a bullet closes the word (item 3)

The Enter edit arrives as **one insertion** — newline plus indent. `inserted_text_closes_a_word`
saw a continuation, so the word before the caret never reached the correction pass; a space closed
the word, Enter did not. The rule now reads the *front* of the insertion: a leading line break
(`\n` or `\r`) closes the word, and the indent unit counts as separators. What follows the break is
the next line's business — a bullet marker is irrelevant to the rule, which is why it fires inside
`- `, `* `, `+ ` and `1. ` alike. Unit test: `enter_in_a_list_closes_the_word_before_it`, with the
four marker samples.

---

## 4. Three chrome rows become writable, and the font filter is exempt (item 4)

### 4.1 The switches and the wiring that makes them real

`AppSettings` gains `name_filters_visible`, `sidebar_actions_visible`, `status_bar_visible` (all
`true` in the manual `Default`; the container's `#[serde(default)]` fills old files). The resolver's
Standard arm previously hard-coded these `true` — **that is why a switch would have been inert** —
and now reads the preferences. `set_shell_pref` writes each (the one setter, in `shell_policy.rs`),
and both Settings surfaces (standalone window and overlay) surface the rows.

What each row covers:

| Row | Covers | When off |
|---|---|---|
| **Name filter inputs** (`SidebarFilter`) | the tree's, the flat list's and the outline headings' filter fields | the outline header falls back to a bare title (`mode.label()`) |
| **Panel action rows** (`SidebarActions`) | the sidebar toolbar (create file, sort) and the right pane's mode switcher | the panes keep their modes, only the switcher hides |
| **Bottom status bar** (`StatusBar`) | the whole bar | the find panel, when open, sits directly above the window's bottom edge — the composition order makes both cases fall out of the same code |

`StatusBar` is deliberately separate from `show_status_bar` (ADR-0054 §3): the readouts row stays a
readout row, and both Settings surfaces relabel it "Status readouts" so the two rows cannot be
confused.

### 4.2 The font filter is exempt by construction

It is never hideable, and the reason is structural rather than a flag: it is not a `ShellKey`, so
no profile, no policy and no row reaches it. The same fact keeps it out of `FilterTarget` (§1.2).
`SidebarFilter` is relabelled "Name filter inputs" to say it covers all three name filters.

---

## 5. The rename preview labels the row the way the committed row will (item 5)

`PendingRenamePreview` carried both `label` (the full file name) and `stem`; the note header drew
`stem` while the tree row and the flat row drew `label`, so for one or two frames a Markdown row
showed `note.md` and then `note`. `PendingRenamePreview::row_label` returns the stem for a Markdown
row in both lists — the preview now matches what the committed row will paint, which is the whole
point of a preview.

---

## 6. The find bar is a bottom panel (item 8)

### 6.1 The placement is the decision

The bar was composed as an overlay pinned near the editor's top edge, covering prose; its two
widths existed to manage how much prose a floating bar may cover. The report named the model: a
Sublime-Text-style bottom panel above the status bar that pushes the whole content area — sidebars
included — up.

`render_find_panel` returns a `flex_none` composition row that the window's root column composes
between the content row and the status bar:

```rust
let find_panel = self.find.open.then(|| self.render_find_panel(cx));
…
.when_some(find_panel, |root, panel| root.child(panel))
.when_some(status, |root, status| root.child(status))
```

Because it is a sibling of the content row, opening it displaces the note and both sidebars and
closing it gives the space back; there is no coverage to size and no overlay to z-order. The panel
`occlude()`s and stops propagation on press, keeping the overlay's input discipline.

### 6.2 The width model retired whole

With the collision gone, the machinery for managing it went with the overlay: `FindBarWidth` (the
enum, the state field, its default, its test and the re-export), `toggle_find_bar_width`, the
`width_strip`, the four width constants, the minimap-aware right inset, the `absolute().top(10)`
pin, and the widen/narrow glyphs with their asset registrations. **The rows, options, match set,
steppers and column template keep their construction**: `FIND_BAR_COLUMNS` still aligns both rows,
and its test now proves the template against any panel width (a symbolic `rows_width`, no width
constants). The counter is a sibling column of the rows instead of a floating attachment, and the
counter-strip guard is re-pinned to the sibling layout.

---

## 7. The tail padding is one shrunken constant (item 9)

`EDITOR_BOTTOM_PADDING` was 140 px — roughly six body rows — and because the padding is *content*
it is part of the scroll extent: the thumb reached the end of its track while the last line was
still a sixth of a screen away, and the minimap derived the same lie through
`minimap_bottom_padding_units`. It is now **56 px**: top padding plus one body row, so the caret on
the last line sits clear of the bottom edge at a quarter of what it was. It stays *content*, and
the minimap still converts the same constant — the authority rule from iteration 61 is unchanged,
so a smaller tail cannot desynchronise the two surfaces that measure it.

---

## 8. The player answers a chord (item 7)

`ToggleReadAloudPanel` is registered where the other global shortcuts live, on Cmd+Alt+P and
Ctrl+Alt+P. The handler is a **toggle**, not a show: the same chord that opens the panel minimises
it, so the keyboard alone can put the player away again.

---

## 9. Gates

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **934 passed, 0 failed** |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=873 FAIL=14** |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain, and reporting it as anything but absent would be a lie |

### 9.1 The audit's fourteen failures are not this iteration's

A failure count on its own says nothing, so it was measured against a baseline. A clean worktree of
`HEAD` (`git worktree add /tmp/iter80-base HEAD`) runs the same script: **PASS=866 FAIL=14**.
`diff` of the two `FAIL:` lists is **empty** — the same fourteen guards, byte-identical, in both
runs.

So the delta is exactly the guards this iteration added, minus the ones whose subjects it removed:

* **added 11**: the eight new iteration-80 guards (font filter, bullet Enter, chrome rows, spoken
  band, player chord, find panel, tail padding, bundling) plus three re-pinned replacements that
  carry new names;
* **removed 4**: three replaced in kind (the two-widths guard split — its width half deleted with
  the width model, its column-template half re-pinned to the bottom panel; the five-icons guard
  re-pinned as "declared and registered, the two width glyphs retired"; the counter-strip guard
  re-pinned to the sibling layout) and one deleted outright (the width-chevron guard — its subject
  no longer exists, and a guard whose subject is removed is deleted, not weakened);
* 866 + 11 − 4 = **873**, and the failure list never moved.

The audit runs above were taken alone, with `pgrep -fl "source-audit.sh|guard_probe.py"` empty
before each, and the probe ran after both — never beside one.

## 10. Guards

### 10.1 Added

| Guard | What it pins |
|---|---|
| Iteration 80 the font filter is the shared FilterField with the workspace field geometry | the zero-width caret, the placeholder halves, the chords, the blink flag, the close-down, the painted bounds, and the picker's absence from `FilterTarget` and from `ShellKey` |
| Iteration 80 Enter inside a bullet closes the word before it | the leading line break arm, the indent unit, and the regression test with its four marker samples |
| Iteration 80 the three chrome rows are written, read and surfaced in both Settings surfaces | the resolver reads, the settings fields, the writers, and the two Settings surfaces for each row |
| Iteration 80 every built-in family states the spoken band and keeps the red and blue apart | per-variant JSON: a translucent `read_aloud.line_background`, red-leaning `error`, blue-leaning `info` |
| Iteration 80 the Read Aloud player opens from a keystroke | both bindings, the command, the action, and the toggle's open ⇄ minimise |
| Iteration 80 the find panel is a composition row and the width model is gone | the composition chain between content and status, and the absence of `FindBarWidth`, the width constants and the width glyphs |
| Iteration 80 the editor tail padding is one shrunken constant feeding every subsystem | `EDITOR_BOTTOM_PADDING = 56.0` and the minimap converting it |
| Iteration 80 decision record, worklog and report are bundled | the ADR file, the README entry, `Supersedes:`, the quoted superseded sentence, the changelog, the worklog, the report |
| Iteration 54 the find-bar icons are declared and registered (the two width glyphs retired in iteration 80) | the surviving icons' declarations and registrations, and the retired ones' absence |
| Iteration 54 the rows keep one column template for both, on the iteration-80 bottom panel | the shared template and the bottom-panel construction |
| Iteration 55 the find counter reads as a sentence and sits beside the rows, never in one | the sibling-column layout and the event-strip wording |

### 10.2 Re-pinned, not weakened

| Guard | Was pinned | Now pinned | Why it had to move |
|---|---|---|---|
| Iteration 54 the bar is a grid (PY54B) | `render_find_in_file` | `render_find_panel` | the function was renamed with the placement |
| Iteration 54 the find bar is a grid (PY54F) | the overlay chain, the width model | the whole panel chain, the width model's absence | the panel is composed, not overlaid; the width model retired |
| Iteration 54 imports (PY54K) | the `FindState` re-export line | the new re-export line without `FindBarWidth` | the enum retired |
| Iteration 54 (PY54M) | `render_find_in_file` | `render_find_panel` | rename |
| Iteration 55 the counter strip (PY55U) | the floating attachment | the sibling column | the counter moved out of the bar |
| Iteration 65 the two-line preview (PY65H) | `preview.label.clone()` in tree/flat | both `row_label` arms and the label's absence | the preview labels by stem now |
| Iteration 66 (PY66B) | `render_find_in_file` | `render_find_panel` | rename |

### 10.3 Pre-existing failures (debt, recorded rather than fixed)

Fourteen guards fail on a clean `HEAD`, before any change of this iteration, and fail identically
after it (§9.1). They are **not** fixed here: each names a surface this iteration did not touch,
and a blind re-pin would replace a guard with a description of whatever the code happens to say
now. The list is unchanged from iteration 79's report §8.3 and is carried there rather than copied
here; the next iteration can triage it from either.

### 10.4 Non-vacuity

A guard that cannot fail is worse than no guard, so every new and re-pinned guard was mutated and
observed to fail: `guard_probe.py` with `cases.iteration-80.json`, **17 cases, 17 non-vacuous,
0 failures** (exit 0). Eight cases cover the eight iteration-80 guards (the font filter gets two —
one per half, the caret geometry and the chord wiring), the rest cover the re-pinned and renamed
guards of §10.1/§10.2: the panel border, the column template's arity, the mode-toggle sizes, the
counter's signature and pending label, the icon registrations, the rename preview's `row_label`
arms, the regex-error state and the bundling chain. Every anchor was checked for uniqueness before
the run — the harness refuses a non-unique one rather than silently mutating the first match.

## 11. Risks and follow-ups

* **Opening Find costs layout.** The note reflows to the shorter column on every open and close —
  that is the requested behaviour, and `flex_none` keeps the panel to its own height.
* **Hiding the name filters hides the inputs, not the marks.** Matched rows keep their filter
  highlights; the row is about the fields, not the results. If that proves surprising, the marks
  follow the same preference with a one-line change.
* **The tail padding is a quarter of what it was.** Smaller still and the last line hugs the edge;
  56 is the smallest value that keeps the caret margin, and it is the single knob.
* **The band colour now varies by theme**, and the contrast the reader relies on is the loader's
  job — the alpha assertion keeps a family from stating the band too opaquely.

---

## 12. Correction (same day, ADR-0101): the active find match follows the theme

The reader compared the two highlights directly: in the sidebar filters the match colour follows
the theme (grey in Simplenote, amber in Horizon), but in the in-file find the active match is
always yellow.

### 12.1 The painter was right; the write side was missing

Both paint sites — the active match's text highlight (`editor_block.rs`) and its stroke among the
outlined set (`find_helpers.rs`) — read `ACTIVE_SEARCH_MATCH_BG`, which resolves through
`ThemeColorRole::ActiveSearchMatchBackground` (ADR-0050 §7). The break was one line up:
`apply_refinement` mapped `search.match_background` and had no counterpart for the active role, so
no theme JSON could reach it, and every variant fell back to the built-in yellow. The same
"computed in one place, read from another" shape, here with the *write* side missing.

### 12.2 The fix

`ThemeStyleRefinement` gains `active_search_match_background` and `apply_refinement` the mapping,
under the token `search.active_match_background`, immediately after its plain partner. Every
built-in variant states it — the hue its own plain match wears, stated stronger — and two
constraints are pinned rather than left to taste: not the plain match colour (collapsing the two
brings back the ambiguity ADR-0050 removed), and not the selection or the spoken band (three
surfaces answering three questions).

| Variant | plain | active |
|---|---|---|
| Aurora Night | `#7D622EAA` | `#7D622EFF` |
| Aurora Day | `#F0D36C99` | `#F0D36CE6` |
| Catppuccin Mocha | `#F9E2AF66` | `#F9E2AFB8` |
| Catppuccin Latte | `#DF8E1D66` | `#DF8E1DB8` |
| InkVault Classic Dark | `#6F5D24FF` | `#9A7E30FF` |
| InkVault Light | `#F2D96B99` | `#F2D96BE0` |
| Horizon Dark | `#6C6F93AA` | `#6C6F93E6` |
| Rosé Pine Moon | `#F6C1774D` | `#F6C177A6` |
| Rosé Pine Dawn | `#EA9D3455` | `#EA9D3499` |
| Simplenote Light | `#D6D6D6FF` | `#A9A9A9FF` |
| Simplenote Dark | `#4A4A4AFF` | `#7D7D7DFF` |

The emergency fallback follows: `ThemeColors::classic_dark()` takes the value the portable classic
theme states, because the test pinning "the fallback and the portable palette agree byte for byte"
caught the divergence the same day it was introduced.

### 12.3 Gates for the correction

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **936 passed, 0 failed** (+2 loader tests: the token is stated per variant, read from the refinement spec because a default that merely differs would pass a palette-only check; and the resolved colour is its own in every variant) |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=874 FAIL=14**, failure list byte-identical to a clean worktree of the pre-correction `HEAD` (`git worktree add /tmp/iter80c-base 76cda88`: PASS=873 FAIL=14, **DIFF=0**) — the delta is exactly the one new correction guard |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain |
| probe | `guard_probe.py dist/cases.iteration-80.json` | **19 cases, 19 non-vacuous, 0 failures** (two new: the refinement mapping severed — a one-line reflow of the pinned three-line `apply!` — and Horizon collapsing its active match into its plain one) |

---

## 13. Second pass (same day, ADR-0102): the profile chords and the menu hints

Switching profiles needed the pointer: the document menu and Settings both carry the three rows,
and neither said a keyboard route existed. The reader asked for the route and for the menu to name
it.

### 13.1 The chord choice

The digits were the first candidate, `Cmd+Alt+1/2/3` matching the menu order — but that family is
the three headings. `Cmd+Shift+1/2/3` collides with the macOS screenshot chords on `3`, and a
family that dies at `2` is worse than no family. The chosen family is the profile initials:

| Profile | macOS | Windows / Linux |
|---|---|---|
| Standard | `⌘⌥S` | `Ctrl+Alt+S` |
| Code | `⌘⌥C` | `Ctrl+Alt+C` |
| Notes | `⌘⌥N` | `Ctrl+Alt+N` |

Three keys, mnemonic, free in the `Cmd+Alt+` family that already holds the app-level commands, and
free system-wide on all three platforms. One unit action per profile rather than one action with a
payload: a unit action is what `KeyBinding::new` binds and what the menu row dispatches, and the
profile order in `ShellProfile::ALL` is a layout fact, not something a keymap entry should carry.

### 13.2 The wiring

Three thin `on_select_*` handlers in `shell_policy.rs` dispatch into `select_profile` — the refusal
rules (a temporary workspace takes no profile, the profile already in force is a no-op rather than
a rewrite, a failed persist stays in memory with a notice) belong to it, so a chord and a menu
click cannot disagree about what a profile change means. Three `on_action` registrations on the
window. Each profile row in the `⋯` menu carries a trailing hint — `⌘⌥S` on macOS, `Ctrl+Alt+S`
elsewhere — in muted type smaller than the label, with the check slot untouched at the leading
edge: the row still answers "which profile is in force" and now also answers "how would I get here
without the pointer".

Test: `the_profile_chords_are_their_own_keys_in_the_cmd_alt_family` — each chord resolves to
exactly one binding, none carries a shift modifier, and the heading digits keep their own bindings
beside the letters.

### 13.3 Gates for the second pass

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **937 passed, 0 failed** (+1 keymap test) |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=875 FAIL=14**, failure list byte-identical to a clean worktree of the pre-second-pass `HEAD` (`git worktree add /tmp/iter80d-base bd9d4e7`: PASS=874 FAIL=14, **DIFF=0**) — the delta is exactly the one new guard |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain |
| probe | `guard_probe.py dist/cases.iteration-80.json` | **21 cases, 21 non-vacuous, 0 failures** (two new: the standard chord unbound in the keymap, and the macOS hint misspelled in the menu) |

---

## 14. Third pass (same day, ADR-0103): the chords gain Control, because the OS was eating them

The reader measured the two-modifier chords in the hand: `Cmd+Alt+N` never reached the app — the
OS consumed it. A binding the system eats is worse than none, because the menu named a shortcut
that did not work. The fix is the reader's own hypothesis: **four keys**.

| Profile | macOS | Windows / Linux |
|---|---|---|
| Standard | `⌃⌥⌘S` | `Ctrl+Alt+Win+S` |
| Code | `⌃⌥⌘C` | `Ctrl+Alt+Win+C` |
| Notes | `⌃⌥⌘N` | `Ctrl+Alt+Win+N` |

No OS facility and no common application claims a three-modifier letter chord, so the binding
always reaches the window. Because GPUI's `cmd` *is* the platform key (⌘ / Win / Super), **one
binding per profile now covers every platform**: the `cmd-…`/`ctrl-…` pair every other chord
carries exists precisely because its halves each need a modifier this chord already requires, so
the pair would be dead weight here. The consumed two-modifier spellings are retired outright — the
guard asserts their absence from the keymap, because a binding that cannot reach the window is a
hint that lies. The keymap test now pins the full modifier set (platform ∧ control ∧ alt, no
shift) and the one-binding resolution; ADR-0103 supersedes ADR-0102's chord spelling, quoting it.

### 14.1 Gates for the third pass

| Gate | Command | Result |
|---|---|---|
| format | `cargo fmt --all --check` | clean, exit 0 |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| tests | `cargo test --workspace --locked` | exit 0 — **937 passed, 0 failed** |
| source audit | `bash ./scripts/source-audit.sh` | **PASS=875 FAIL=14**, failure list byte-identical to a clean worktree of the pre-third-pass `HEAD` (`git worktree add /tmp/iter80e-base 2cc62bb`: PASS=875 FAIL=14, **DIFF=0**) — same guard count, re-pinned in place |
| `cargo deny` | — | **not run** — the tool is absent from this toolchain |
| probe | `guard_probe.py dist/cases.iteration-80.json` | **21 cases, 21 non-vacuous, 0 failures** (the two second-pass cases re-anchored: the standard binding mutated with its following line, the macOS hint misspelled) |
