# InkVault — Iteration 67 report

**Status:** SUCCESS

**Task:** a two-line mode for the flat file list's candidates — the name on the first line (bold while the
mode is on), a one-line text preview under it (line breaks as single spaces, clipped to the width it has,
a 128-character safety ceiling, `…` when anything was cut), the row's trailing control at the level of the
first line, and a horizontal separator between items — all enabled by a setting, with the mode off
behaving exactly as the list did before.

**Baseline:** iteration 66, committed as `0bf7eea`. The working tree was clean at the start.

---

## 1. What was done, by task clause

| # | Clause | State | Where |
| --- | --- | --- | --- |
| 1 | A two-line mode, switchable in settings, off ⇒ unchanged | **done** | `AppSettings::flat_list_two_line` (`crates/core/src/session.rs`), default `false`; the toggle in **both** settings surfaces (`settings-window-flat-two-line`, `settings-flat-two-line`) |
| 2 | First line is the file name, **bold** while the mode is on | **done** | `render_flat_files` (`crates/app/src/ui/window.rs`): `name = name.font_weight(FontWeight::BOLD)` in the two-line, non-rename branch |
| 3 | Second line is a text preview: line breaks → single spaces, clipped to the width, 128-character ceiling, `…` when cut | **done** | `flat_row_preview` (collapse + character cap + `…`) and `trailing_ellipsis_to_width` (clip to the row's own width) |
| 4 | The close-state cross/dot (temporary vault) or the `…` (ordinary vault) at the level of the first line | **done** | the row's content is now a name lane + an action cluster, and the mode decides which **line** they live on: in two lines they share the first line |
| 5 | A horizontal separator between items, the same faint line as the editor's `---` | **done** | `.border_t_1().border_color(BORDER)` on every row but the first, **only** in two-line mode (`BORDER` is the editor's own `---` colour) |
| 6 | Enabled in settings; off behaves as before | **done** | both settings surfaces; the single-line branch is the original element tree, with no border and no bold |

### Where the preview comes from, and why it is read in the background

Nothing in memory holds another note's body: the search index deliberately keeps none (the file tooltip
says so and reads the file off the UI thread), and there is no body cache anywhere in the app. So the
preview is a file read, and the read is the whole cost of the mode.

* The request lives on the **pump**, not in the render path. `tick` already states the rule: "a render
  phase must not spawn a task that invalidates the view it is building".
* The window is **bounded** — `flat_preview_window` reaches a few rows behind the list's
  `logical_scroll_top` and a fixed allowance ahead, because `ListState` publishes no "last visible index".
* One background task per window step, not one per row, so a scroll costs one task and one repaint.
* The cache is keyed by relative path and holds the `modified` stamp the read was requested for; a row
  accepts an entry only when the stamp matches its own node's, so a file edited under the reader is
  re-read rather than shown stale. A failed read is cached as a failure, so an unreadable file is asked
  for once per stamp, not once per frame. An in-flight set stops the 32 ms pump queueing the same file
  repeatedly, and the cache is pruned back to the live rows past `FLAT_PREVIEW_CACHE_MAX`.
* A row whose read has not landed yet still draws its second line, empty, so the row's height never
  changes under the reader.

## 2. Files changed and added

| Path | Change |
| --- | --- |
| `crates/core/src/session.rs` | + `AppSettings::flat_list_two_line: bool` (serde default `false`); + its `Default` value. No schema bump: a new `bool` with a serde default needs no migration. |
| `crates/app/src/ui/sidebar.rs` | + `FLAT_TWO_LINE_ROW_HEIGHT = 54.0`, pinned by a test to `search_panel::SEARCH_RESULT_HEIGHT`; + that test module. |
| `crates/app/src/ui/window.rs` | + the preview constants (`FLAT_ROW_PREVIEW_MAX_CHARS`, `FLAT_PREVIEW_WINDOW_BACK/AHEAD`, `FLAT_PREVIEW_CACHE_MAX`, `FLAT_TWO_LINE_LINE_HEIGHT`, `FLAT_TWO_LINE_PREVIEW_SCALE`); + `FlatPreviewEntry`, `flat_row_preview`, `flat_preview_window`; + the `flat_preview_cache` / `flat_preview_in_flight` fields; + `flat_row_height`, `request_flat_previews`; the pump now calls `request_flat_previews`; `render_flat_files` gained the two-line layout; `reveal_pending_flat_file` reads `flat_row_height()`; + the toggle in both settings surfaces; + three unit tests. |
| `docs/adr/0088-iteration-67-…md` | new decision record (supersedes the implicit "a flat row is one `TREE_ROW_HEIGHT` line" rule). |
| `docs/adr/README.md` | + the ADR-0088 index entry. |
| `docs/working/inkvault-iteration-67-worklog.md` | new iteration worklog. |
| `scripts/source-audit.sh` | + six iteration-67 guards. |
| `docs/iteration_reports/inkvault-iteration-67-report.md` | this report. |

## 3. Important decisions

* **ADR-0088** (all of the above). The one supersession: a flat row's height was a single constant
  (`TREE_ROW_HEIGHT`) in the two places that reason about a flat row's pixels; it is now a function of
  the mode, and both places read one helper so they cannot disagree.
* Bold is an **element** style, not a highlight: `StyledText::compute_runs` splits its runs on every
  highlight range and cannot take overlapping ranges, and the sidebar filter already emits one.
* The separator is a **top** border on every row but the first — literally "between items" — and is not
  drawn at all in single-line mode.
* No `APP_SETTINGS_SCHEMA` bump: the new field is a `bool` with a serde default.

## 4. Checks

| Command | Result | Notes |
| --- | --- | --- |
| `cargo fmt --all` then `cargo fmt --all --check` | **passed** (exit 0) | run before pinning guard text, per the standing order |
| `cargo check -p inkvault-app --locked --all-targets` | **passed** (exit 0) | |
| `cargo test -p inkvault-app -p inkvault-core --locked` | **passed** — 584 tests, 0 failed | includes the four new tests |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** (exit 0) | |
| `cargo test --workspace --locked` | **passed** (exit 0) | |
| `bash ./scripts/source-audit.sh` | **passed** — `PASS=863 FAIL=0` | 6 new guards; 857 before |
| `python3 -u guard_probe.py scripts/source-audit.sh dist/cases.iteration-67.json --root .` | **non-vacuous 24/24** | every new guard proven able to fail |
| `cargo deny` | **not run** | not installed in this environment |

No pre-existing failures were found: the tree was clean at the start of the iteration and every gate was
green on the unmodified baseline too, so there is no "old error" list to report.

### New tests

* `ui::sidebar::tests::the_two_line_flat_row_matches_the_search_result_row` — the two sidebar two-line
  heights are one number.
* `ui::window::tests::a_flat_preview_collapses_line_breaks_to_single_spaces` — `\n`, `\r\n`, runs of blank
  lines, tabs and surrounding whitespace all collapse to single spaces; no newline survives.
* `ui::window::tests::a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` — exactly the cap is
  not a cut; one over is a cut and ends with `…`; a Cyrillic body proves the cap counts characters.
* `ui::window::tests::a_flat_preview_window_is_clamped_to_the_rows_it_has` — mid-list, at the top, near
  the end, past the end and on an empty list; the range is never inverted.

## 5. Commands to build, run and check by hand

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH
cargo run -p inkvault-app --locked          # build + launch
```

Manual check of the two-line mode:

1. Open a vault with several notes, at least one of them several lines long.
2. Open the flat file list (the activity rail's flat-files button).
3. Settings → *Interface* → *Two-line file list* → **On**. The list redraws with two lines per file: the
   name in bold on the first line, a one-line preview under it, and a faint separator between rows.
   Every row but the first carries the separator; there is none above the first row or below the last.
4. Confirm the trailing control is on the **first** line: in an ordinary vault the `…` appears on hover
   at the right of the name; in the Temporary-files workspace the status dot/cross is at the same height
   as the name, not vertically centred between the two lines.
5. Confirm the preview: a note whose first line is a heading shows that heading text; a note with hard
   line breaks shows them as single spaces; a long note's preview ends with `…`.
6. Edit a note in another window and save it; the preview updates after the vault reconcile.
7. Scroll a large list: previews fill in shortly after the rows appear (one read latency), and rows never
   change height.
8. Switch the setting **Off**: the list is the single-line list it was before — one 28 px line, no bold,
   no separator.
9. Rename a file in the two-line list: the inline editor occupies the first line and is **not** bold (it
   is an editor, not the label); the preview line stays put.
10. Turn the UI zoom up and down: the row height and the preview text scale together.

## 6. Not done / limitations

* Nothing in the task was skipped.
* The preview shows the note's **raw** text, so a note whose first line is `# Heading` previews as
  `# Heading …`. The task asked for a preview of the text, not of a rendered projection, and stripping
  Markdown here would be inventing a rule the reader did not ask for.
* The preview's width budget is an estimate (`sidebar_width − px_3`), the same arithmetic the sidebar's
  search-result rows use. The row is built during render, and the only measured width the row could offer
  is captured one frame late; being a few pixels out only shortens a preview.
* The preview is refreshed on the tree's `modified` stamp, i.e. on a vault reconcile. An edit made and
  saved inside InkVault updates it; an edit made outside the vault while the watcher is asleep is the same
  delay any other sidebar metadata has.

## 7. What matters for the next iteration

* `request_flat_previews` is the one place a preview is asked for; if another surface ever wants note
  previews (a hover card for the tree, say), that cache and that window are the pieces to reuse rather
  than re-read.
* The flat row's content is factored into a **name lane** and an **action cluster** with the mode choosing
  which line they sit on. A third line, or a different control, should go through that same split.
* `flat_row_height()` is the single answer to "how tall is a flat row"; a new pixel-domain caller must use
  it rather than the constants.
* The mode is off by default, so the two-line path is only exercised by a reader who turns it on. Any
  future change to the flat row should be checked in **both** modes.
